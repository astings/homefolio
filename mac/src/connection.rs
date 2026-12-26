use crate::Editor;
use gpui::{AsyncWindowContext, Context, Image, ImageFormat, Task, WeakEntity, Window};
use homefolio::{Draft, PlacementId, Snapshot, usb};
use plist::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::Duration,
};

#[derive(Default)]
pub(super) struct Connection {
    device: Option<(usb::DeviceKey, String)>,
    notice: &'static str,
    busy: bool,
    // Dropping the previous task cancels delivery of late artwork and connection events.
    session: Option<Task<()>>,
}

impl Connection {
    pub fn storage_key(&self) -> String {
        self.device
            .as_ref()
            .map_or_else(|| "demo".into(), |(key, _)| key.storage_key())
    }

    pub fn label(&self) -> &str {
        self.device
            .as_ref()
            .map_or("Offline sample", |(_, label)| label)
    }

    pub fn live(&self) -> bool {
        self.device.is_some()
    }

    pub fn busy(&self) -> bool {
        self.busy
    }

    pub fn notice(&self) -> &str {
        self.notice
    }

    pub fn button(&self) -> &'static str {
        if self.busy {
            "Reading…"
        } else if self.live() {
            "Recheck iPhone"
        } else {
            "Read iPhone"
        }
    }
}

impl Editor {
    pub(super) fn read_usb(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.connection.busy {
            return;
        }
        self.revoke();
        self.connection.busy = true;
        self.connection.notice = "Reading over USB…";
        self.connection.session = Some(cx.spawn_in(window, async move |this, cx| {
            if let Err(message) = read_and_watch(&this, cx).await {
                let _ = this.update(cx, |editor, cx| {
                    editor.connection.busy = false;
                    editor.connection.notice = message;
                    cx.notify();
                });
            }
        }));
        cx.notify();
    }
}

fn replace_draft(draft: &Draft, source: &Value, same_phone: bool) -> Result<bool, &'static str> {
    if same_phone && draft.snapshot().source() == source {
        Ok(false)
    } else if !draft.preview().is_empty() {
        Err("Different source. Draft kept. Discard edits before reading it again.")
    } else {
        Ok(true)
    }
}

async fn read_and_watch(
    this: &WeakEntity<Editor>,
    cx: &mut AsyncWindowContext,
) -> Result<(), &'static str> {
    let executor = cx.background_executor().clone();
    let mut phone = executor.spawn(async { usb::read() }).await?;
    let source = std::mem::replace(&mut phone.source, Value::Array(Vec::new()));
    let mut pending = this
        .update_in(cx, |editor, window, cx| {
            let same_phone = editor
                .connection
                .device
                .as_ref()
                .is_some_and(|(key, _)| *key == phone.key);
            let snapshot = match replace_draft(&editor.draft, &source, same_phone)? {
                true => Some(
                    Snapshot::parse_named(source, &phone.names)
                        .map_err(|_| "Unsupported layout. The current draft was kept.")?,
                ),
                false => None,
            };
            // Set first: installing loads the wallpaper saved for this phone.
            editor.connection.device = Some((phone.key.clone(), phone.label.clone()));
            if let Some(snapshot) = snapshot {
                editor.install(Draft::new(snapshot), window, cx);
            }
            editor.connection.busy = false;
            editor.connection.notice = "USB · Loading icons";
            cx.notify();
            Ok::<_, &'static str>(artwork(&editor.draft))
        })
        .map_err(|_| "Window closed")??;

    // One read of the wallpaper before the icons. A miss only sets a notice. `Err` means the
    // session could not continue, so the read ends with that message.
    let wallpaper;
    (phone, wallpaper) = executor
        .spawn(async move {
            let wallpaper = phone.wallpaper();
            (phone, wallpaper)
        })
        .await;
    let wallpaper = wallpaper?;
    this.update(cx, |editor, cx| {
        match wallpaper {
            Some(png) => editor.save_phone_wallpaper(png),
            None => editor.status = "The iPhone did not provide its wallpaper".into(),
        }
        cx.notify();
    })
    .map_err(|_| "Window closed")?;

    while !pending.is_empty() {
        let visible = this
            .read_with(cx, |editor, _| editor.visible())
            .map_err(|_| "Window closed")?;
        pending.sort_by_key(|(_, ids)| !ids.iter().any(|id| visible.contains(id)));
        let batch: Vec<_> = pending.drain(..pending.len().min(4)).collect();
        let updates;
        (phone, updates) = executor
            .spawn(async move {
                let mut updates = Vec::new();
                for (identifier, ids) in batch {
                    let image = phone
                        .icon(&identifier)?
                        .map(|png| Arc::new(Image::from_bytes(ImageFormat::Png, png)));
                    updates.push((ids, image));
                }
                Ok::<_, &'static str>((phone, updates))
            })
            .await?;
        this.update(cx, |editor, cx| {
            for (ids, image) in updates {
                for id in ids {
                    if let Some(icon) = &image {
                        editor.icons.insert(id, icon.clone());
                    } else {
                        editor.icons.remove(&id);
                    }
                }
            }
            cx.notify();
        })
        .map_err(|_| "Window closed")?;
    }
    this.update(cx, |editor, cx| {
        editor.connection.notice = "USB · Read only";
        cx.notify();
    })
    .map_err(|_| "Window closed")?;
    loop {
        executor.timer(Duration::from_secs(2)).await;
        phone = executor
            .spawn(async move { phone.connected().then_some(phone) })
            .await
            .ok_or("Disconnected. Draft kept. Reconnect and recheck.")?;
    }
}

// Request each identifier once per read, even when the app has several placements.
fn artwork(draft: &Draft) -> Vec<(String, Vec<PlacementId>)> {
    let snapshot = draft.snapshot();
    let inventory: BTreeSet<_> = snapshot.source().as_dictionary().unwrap()["inventory"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item.as_dictionary()?.get("CFBundleIdentifier")?.as_string())
        .collect();
    let mut requests = BTreeMap::<_, Vec<_>>::new();
    for &id in draft.layout().values().flatten().filter(|id| !id.is_gap()) {
        let item = snapshot.record(id).unwrap().as_dictionary().unwrap();
        if item.contains_key("gridSize") {
            continue;
        }
        let identifier = item
            .get("bundleIdentifier")
            .and_then(Value::as_string)
            .or_else(|| {
                item.get("displayIdentifier")?
                    .as_string()
                    .filter(|key| inventory.contains(key))
            });
        if let Some(key) = identifier.filter(|s| !s.is_empty()) {
            requests.entry(key.to_owned()).or_default().push(id);
        }
    }
    requests.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use homefolio::{List, Position};

    #[cfg(debug_assertions)]
    #[test]
    fn mcp_opens_a_separate_unshared_sample_during_a_phone_read() {
        let mut app = gpui::TestAppContext::single();
        let (editor, cx) = app.add_window_view(Editor::new);
        let original = cx.windows()[0];
        cx.simulate_resize(gpui::size(gpui::px(610.), gpui::px(650.)));
        cx.simulate_keystrokes("d space right enter");
        editor.update(cx, |e, cx| {
            e.connection.busy = true;
            cx.notify();
        });
        cx.update(|w, app| w.draw(app).clear(app));
        let mcp = cx.debug_bounds("sharing").expect("MCP toolbar button");
        cx.simulate_click(mcp.center(), Default::default());
        cx.update(|w, app| w.draw(app).clear(app));
        assert!(cx.debug_bounds("test-server").is_some());
        assert!(cx.debug_bounds("share-start").is_none());
        let open = cx.debug_bounds("open-sample").expect("Open offline sample");
        cx.simulate_click(open.center(), Default::default());
        cx.run_until_parked();
        assert_eq!(cx.windows().len(), 2);
        let other = cx.windows().into_iter().find(|w| *w != original).unwrap();
        let mut sample = gpui::VisualTestContext::from_window(other, cx);
        sample.update(|w, app| w.draw(app).clear(app));
        let start = sample
            .debug_bounds("share-start")
            .expect("Share sample draft");
        assert!(sample.debug_bounds("share-revoke").is_none());
        sample.simulate_click(start.center(), Default::default());
        sample.update(|w, app| w.draw(app).clear(app));
        assert!(sample.debug_bounds("share-revoke").is_some());
        editor.read_with(cx, |e, _| assert!(e.share.is_none()));
        sample.simulate_keystrokes("cmd-w");
        cx.run_until_parked();
        assert_eq!(cx.windows(), [original]);
        cx.simulate_keystrokes("escape cmd-k");
        editor.read_with(cx, |e, _| {
            assert!(e.sharing && e.share.is_none() && e.connection.busy());
            assert_eq!(e.draft.preview().len(), 2);
        });
    }

    fn sample() -> Draft {
        let source =
            Value::from_reader_xml(&include_bytes!("../../tests/fixtures/phone.plist")[..])
                .unwrap();
        Draft::new(Snapshot::parse(source).unwrap())
    }

    #[test]
    fn matching_reconnect_retains_edits_and_other_sources_cannot_replace_them() {
        let mut draft = sample();
        let source = draft.snapshot().source().clone();
        let calls = draft.layout()[&List::Dock][0];
        draft
            .move_item(
                calls,
                Position {
                    list: List::Dock,
                    index: 1,
                },
            )
            .unwrap();
        assert_eq!(replace_draft(&draft, &source, true), Ok(false));
        assert!(replace_draft(&draft, &source, false).is_err());
        let changed = draft.materialize();
        assert!(replace_draft(&draft, &changed, true).is_err());
        assert!(draft.undo());
        assert_eq!(replace_draft(&draft, &changed, true), Ok(true));
    }

    #[test]
    fn icon_requests_cover_folders_repeated_placements_and_the_app_library() {
        let requests: BTreeMap<_, _> = artwork(&sample()).into_iter().collect();
        assert_eq!(requests.len(), 7);
        assert_eq!(requests["example.maps"].len(), 2);
        assert_ne!(requests["example.bus"], requests["example.trains"]);
        assert!(requests.contains_key("example.meter"));
        assert!(!requests.contains_key("example.opaque"));
        // The App Library panel shows unplaced apps, so they need art too.
        assert!(requests.contains_key("example.unplaced"));
    }
}
