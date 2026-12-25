use super::{Result, Snapshot, text};
use idevice::{
    IdeviceService,
    installation_proxy::InstallationProxyClient,
    lockdown::LockdownClient,
    provider::{IdeviceProvider, UsbmuxdProvider},
    springboardservices::SpringBoardServicesClient,
    usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdDevice},
};
use plist::{Dictionary, Value};
use std::time::{Duration, Instant};
use tokio::time::timeout;

fn only_usb(devices: &[UsbmuxdDevice]) -> Result<&UsbmuxdDevice> {
    let mut usb = devices
        .iter()
        .filter(|d| d.connection_type == Connection::Usb);
    let device = usb.next().ok_or("Connect a trusted iPhone by USB")?;
    if usb.next().is_some() {
        return Err("Multiple USB devices. Leave just the intended iPhone connected");
    }
    Ok(device)
}

fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let size = bytes.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")?;
    let w = u32::from_be_bytes(size.get(..4)?.try_into().ok()?);
    let h = u32::from_be_bytes(size.get(4..8)?.try_into().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

async fn identify(provider: &UsbmuxdProvider) -> Result<()> {
    let pairing = provider
        .get_pairing_file()
        .await
        .map_err(|_| "No accessible pairing record. Check Finder trust")?;
    let mut client = LockdownClient::connect(provider)
        .await
        .map_err(|_| "Cannot reach lockdown")?;
    client
        .start_session(&pairing)
        .await
        .map_err(|_| "Session refused. Unlock the iPhone and check Finder trust")?;
    for key in ["ProductType", "ProductVersion", "BuildVersion"] {
        let value = client
            .get_value(Some(key), None)
            .await
            .map_err(|_| "Cannot read model or OS version")?
            .into_string()
            .filter(|s| {
                !s.is_empty()
                    && s.len() < 32
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".,".contains(&b))
            })
            .ok_or("Unexpected model or OS version")?;
        if key == "ProductType" && !value.starts_with("iPhone") {
            return Err("Expected an iPhone");
        }
        println!("{key}={value}");
    }
    Ok(())
}

async fn read(provider: &UsbmuxdProvider) -> Result<Snapshot> {
    let mut board = SpringBoardServicesClient::connect(provider)
        .await
        .map_err(|_| "Cannot open SpringBoard")?;
    let state = board
        .get_icon_state(Some("2"))
        .await
        .map_err(|_| "Cannot read icon state")?;
    let metrics = board
        .get_homescreen_icon_metrics()
        .await
        .map_err(|_| "Cannot read icon metrics")?;
    let mut proxy = InstallationProxyClient::connect(provider)
        .await
        .map_err(|_| "Cannot open installation proxy")?;
    let attributes = [
        "CFBundleIdentifier",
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
        .map_err(|_| "Cannot browse app inventory")?;
    if inventory.is_empty() {
        return Err("Empty inventory response");
    }
    inventory.sort_by(|a, b| text(a, "CFBundleIdentifier").cmp(&text(b, "CFBundleIdentifier")));
    let snapshot = Snapshot {
        state,
        metrics,
        inventory,
    };
    let sample = snapshot.report_and_sample()?;
    let started = Instant::now();
    let mut sizes = Vec::new();
    for id in sample {
        let size = board
            .get_icon_pngdata(id.into())
            .await
            .ok()
            .as_deref()
            .and_then(png_size);
        sizes.push(match size {
            Some((w, h)) => format!("{w}x{h}"),
            None => "unavailable".into(),
        });
    }
    println!(
        "PNG headers=[{}] elapsed_ms={}",
        sizes.join(", "),
        started.elapsed().as_millis()
    );
    Ok(snapshot)
}

async fn compare() -> Result<()> {
    let addr = UsbmuxdAddr::default();
    let mut mux = addr
        .connect(1)
        .await
        .map_err(|_| "Cannot access local usbmuxd")?;
    let devices = mux
        .get_devices()
        .await
        .map_err(|_| "Cannot enumerate devices")?;
    let provider = only_usb(&devices)?.to_provider(addr, "homefolio-probe");
    identify(&provider).await?;
    println!("Read 1");
    let first = read(&provider).await?;
    println!("Read 2 (fresh service connections)");
    let second = read(&provider).await?;
    let layout = first.state == second.state;
    let metrics = first.metrics == second.metrics;
    let apps = first.inventory == second.inventory;
    println!("Equal across reads: layout={layout} metrics={metrics} inventory={apps}");
    if !(layout && metrics && apps) {
        return Err("Reads differ. Investigate before relying on this snapshot");
    }
    Ok(())
}

pub(super) async fn probe() -> Result<()> {
    timeout(Duration::from_secs(45), compare())
        .await
        .map_err(|_| "USB read timed out")?
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn checks_png_header_before_reading_dimensions() {
        let header = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\xb4\0\0\0\xb4";
        assert_eq!(png_size(header), Some((180, 180)));
        assert_eq!(png_size(&header[..20]), None);
        assert_eq!(png_size(&[0; 24]), None);
    }
}
