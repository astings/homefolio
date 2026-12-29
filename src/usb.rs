//! USB reads for the editor and probe. Only development builds can send a reviewed test swap.
//! Run on a dedicated worker thread.
use crate::recovery::Reading;
use idevice::{
    IdeviceError, IdeviceService,
    installation_proxy::InstallationProxyClient,
    lockdown::LockdownClient,
    provider::{IdeviceProvider, UsbmuxdProvider},
    springboardservices::SpringBoardServicesClient,
    usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdDevice, errors::UsbmuxdError},
};
use plist::{Dictionary, Value};
use std::{collections::BTreeMap, time::Duration};
use tokio::{runtime::Runtime, time::timeout};

type Result<T> = std::result::Result<T, &'static str>;

const LOST: &str = "USB connection lost. Reconnect the iPhone and retry";
const UNLOCK: &str = "Unlock the iPhone and retry";
const TRUST: &str = "Unlock the iPhone and confirm trust in Finder, then retry";

/// Compare in memory across reads. Never display or log this identifier.
#[derive(Clone, PartialEq, Eq)]
pub struct DeviceKey(String);

impl DeviceKey {
    /// For tests and screenshots of connected screens. No phone has this key, so a call that
    /// takes a key lists the USB devices through usbmuxd and then stops at the key check.
    /// `read()` takes no key, so this does not protect against it.
    #[doc(hidden)]
    pub fn fixture() -> Self {
        Self("fixture".into())
    }

    /// An OS update invalidates an earlier inspection, even on the same handset.
    pub fn recovery_id(&self, label: &str) -> String {
        format!("{} / {label}", self.storage_key())
    }

    /// Stable local storage namespace, without the raw device ID in files or paths.
    pub fn storage_key(&self) -> String {
        ring::digest::digest(&ring::digest::SHA256, self.0.as_bytes())
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}

/// Dropping the phone closes the SpringBoard session and stops all USB work.
pub struct Phone {
    pub key: DeviceKey,
    pub label: String,
    pub source: Value,
    /// Display names by bundle identifier, kept out of `source` so saved profiles still match.
    pub names: BTreeMap<String, String>,
    device_id: u32,
    board: Option<SpringBoardServicesClient>,
    runtime: Runtime,
}

fn wait<T>(
    runtime: &Runtime,
    limit: Duration,
    request: impl Future<Output = Result<T>>,
) -> Result<T> {
    runtime.block_on(async {
        timeout(limit, request)
            .await
            .map_err(|_| "USB read timed out. Reconnect the iPhone and retry")?
    })
}

// The stream or the attachment broke. Anything else is a completed reply.
fn transport(error: &IdeviceError) -> bool {
    matches!(
        error,
        IdeviceError::DeviceNotFound
            | IdeviceError::Usbmuxd(UsbmuxdError::BadDevice)
            | IdeviceError::NoEstablishedConnection
            | IdeviceError::Socket(_)
    )
}

fn failure(error: IdeviceError, fallback: &'static str) -> &'static str {
    match error {
        error if transport(&error) => LOST,
        IdeviceError::DeviceLocked | IdeviceError::GetProhibited => UNLOCK,
        IdeviceError::UnknownErrorType(s) if s.starts_with("PasswordProtected") => UNLOCK,
        IdeviceError::InvalidHostID | IdeviceError::SessionInactive => TRUST,
        _ => fallback,
    }
}

fn only_usb(devices: &[UsbmuxdDevice]) -> Result<&UsbmuxdDevice> {
    let mut usb = devices
        .iter()
        .filter(|d| d.connection_type == Connection::Usb);
    let device = usb.next().ok_or("Connect a trusted iPhone by USB")?;
    if usb.next().is_some() {
        return Err("Multiple USB devices. Leave just the intended iPhone connected");
    }
    if device.udid.is_empty() {
        return Err("Cannot identify the connected iPhone");
    }
    Ok(device)
}

async fn selected() -> Result<UsbmuxdDevice> {
    let mut mux = UsbmuxdAddr::default()
        .connect(1)
        .await
        .map_err(|_| "Cannot access local usbmuxd")?;
    let devices = mux
        .get_devices()
        .await
        .map_err(|_| "Cannot enumerate devices")?;
    only_usb(&devices).cloned()
}

async fn identify(provider: &UsbmuxdProvider) -> Result<String> {
    let pairing = provider.get_pairing_file().await.map_err(|_| TRUST)?;
    let mut client = LockdownClient::connect(provider)
        .await
        .map_err(|e| failure(e, "Cannot reach lockdown"))?;
    client
        .start_session(&pairing)
        .await
        .map_err(|e| failure(e, TRUST))?;
    let mut field = async |key| {
        client
            .get_value(Some(key), None)
            .await
            .map_err(|e| failure(e, "Cannot read model or OS version"))?
            .into_string()
            .filter(|s| {
                !s.is_empty()
                    && s.len() < 32
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".,".contains(&b))
            })
            .ok_or("Unexpected model or OS version")
    };
    let model = field("ProductType").await?;
    if !model.starts_with("iPhone") {
        return Err("Expected an iPhone");
    }
    let version = field("ProductVersion").await?;
    let build = field("BuildVersion").await?;
    Ok(format!("{model} · iOS {version} ({build})"))
}

fn source(state: Value, metrics: Dictionary, mut inventory: Vec<Value>) -> Result<Value> {
    fn identifier(app: &Value) -> Option<&str> {
        app.as_dictionary()?
            .get("CFBundleIdentifier")?
            .as_string()
            .filter(|s| !s.is_empty())
    }
    if inventory.is_empty() {
        return Err("Empty inventory response");
    }
    if inventory.iter().any(|app| identifier(app).is_none()) {
        return Err("Missing inventory identifier");
    }
    inventory.sort_by(|a, b| identifier(a).cmp(&identifier(b)));
    Ok(Dictionary::from_iter([
        ("metrics", Value::Dictionary(metrics)),
        ("iconState", state),
        ("inventory", Value::Array(inventory)),
    ])
    .into())
}

// Take the display names out of the inventory. The rest is compared between reads.
fn names(inventory: &mut [Value]) -> BTreeMap<String, String> {
    let mut names = BTreeMap::new();
    for app in inventory.iter_mut().filter_map(Value::as_dictionary_mut) {
        let [short, long] = ["CFBundleName", "CFBundleDisplayName"].map(|key| {
            app.remove(key)
                .and_then(Value::into_string)
                .filter(|name| !name.is_empty())
        });
        let id = app.get("CFBundleIdentifier").and_then(Value::as_string);
        if let (Some(id), Some(name)) = (id, long.or(short)) {
            names.insert(id.to_owned(), name);
        }
    }
    names
}

type Read = (SpringBoardServicesClient, Value, BTreeMap<String, String>);

async fn springboard(provider: &UsbmuxdProvider) -> Result<SpringBoardServicesClient> {
    SpringBoardServicesClient::connect(provider)
        .await
        .map_err(|e| failure(e, "Cannot open SpringBoard. Unlock the iPhone and retry"))
}

async fn snapshot(provider: &UsbmuxdProvider) -> Result<Read> {
    let mut board = springboard(provider).await?;
    let state = board
        .get_icon_state(Some("2"))
        .await
        .map_err(|e| failure(e, "Cannot read icon state. Unlock the iPhone and retry"))?;
    let metrics = board
        .get_homescreen_icon_metrics()
        .await
        .map_err(|e| failure(e, "Cannot read icon metrics"))?;
    let mut proxy = InstallationProxyClient::connect(provider)
        .await
        .map_err(|e| failure(e, "Cannot open installation proxy"))?;
    let attributes = [
        "CFBundleIdentifier",
        "CFBundleDisplayName",
        "CFBundleName",
        "SBAppTags",
        "IsDemotedApp",
        "IsPlaceholder",
        "LSApplicationCategoryType",
    ];
    let options = Dictionary::from_iter([
        ("ApplicationType", Value::from("Any")),
        ("ShowPlaceholders", true.into()),
        (
            "ReturnAttributes",
            Value::Array(attributes.map(Value::from).into()),
        ),
    ]);
    let mut inventory = proxy
        .browse(Some(options.into()))
        .await
        .map_err(|e| failure(e, "Cannot browse app inventory"))?;
    let names = names(&mut inventory);
    Ok((board, source(state, metrics, inventory)?, names))
}

/// Read the only USB iPhone using an existing pairing. No network discovery or pairing.
pub fn read() -> Result<Phone> {
    read_selected(None)
}

/// Read a fresh source only if the previously selected phone is the sole USB device.
pub fn read_source(key: &DeviceKey) -> Result<Value> {
    Ok(read_selected(Some(key))?.source)
}

/// Take two independent reads before saving a reference copy or reviewing Restore.
pub fn recovery_read(key: &DeviceKey, label: &str) -> Result<Reading> {
    let mut phone = read_selected(Some(key))?;
    if phone.label != label {
        return Err("The iOS build changed. Read the iPhone again.");
    }
    let source = std::mem::replace(&mut phone.source, Value::Array(Vec::new()));
    phone.reread()?;
    if phone.source != source {
        return Err("The two iPhone reads differed. Check the phone before continuing.");
    }
    Ok(Reading {
        device: key.recovery_id(label),
        source,
        inspected: false,
    })
}

// The simulator exercises this exact one-frame send over its in-memory pipe.
pub(crate) async fn send_icons(
    board: &mut SpringBoardServicesClient,
    archive: &Dictionary,
) -> Result<()> {
    timeout(
        Duration::from_secs(6),
        board.set_icon_state(Value::Dictionary(archive.clone())),
    )
    .await
    .map_err(|_| "Send timed out")?
    .map_err(|_| "Send failed")
}

/// No raw USB setter. Only a consumed review can access the private transport.
#[cfg(debug_assertions)]
pub fn apply_test(
    key: &DeviceKey,
    review: crate::recovery::Review,
    draft: &crate::Draft,
    directory: &std::path::Path,
) -> Result<crate::recovery::Report> {
    struct Session<'a> {
        key: &'a DeviceKey,
        phone: Option<Phone>,
    }
    impl crate::recovery::Device for Session<'_> {
        fn read(&mut self) -> Option<Reading> {
            if let Some(phone) = self.phone.as_mut() {
                phone.reread().ok()?;
            } else {
                self.phone = Some(read_selected(Some(self.key)).ok()?);
            }
            let phone = self.phone.as_ref()?;
            Some(Reading {
                device: self.key.recovery_id(&phone.label),
                source: phone.source.clone(),
                inspected: true,
            })
        }

        fn send(&mut self, archive: &Dictionary) -> Result<()> {
            let phone = self.phone.as_mut().ok_or(LOST)?;
            // Stay on the same USB attachment throughout backup, send and read-back.
            if !phone.connected() {
                return Err("USB connection lost");
            }
            let mut board = phone.board.take().ok_or(LOST)?;
            phone.runtime.block_on(send_icons(&mut board, archive))
        }
    }
    review.apply_recorded(&mut Session { key, phone: None }, draft, directory)
}

fn read_selected(expected: Option<&DeviceKey>) -> Result<Phone> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "Cannot start USB reader")?;
    let (device, label, board, source, names) = wait(&runtime, Duration::from_secs(12), async {
        let device = selected().await?;
        if expected.is_some_and(|key| key.0 != device.udid) {
            return Err("Different iPhone. Reconnect the phone used for this draft.");
        }
        let provider = device.to_provider(UsbmuxdAddr::default(), "homefolio");
        let label = identify(&provider).await?;
        let (board, source, names) = snapshot(&provider).await?;
        Ok((device, label, board, source, names))
    })?;
    Ok(Phone {
        key: DeviceKey(device.udid),
        label,
        source,
        names,
        device_id: device.device_id,
        board: Some(board),
        runtime,
    })
}

impl Phone {
    async fn current(&self) -> Result<UsbmuxdDevice> {
        let device = selected().await?;
        if self.key.0 != device.udid || self.device_id != device.device_id {
            return Err(LOST);
        }
        Ok(device)
    }

    /// The probe compares fresh service connections on the same USB attachment.
    pub fn reread(&mut self) -> Result<()> {
        self.board = None;
        let (board, source, names) = wait(&self.runtime, Duration::from_secs(12), async {
            let device = self.current().await?;
            snapshot(&device.to_provider(UsbmuxdAddr::default(), "homefolio")).await
        })?;
        self.source = source;
        self.names = names;
        self.board = Some(board);
        Ok(())
    }

    /// A reconnect, changed phone or ambiguous selection invalidates the session.
    pub fn connected(&mut self) -> bool {
        if self.board.is_some()
            && wait(&self.runtime, Duration::from_secs(2), self.current()).is_err()
        {
            self.board = None;
        }
        self.board.is_some()
    }

    /// Missing artwork is optional. A timeout or transport failure ends the session.
    pub fn icon(&mut self, identifier: &str) -> Result<Option<Vec<u8>>> {
        // A late reply on a timed-out stream could be mistaken for the next icon.
        let mut board = self.board.take().ok_or(LOST)?;
        let result = wait(&self.runtime, Duration::from_millis(1500), async {
            artwork(board.get_icon_pngdata(identifier.into()).await)
        })?;
        self.board = Some(board);
        Ok(result)
    }

    /// The Lock Screen wallpaper preview, else the Home Screen one. Missing, refused or
    /// unreadable is `Ok(None)`. After a timeout or a broken stream it opens a fresh
    /// SpringBoard client, so the next preview and the icon reads can go on. `Err` only
    /// when that fails.
    pub fn wallpaper(&mut self) -> Result<Option<(Backdrop, Vec<u8>)>> {
        self.wallpaper_within(Duration::from_secs(3), |phone| {
            wait(&phone.runtime, Duration::from_secs(12), async {
                let device = phone.current().await?;
                springboard(&device.to_provider(UsbmuxdAddr::default(), "homefolio"))
                    .await
                    .map_err(|e| match e {
                        LOST | UNLOCK | TRUST => e,
                        _ => WALLPAPER,
                    })
            })
        })
    }

    fn wallpaper_within(
        &mut self,
        limit: Duration,
        mut reconnect: impl FnMut(&Self) -> Result<SpringBoardServicesClient>,
    ) -> Result<Option<(Backdrop, Vec<u8>)>> {
        for backdrop in [Backdrop::Lock, Backdrop::Home] {
            let mut board = self.board.take().ok_or(LOST)?;
            let reply = wait(&self.runtime, limit, async {
                Ok(match backdrop {
                    Backdrop::Lock => board.get_lock_screen_wallpaper_preview_pngdata().await,
                    Backdrop::Home => board.get_home_screen_wallpaper_preview_pngdata().await,
                })
            });
            match reply {
                Ok(Ok(bytes)) => {
                    self.board = Some(board);
                    if png_within(&bytes, SCREEN_SIDE, SCREEN_BYTES).is_some() {
                        return Ok(Some((backdrop, bytes)));
                    }
                }
                Ok(Err(error)) if !transport(&error) => self.board = Some(board),
                // A late reply on this stream could be mistaken for the next request. Drop it.
                _ => {
                    drop(board);
                    self.board = Some(reconnect(self)?);
                }
            }
        }
        Ok(None)
    }
}

/// Which preview the phone gave. The Lock Screen one is the wallpaper photo with only the
/// clock and bars drawn in. The Home Screen one has the icons and labels drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    Lock,
    Home,
}

const WALLPAPER: &str = "Cannot read the wallpaper. Unlock the iPhone and retry";

// A wallpaper preview is a whole screen, so it gets a wider bound than an icon.
const SCREEN_SIDE: u32 = 4096;
const SCREEN_BYTES: usize = 16 * 1024 * 1024;

fn artwork(reply: std::result::Result<Vec<u8>, IdeviceError>) -> Result<Option<Vec<u8>>> {
    match reply {
        Ok(bytes) => Ok(png_size(&bytes).map(|_| bytes)),
        Err(IdeviceError::UnexpectedResponse(_) | IdeviceError::NotFound) => Ok(None),
        // idevice 0.1.68 returns the raw NotFound code with an optional error description.
        Err(IdeviceError::UnknownErrorType(s))
            if s == "NotFound" || s.starts_with("NotFound (") =>
        {
            Ok(None)
        }
        Err(error) => Err(failure(
            error,
            "Cannot read icons. Unlock the iPhone and retry",
        )),
    }
}

/// Check PNG framing and dimensions before passing icon bytes to the Mac decoder.
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    png_within(bytes, 1024, 4 * 1024 * 1024)
}

fn png_within(bytes: &[u8], side: u32, len: usize) -> Option<(u32, u32)> {
    let size = bytes.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")?;
    let w = u32::from_be_bytes(size.get(..4)?.try_into().ok()?);
    let h = u32::from_be_bytes(size.get(4..8)?.try_into().ok()?);
    ((1..=side).contains(&w)
        && (1..=side).contains(&h)
        && bytes.len() <= len
        && bytes.ends_with(b"\0\0\0\0IEND\xaeB\x60\x82"))
    .then_some((w, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    const ICON: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\0\0\0\0:~\x9bU\
        \0\0\0\nIDATx\x9cc\x60\0\0\0\x02\0\x01H\xaf\xa4q\0\0\0\0IEND\xaeB\x60\x82";

    #[test]
    fn storage_keys_are_stable_private_path_components() {
        let key = DeviceKey("synthetic/one".into()).storage_key();
        assert_eq!(key, DeviceKey("synthetic/one".into()).storage_key());
        assert_ne!(key, DeviceKey("synthetic/two".into()).storage_key());
        assert_eq!(key.len(), 64);
        assert!(key.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn no_network_and_no_guessing_between_devices() {
        let device = |connection_type| UsbmuxdDevice {
            device_id: 1,
            udid: "synthetic".into(),
            connection_type,
        };
        let wifi = device(Connection::Network([127, 0, 0, 1].into()));
        let usb = device(Connection::Usb);
        assert!(only_usb(&[]).is_err());
        assert!(only_usb(std::slice::from_ref(&wifi)).is_err());
        assert_eq!(
            only_usb(&[wifi, usb.clone()]).unwrap().connection_type,
            Connection::Usb
        );
        assert!(only_usb(&[usb.clone(), usb]).is_err());
    }

    #[test]
    fn missing_usb_attachment_reports_disconnect() {
        let error = UsbmuxdError::BadDevice.into();
        assert_eq!(failure(error, "Cannot reach lockdown"), LOST);
    }

    #[test]
    fn checks_png_header_before_reading_dimensions() {
        assert_eq!(png_size(ICON), Some((1, 1)));
        assert_eq!(png_size(&ICON[..20]), None);
        assert_eq!(png_size(&ICON[..ICON.len() - 1]), None);
        assert_eq!(png_size(&[0; 24]), None);
        let mut oversized = ICON.to_vec();
        oversized[16] = 1;
        assert_eq!(artwork(Ok(oversized)), Ok(None));
    }

    #[test]
    fn fake_springboard_distinguishes_missing_icon_from_disconnect() {
        fn send<T: Send>() {}
        send::<Phone>();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let (client, mut server) = tokio::io::duplex(8192);
        let mut phone = Phone {
            key: DeviceKey("synthetic".into()),
            label: "Example".into(),
            source: Value::Array(Vec::new()),
            names: BTreeMap::new(),
            device_id: 1,
            board: Some(SpringBoardServicesClient::new(idevice::Idevice::new(
                Box::new(client),
                "test",
            ))),
            runtime,
        };
        for reply in [
            Dictionary::new(),
            Dictionary::from_iter([("Error", "NotFound")]),
            Dictionary::from_iter([("Error", "NotFound"), ("ErrorDescription", "private")]),
            Dictionary::from_iter([("pngData", Value::Data(ICON.to_vec()))]),
        ] {
            let mut bytes = Vec::new();
            Value::Dictionary(reply)
                .to_writer_binary(&mut bytes)
                .unwrap();
            phone.runtime.block_on(async {
                server.write_u32(bytes.len() as u32).await.unwrap();
                server.write_all(&bytes).await.unwrap();
            });
        }
        assert_eq!(phone.icon("example.missing"), Ok(None));
        assert_eq!(phone.icon("example.absent"), Ok(None));
        assert_eq!(phone.icon("example.described"), Ok(None));
        assert_eq!(phone.icon("example.icon"), Ok(Some(ICON.to_vec())));
        drop(server);
        assert_eq!(phone.icon("example.lost"), Err(LOST));
        assert!(phone.board.is_none());
    }

    // A fake SpringBoard client and the server end that sends its replies.
    fn fake() -> (SpringBoardServicesClient, tokio::io::DuplexStream) {
        let (client, server) = tokio::io::duplex(1 << 20);
        let board = SpringBoardServicesClient::new(idevice::Idevice::new(Box::new(client), "test"));
        (board, server)
    }

    fn reply(runtime: &Runtime, server: &mut tokio::io::DuplexStream, reply: Dictionary) {
        let mut bytes = Vec::new();
        Value::Dictionary(reply)
            .to_writer_binary(&mut bytes)
            .unwrap();
        runtime.block_on(async {
            server.write_u32(bytes.len() as u32).await.unwrap();
            server.write_all(&bytes).await.unwrap();
        });
    }

    // The wallpaper names of the requests the fake SpringBoard has received so far.
    fn asked(runtime: &Runtime, server: &mut tokio::io::DuplexStream, count: usize) -> Vec<String> {
        use tokio::io::AsyncReadExt;
        (0..count)
            .map(|_| {
                let bytes = runtime.block_on(async {
                    let mut bytes = vec![0; server.read_u32().await.unwrap() as usize];
                    server.read_exact(&mut bytes).await.unwrap();
                    bytes
                });
                let request = Value::from_reader(std::io::Cursor::new(bytes)).unwrap();
                let name = request.as_dictionary().unwrap()["wallpaperName"].clone();
                name.into_string().unwrap()
            })
            .collect()
    }

    #[test]
    fn fake_springboard_wallpaper_asks_lock_first_and_failures_keep_the_session_for_icons() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let (board, mut server) = fake();
        let mut phone = Phone {
            key: DeviceKey("synthetic".into()),
            label: "Example".into(),
            source: Value::Array(Vec::new()),
            names: BTreeMap::new(),
            device_id: 1,
            board: Some(board),
            runtime,
        };
        let limit = Duration::from_millis(100);
        let unused = |_: &Phone| -> Result<SpringBoardServicesClient> { panic!("kept") };
        // A preview is a whole screen, far larger than an icon.
        let mut screen = ICON.to_vec();
        screen[16..24].copy_from_slice(&[0, 0, 4, 146, 0, 0, 9, 228]);
        let data = |bytes: &[u8]| Dictionary::from_iter([("pngData", Value::Data(bytes.to_vec()))]);
        let icon = data(ICON);
        let not_found = || Dictionary::from_iter([("Error", "NotFound")]);
        for answer in [
            // The Lock Screen preview answers: the Home Screen is not asked.
            data(&screen),
            // The Lock Screen gives nothing usable: the Home Screen is asked.
            data(b"junk"),
            data(&screen),
            not_found(),
            data(&screen),
            // Neither gives anything. Any completed error keeps the client.
            not_found(),
            Dictionary::from_iter([("Error", "PasswordProtected")]),
            Dictionary::from_iter([("Error", "Unexpected")]),
            data(b"junk"),
            icon.clone(),
        ] {
            reply(&phone.runtime, &mut server, answer);
        }
        let lock = Ok(Some((Backdrop::Lock, screen.clone())));
        let home = Ok(Some((Backdrop::Home, screen.clone())));
        assert_eq!(phone.wallpaper_within(limit, unused), lock);
        assert_eq!(asked(&phone.runtime, &mut server, 1), ["lockscreen"]);
        for _ in 0..2 {
            assert_eq!(phone.wallpaper_within(limit, unused), home);
            assert_eq!(
                asked(&phone.runtime, &mut server, 2),
                ["lockscreen", "homescreen"]
            );
        }
        for _ in 0..2 {
            assert_eq!(phone.wallpaper_within(limit, unused), Ok(None));
        }
        assert_eq!(phone.icon("example.icon"), Ok(Some(ICON.to_vec())));

        // No Lock Screen reply in time: the stream is dropped and the Home Screen is asked
        // on a fresh client.
        let (fresh, mut next) = fake();
        reply(&phone.runtime, &mut next, data(&screen));
        let mut fresh = Some(fresh);
        assert_eq!(
            phone.wallpaper_within(limit, |_| Ok(fresh.take().unwrap())),
            home
        );
        assert_eq!(asked(&phone.runtime, &mut next, 1), ["homescreen"]);
        // The old stream is closed, so a late reply on it can never be read.
        let late = phone.runtime.block_on(server.write_u32(1));
        assert!(late.is_err());
        reply(&phone.runtime, &mut next, icon.clone());
        assert_eq!(phone.icon("example.icon"), Ok(Some(ICON.to_vec())));

        // A broken stream reconnects the same way, for each preview that breaks it.
        drop(next);
        let (one, one_server) = fake();
        let (two, mut two_server) = fake();
        drop(one_server);
        let mut fresh = vec![two, one];
        assert_eq!(
            phone.wallpaper_within(limit, |_| Ok(fresh.pop().unwrap())),
            Ok(None)
        );
        assert!(fresh.is_empty());
        reply(&phone.runtime, &mut two_server, icon);
        assert_eq!(phone.icon("example.icon"), Ok(Some(ICON.to_vec())));

        // If reconnecting fails, the session ends with that error, as an icon read would.
        drop(two_server);
        assert_eq!(phone.wallpaper_within(limit, |_| Err(LOST)), Err(LOST));
        assert!(phone.board.is_none());
        assert_eq!(phone.wallpaper(), Err(LOST));
    }

    #[test]
    fn lock_and_trust_failures_never_include_device_messages() {
        assert_eq!(artwork(Err(IdeviceError::DeviceLocked)), Err(UNLOCK));
        assert_eq!(
            artwork(Err(IdeviceError::UnknownErrorType(
                "PasswordProtected (private)".into()
            ))),
            Err(UNLOCK)
        );
        assert_eq!(artwork(Err(IdeviceError::InvalidHostID)), Err(TRUST));
    }

    #[test]
    fn sorted_inventory_is_stable_and_the_draft_accepts_the_combined_source() {
        let fixture =
            Value::from_reader_xml(&include_bytes!("../tests/fixtures/phone.plist")[..]).unwrap();
        let fields = fixture.as_dictionary().unwrap();
        let combine = |inventory| {
            source(
                fields["iconState"].clone(),
                fields["metrics"].as_dictionary().unwrap().clone(),
                inventory,
            )
        };
        let mut inventory = fields["inventory"].as_array().unwrap().clone();
        let original = combine(inventory.clone()).unwrap();
        inventory.reverse();
        assert_eq!(combine(inventory).unwrap(), original);
        assert!(crate::Snapshot::parse(original).is_ok());
        assert!(combine(Vec::new()).is_err());
        assert!(combine(vec![Value::from("invalid")]).is_err());
    }
}
