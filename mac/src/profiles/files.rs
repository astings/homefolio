use super::*;
use homefolio::Snapshot;
use plist::{Dictionary, Value};
use std::io::ErrorKind;
use std::path::Path;

const DAMAGED: &str = "Damaged profile. The draft is unchanged.";

fn device(dir: &Path) -> &str {
    dir.file_name().unwrap().to_str().unwrap()
}

pub(super) fn inventory(source: &Value) -> Option<BTreeMap<&str, bool>> {
    source
        .as_dictionary()?
        .get("inventory")?
        .as_array()?
        .iter()
        .map(|app| {
            let app = app.as_dictionary()?;
            let id = app.get("CFBundleIdentifier")?.as_string()?;
            let offloaded = ["IsDemotedApp", "IsPlaceholder"].iter().any(|key| {
                app.get(key).is_some_and(|flag| {
                    flag.as_boolean() == Some(true) || flag.as_unsigned_integer() == Some(1)
                })
            });
            Some((id, offloaded))
        })
        .collect()
}

// The grids differ, so the profile cannot open. The app differences are listed with it.
fn grid_changed(saved: &Value, current: &Value) -> String {
    let (Some(before), Some(now)) = (inventory(saved), inventory(current)) else {
        return DAMAGED.into();
    };
    let mut issues = vec!["Grid changed".to_owned()];
    for id in before.keys() {
        if !now.contains_key(id) {
            issues.push(format!("Missing {id}"));
        }
    }
    for (id, offloaded) in now {
        if !before.contains_key(id) {
            issues.push(format!("New {id}"));
        }
        if offloaded && before.get(id) != Some(&true) {
            issues.push(format!("Offloaded or placeholder {id}"));
        }
    }
    issues.join(" · ")
}

// Placements are numbered by original list and slot, including folder pages. Gaps are not
// numbered.
fn placements(draft: &Draft) -> Vec<PlacementId> {
    let original = draft.snapshot().original();
    original
        .values()
        .flatten()
        .copied()
        .filter(|id| !id.is_gap())
        .collect()
}

// Version 2 stores each list with its key. A gap is -1. Version 3 adds created folders, by
// their id in the layout, and renamed folders, by slot. A created folder in a list is -2 for
// the first, -3 for the next and so on. `library` names the App Library's apps in slot order,
// which follows display names that the source does not hold.
pub fn encode(dir: &Path, draft: &Draft, layout: &Layout, folders: &Folders) -> Value {
    let slots: BTreeMap<_, _> = placements(draft)
        .into_iter()
        .enumerate()
        .map(|(slot, id)| (id, slot as i64))
        .chain(
            folders
                .created
                .keys()
                .enumerate()
                .map(|(k, &id)| (id, -2 - k as i64)),
        )
        .collect();
    let rows = layout
        .iter()
        .map(|(list, ids)| {
            let items = ids
                .iter()
                .map(|id| if id.is_gap() { -1 } else { slots[id] }.into())
                .collect();
            Dictionary::from_iter([
                ("list", plist::to_value(list).expect("list key")),
                ("items", Value::Array(items)),
            ])
            .into()
        })
        .collect();
    let named = |id: Value, name: &String| -> Value {
        Dictionary::from_iter([("id", id), ("name", name.as_str().into())]).into()
    };
    let created = folders
        .created
        .iter()
        .map(|(id, name)| named(plist::to_value(id).expect("folder id"), name))
        .collect();
    let renamed = folders
        .renamed
        .iter()
        .map(|(id, name)| named(slots[id].into(), name))
        .collect();
    let library = &draft.snapshot().original()[&List::Library];
    let library = library
        .iter()
        .map(|&id| bundle(draft, id).unwrap_or_default().into());
    Dictionary::from_iter([
        ("version", 3u64.into()),
        ("phone", device(dir).into()),
        ("source", draft.snapshot().source().clone()),
        ("lists", Value::Array(rows)),
        ("created", Value::Array(created)),
        ("renamed", Value::Array(renamed)),
        ("library", Value::Array(library.collect())),
    ])
    .into()
}

pub fn decode(dir: &Path, draft: &Draft, value: &Value) -> Result<(Layout, Folders), String> {
    let data = value.as_dictionary().ok_or(DAMAGED)?;
    let version = data.get("version").and_then(Value::as_unsigned_integer);
    if !matches!(version, Some(1..=3)) {
        return Err("Unsupported profile version".into());
    }
    if data.get("phone").and_then(Value::as_string) != Some(device(dir)) {
        return Err("Saved for a different phone".into());
    }
    let source = data.get("source").ok_or(DAMAGED)?;
    if source != draft.snapshot().source() {
        return remap(dir, draft, value, source).map(|(saved, _)| saved);
    }
    let rows = data.get("lists").and_then(Value::as_array).ok_or(DAMAGED)?;
    let original = draft.snapshot().original();
    let mut slots = placements(draft);
    // The App Library's slots follow display names, which the source does not hold: an app
    // renamed there moves them while the source stays equal. The file's list gives each slot
    // its app back. A list that is not the Library's apps is a damaged file.
    let library = &original[&List::Library];
    let apps = || library.iter().map(|&id| bundle(draft, id));
    if let Some(listed) = data.get("library").and_then(Value::as_array)
        && !apps().eq(listed.iter().map(Value::as_string))
    {
        let mut ids: BTreeMap<_, _> = apps().zip(library).collect();
        let named = listed.iter().map(|app| ids.remove(&app.as_string()));
        let named = named.collect::<Option<Vec<_>>>().ok_or(DAMAGED)?;
        if named.len() != library.len() {
            return Err(DAMAGED.into());
        }
        let moved: BTreeMap<_, _> = library.iter().zip(named).collect();
        for id in &mut slots {
            if let Some(&&app) = moved.get(id) {
                *id = app;
            }
        }
    }
    // Version 3's folder entries: an id or a slot, and a name.
    let named = |key| -> Result<Vec<(Value, String)>, String> {
        let Some(entries) = data.get(key) else {
            return Ok(Vec::new());
        };
        let entries = entries.as_array().ok_or(DAMAGED)?;
        let entry = |value: &Value| {
            let entry = value.as_dictionary()?;
            Some((
                entry.get("id")?.clone(),
                entry.get("name")?.as_string()?.to_owned(),
            ))
        };
        entries
            .iter()
            .map(|e| entry(e).ok_or(DAMAGED.into()))
            .collect()
    };
    let created = named("created")?
        .into_iter()
        .map(|(id, name)| Ok((plist::from_value(&id).map_err(|_| DAMAGED)?, name)))
        .collect::<Result<Vec<(PlacementId, String)>, String>>()?;
    let slot = |number: i64| -> Result<PlacementId, String> {
        Ok(match number {
            -1 if version >= Some(2) => PlacementId::GAP,
            n if n <= -2 && version == Some(3) => {
                usize::try_from(-2 - n)
                    .ok()
                    .and_then(|k| created.get(k))
                    .ok_or(DAMAGED)?
                    .0
            }
            n => *usize::try_from(n)
                .ok()
                .and_then(|n| slots.get(n))
                .ok_or(DAMAGED)?,
        })
    };
    let ids = |row: &Value| -> Result<Vec<PlacementId>, String> {
        let mut ids = Vec::new();
        for index in row.as_array().ok_or(DAMAGED)? {
            ids.push(slot(index.as_signed_integer().ok_or(DAMAGED)?)?);
        }
        Ok(ids)
    };
    let mut folders = Folders::default();
    folders.created.extend(created.iter().cloned());
    for (number, name) in named("renamed")? {
        let id = slot(number.as_signed_integer().ok_or(DAMAGED)?)?;
        folders.renamed.insert(id, name);
    }
    let mut target = Layout::new();
    if version >= Some(2) {
        for row in rows {
            let row = row.as_dictionary().ok_or(DAMAGED)?;
            let list = plist::from_value(row.get("list").ok_or(DAMAGED)?).map_err(|_| DAMAGED)?;
            let items = ids(row.get("items").ok_or(DAMAGED)?)?;
            if target.insert(list, items).is_some() {
                return Err(DAMAGED.into());
            }
        }
    } else {
        // Version 1 lists follow the original key order without gaps. Opening pads them.
        // Profiles saved before the App Library and shelf existed end at the last folder page.
        if rows.len() != original.len() && rows.len() + 2 != original.len() {
            return Err(DAMAGED.into());
        }
        for (&list, row) in original.keys().zip(rows) {
            target.insert(list, ids(row)?);
        }
        for (&list, ids) in original {
            target.entry(list).or_insert_with(|| ids.clone());
        }
    }
    draft
        .preview_folders(&target, &folders)
        .map_err(|_| DAMAGED)?;
    Ok((target, folders))
}

// An app's bundle identifier. None for a folder, a widget or a record the model keeps in place.
fn bundle(draft: &Draft, id: PlacementId) -> Option<&str> {
    let snapshot = draft.snapshot();
    if draft.is_folder(id) || snapshot.widget(id) || !snapshot.movable(id) {
        return None;
    }
    let record = snapshot.record(id)?.as_dictionary()?;
    record.get("bundleIdentifier")?.as_string()
}

// A folder's name in the source. "Folder" without one, as in the model.
fn folder_name(draft: &Draft, id: PlacementId) -> &str {
    let name = || {
        let record = draft.snapshot().record(id)?.as_dictionary()?;
        record.get("displayName")?.as_string()
    };
    name().filter(|name| !name.is_empty()).unwrap_or("Folder")
}

// Where a widget or a record the model keeps in place sits in the source: its list, with a
// folder by name, then its page cell or its index.
type Spot = (String, usize, usize);

// What tells a source's placements apart: apps by bundle identifier, the rest by their spot.
#[derive(Default)]
struct Identities<'a> {
    apps: BTreeMap<&'a str, PlacementId>,
    fixed: BTreeMap<Spot, (PlacementId, &'a Value)>,
}

fn identities(draft: &Draft) -> Result<Identities<'_>, String> {
    let snapshot = draft.snapshot();
    let mut found = Identities::default();
    for (&list, ids) in snapshot.original() {
        let place = match list {
            List::Folder(folder, page) => format!("Folder {page} {}", folder_name(draft, folder)),
            other => format!("{other:?}"),
        };
        for (index, (&id, cell)) in ids.iter().zip(draft.cells(list, ids)).enumerate() {
            if id.is_gap() || draft.is_folder(id) {
                continue;
            }
            if let Some(app) = bundle(draft, id) {
                if found.apps.insert(app, id).is_some() {
                    return Err(format!("Duplicate {app}"));
                }
                continue;
            }
            let record = snapshot.record(id).ok_or(DAMAGED)?;
            let spot = match list {
                List::Page(_) => (place.clone(), cell.row, cell.column),
                _ => (place.clone(), 0, index),
            };
            // Only two folders of one name hold records at the same spot.
            if found.fixed.insert(spot, (id, record)).is_some() {
                return Err("Duplicate folder name".into());
            }
        }
    }
    Ok(found)
}

// The layout and folders to restore, then how many apps are new on the Home Screen and how
// many the profile placed are gone.
type Opened = ((Layout, Folders), [usize; 2]);

// A profile saved from another layout of this phone. Its arrangement is read in a draft of its
// own source, then moved to the current layout: apps by bundle identifier, folders by name,
// widgets and records the model keeps in place by their spot, which must hold the same record
// in both layouts. The profile decides where everything it knows goes. Apps it does not know
// follow the last item of its last page, then fill new last pages. Apps that are gone leave
// their page cell empty.
fn remap(dir: &Path, draft: &Draft, value: &Value, source: &Value) -> Result<Opened, String> {
    let now = draft.snapshot();
    let home = &now.original()[&List::Library];
    // Library slots follow display-name order. A file that lists the Library gives the order
    // itself. An earlier file holds no names, and the current Library's names give the order
    // back while it holds every app the saved one held.
    let data = value.as_dictionary();
    let listed = data.and_then(|data| data.get("library")?.as_array());
    let names: BTreeMap<String, String> = match listed {
        Some(apps) => {
            let slots = apps.iter().enumerate();
            let key = |(slot, app): (usize, &Value)| {
                Some((app.as_string()?.to_owned(), format!("{slot:020}")))
            };
            slots.filter_map(key).collect()
        }
        None => {
            let name = |&id: &PlacementId| {
                let record = now.record(id)?.as_dictionary()?;
                let text = |key| Some(record.get(key)?.as_string()?.to_owned());
                Some((text("bundleIdentifier")?, text("displayName")?))
            };
            home.iter().filter_map(name).collect()
        }
    };
    let saved = Snapshot::parse_named(source.clone(), &names).map_err(|_| DAMAGED)?;
    let mut old = Draft::new(saved);
    let (layout, folders) = decode(dir, &old, value)?;
    let metrics = |source: &Value| Some(source.as_dictionary()?.get("metrics")?.clone());
    if metrics(source) != metrics(now.source()) {
        return Err(grid_changed(source, now.source()));
    }
    old.restore_folders(layout, &folders).map_err(|_| DAMAGED)?;
    let plan = old.layout();
    let (before, after) = (identities(&old)?, identities(draft)?);
    let same =
        before.fixed.len() == after.fixed.len()
            && before.fixed.iter().zip(&after.fixed).all(
                |((spot, (_, record)), (other, (_, current)))| spot == other && record == current,
            );
    if !same {
        return Err("Widgets or fixed items changed".into());
    }
    let shelved = &old.snapshot().original()[&List::Library];
    let apps = shelved.iter().map(|&id| bundle(&old, id));
    let ordered = match listed {
        Some(listed) if apps.eq(listed.iter().map(Value::as_string)) => true,
        Some(_) => return Err(DAMAGED.into()),
        None => shelved.iter().all(|&id| {
            let current = bundle(&old, id).and_then(|app| after.apps.get(app));
            current.is_some_and(|id| home.contains(id))
        }),
    };
    if !ordered && shelved.iter().any(|id| !plan[&List::Library].contains(id)) {
        return Err("App Library changed".into());
    }

    // The profile's placements in the current layout. One without an entry is gone.
    let mut to: BTreeMap<PlacementId, PlacementId> = before
        .fixed
        .values()
        .zip(after.fixed.values())
        .map(|(&(from, _), &(id, _))| (from, id))
        .collect();
    to.extend(
        before
            .apps
            .iter()
            .filter_map(|(app, &from)| Some((from, *after.apps.get(app)?))),
    );
    let folders = |layout: &Layout| -> Vec<PlacementId> {
        let first = |list: &List| match *list {
            List::Folder(id, 0) => Some(id),
            _ => None,
        };
        layout.keys().filter_map(first).collect()
    };
    let mut current = BTreeMap::<&str, Vec<PlacementId>>::new();
    for id in folders(now.original()) {
        current.entry(folder_name(draft, id)).or_default().push(id);
    }
    // A folder whose apps are all gone is left out.
    let mut kept = BTreeMap::<&str, Vec<PlacementId>>::new();
    for id in folders(plan) {
        let mut pages = plan.range(List::Folder(id, 0)..=List::Folder(id, usize::MAX));
        if pages.any(|(_, apps)| apps.iter().any(|app| to.contains_key(app))) {
            let name = old.folder_name(id).unwrap_or("Folder");
            kept.entry(name).or_default().push(id);
        }
    }
    // A folder keeps the current folder of its name when each side has one. A name the
    // current layout lacks is created. Created folders are numbered after the placements.
    let originals = now.original().values().flatten();
    let originals = originals.filter(|id| !id.is_gap()).count();
    let mut created = BTreeMap::new();
    for (name, ids) in kept {
        match (
            ids.as_slice(),
            current.get(name).map_or(&[][..], Vec::as_slice),
        ) {
            (&[from], &[id]) => {
                to.insert(from, id);
            }
            (_, []) => {
                for &from in &ids {
                    let number = Value::from((originals + created.len()) as u64);
                    let id: PlacementId = plist::from_value(&number).map_err(|_| DAMAGED)?;
                    created.insert(id, name.to_owned());
                    to.insert(from, id);
                }
            }
            _ => return Err(format!("Duplicate folder {name}")),
        }
    }

    let mut target = Layout::new();
    let mut missing = 0;
    for (&list, ids) in plan {
        let mut items = Vec::new();
        for &id in ids {
            match to.get(&id) {
                Some(&id) => items.push(id),
                None if id.is_gap() => items.push(id),
                None => {
                    // Other lists close up.
                    if matches!(list, List::Page(_)) {
                        items.push(PlacementId::GAP);
                    }
                    if list != List::Library && !old.is_folder(id) {
                        missing += 1;
                    }
                }
            }
        }
        let list = match list {
            // An emptied folder page goes.
            List::Folder(folder, _) => {
                let Some(&folder) = to.get(&folder).filter(|_| !items.is_empty()) else {
                    continue;
                };
                let pages =
                    target.range(List::Folder(folder, 0)..=List::Folder(folder, usize::MAX));
                List::Folder(folder, pages.count())
            }
            other => other,
        };
        target.insert(list, items);
    }
    let unknown =
        |id: &PlacementId| bundle(draft, *id).is_some_and(|app| !before.apps.contains_key(app));
    // The Library keeps its order. Apps the profile sends there follow.
    let wanted = target.remove(&List::Library).unwrap_or_default();
    let stay = |id: &PlacementId| wanted.contains(id) || unknown(id);
    let mut library: Vec<_> = home.iter().copied().filter(stay).collect();
    library.extend(wanted.iter().copied().filter(|id| !home.contains(id)));
    target.insert(List::Library, library);
    let placed = now
        .original()
        .iter()
        .filter(|(list, _)| **list != List::Library);
    let new: Vec<_> = placed
        .flat_map(|(_, ids)| ids)
        .copied()
        .filter(unknown)
        .collect();
    let pages = target.keys().filter(|list| matches!(list, List::Page(_)));
    let pages = pages.count();
    let last = target.get_mut(&List::Page(pages.saturating_sub(1)));
    let last = last.ok_or(DAMAGED)?;
    let after = last
        .iter()
        .rposition(|id| !id.is_gap())
        .map_or(0, |at| at + 1);
    let mut rest = new.iter().copied();
    for (cell, id) in last[after..].iter_mut().zip(rest.by_ref()) {
        *cell = id;
    }
    let (columns, rows) = now.grid(List::Page(0));
    let rest: Vec<_> = rest.collect();
    for (extra, ids) in rest.chunks(columns * rows).enumerate() {
        target.insert(List::Page(pages + extra), ids.to_vec());
    }

    // The model validates the result on a copy, which also pads the pages.
    let folders = Folders {
        created,
        renamed: BTreeMap::new(),
    };
    let mut copy = draft.clone();
    copy.restore_folders(target, &folders)
        .map_err(|_| "Does not fit the current layout")?;
    Ok((
        (copy.layout().clone(), copy.folders()),
        [new.len(), missing],
    ))
}

// `decode`, with the counts the picker shows.
fn open(dir: &Path, draft: &Draft, value: &Value) -> Result<Opened, String> {
    match value.as_dictionary().and_then(|data| data.get("source")) {
        Some(source) if source != draft.snapshot().source() => remap(dir, draft, value, source),
        _ => Ok((decode(dir, draft, value)?, [0; 2])),
    }
}

// "2 new · 1 missing". Nothing when the profile holds every app and all of them are here.
fn note(counts: [usize; 2]) -> String {
    let parts = counts.iter().zip(["new", "missing"]);
    let parts = parts.filter(|(count, _)| **count > 0);
    let parts: Vec<_> = parts
        .map(|(count, label)| format!("{count} {label}"))
        .collect();
    parts.join(" · ")
}

fn path(dir: &Path, name: &str) -> std::path::PathBuf {
    dir.join("profiles").join(format!("{name}.plist"))
}

pub(super) fn load(dir: &Path, draft: &Draft) -> Result<Vec<Profile>, String> {
    let files = match fs::read_dir(dir.join("profiles")) {
        Ok(files) => files,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("Cannot read the profile folder".into()),
    };
    let mut profiles = Vec::new();
    for file in files {
        let file = file.map_err(|_| "Cannot read a profile entry")?;
        let path = file.path();
        if path.extension().and_then(|s| s.to_str()) != Some("plist")
            || !file.file_type().is_ok_and(|t| t.is_file())
        {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("Invalid profile filename")?;
        let opened = Value::from_file(&path)
            .map_err(|_| DAMAGED.to_owned())
            .and_then(|data| open(dir, draft, &data));
        let (layout, note) = match opened {
            Ok((saved, counts)) => (Ok(saved), note(counts)),
            Err(issue) => (Err(issue), String::new()),
        };
        profiles.push(Profile {
            name: name.to_owned(),
            layout,
            note,
        });
    }
    profiles.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(profiles)
}

pub(super) fn save(
    dir: &Path,
    draft: &Draft,
    layout: &Layout,
    folders: &Folders,
    name: &str,
    rename: Option<&str>,
) -> Result<(), String> {
    if name.is_empty()
        || name.len() > 96
        || name.starts_with('.')
        || name.contains(['/', ':', '\\'])
        || name.contains(char::is_control)
    {
        return Err("Choose a short name without a leading dot, slash or colon".into());
    }
    let data = encode(dir, draft, layout, folders);
    crate::storage::save(&path(dir, name), &data, false).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => "Name already in use",
        _ => "Could not save this profile",
    })?;
    if let Some(old) = rename {
        let previous = path(dir, old);
        // The old file may be version 1, so compare what it opens as.
        let kept = Value::from_file(&previous).map_err(|_| DAMAGED.to_owned());
        let saved = (layout.clone(), folders.clone());
        if kept.and_then(|old| decode(dir, draft, &old)) != Ok(saved)
            || fs::remove_file(previous).is_err()
        {
            return Err("Saved a copy. The previous profile was kept.".into());
        }
    }
    Ok(())
}
