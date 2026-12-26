use super::*;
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

fn differences(saved: &Value, current: &Value) -> String {
    let (Some(before), Some(now)) = (inventory(saved), inventory(current)) else {
        return DAMAGED.into();
    };
    let mut issues = Vec::new();
    if saved.as_dictionary().unwrap().get("metrics")
        != current.as_dictionary().unwrap().get("metrics")
    {
        issues.push("Grid changed".into());
    }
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
    if issues.is_empty() {
        return "Original layout or app metadata changed".into();
    }
    issues.join(" · ")
}

// Version 1 numbers placements by original list and slot, including folder pages.
fn encode(dir: &Path, draft: &Draft, layout: &Layout) -> Value {
    let slots: BTreeMap<_, _> = draft
        .snapshot()
        .original()
        .values()
        .flatten()
        .enumerate()
        .map(|(slot, id)| (*id, slot as u64))
        .collect();
    let rows = layout
        .values()
        .map(|ids| Value::Array(ids.iter().map(|id| slots[id].into()).collect()))
        .collect();
    Dictionary::from_iter([
        ("version", 1u64.into()),
        ("phone", device(dir).into()),
        ("source", draft.snapshot().source().clone()),
        ("lists", Value::Array(rows)),
    ])
    .into()
}

fn decode(dir: &Path, draft: &Draft, value: &Value) -> Result<Layout, String> {
    let data = value.as_dictionary().ok_or(DAMAGED)?;
    if data.get("version").and_then(Value::as_unsigned_integer) != Some(1) {
        return Err("Unsupported profile version".into());
    }
    if data.get("phone").and_then(Value::as_string) != Some(device(dir)) {
        return Err("Saved for a different phone".into());
    }
    let source = data.get("source").ok_or(DAMAGED)?;
    if source != draft.snapshot().source() {
        return Err(differences(source, draft.snapshot().source()));
    }
    let rows = data.get("lists").and_then(Value::as_array).ok_or(DAMAGED)?;
    let original = draft.snapshot().original();
    // Profiles saved before the App Library and shelf existed end at the last folder page.
    if rows.len() != original.len() && rows.len() + 2 != original.len() {
        return Err(DAMAGED.into());
    }
    let slots: Vec<_> = original.values().flatten().copied().collect();
    let mut target = Layout::new();
    for (&list, row) in original.keys().zip(rows) {
        let mut ids = Vec::new();
        for index in row.as_array().ok_or(DAMAGED)? {
            let slot = usize::try_from(index.as_unsigned_integer().ok_or(DAMAGED)?)
                .map_err(|_| DAMAGED)?;
            ids.push(*slots.get(slot).ok_or(DAMAGED)?);
        }
        target.insert(list, ids);
    }
    for (&list, ids) in original {
        target.entry(list).or_insert_with(|| ids.clone());
    }
    draft.preview_layout(&target).map_err(|_| DAMAGED)?;
    Ok(target)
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
        let layout = Value::from_file(&path)
            .map_err(|_| DAMAGED.to_owned())
            .and_then(|data| decode(dir, draft, &data));
        profiles.push(Profile {
            name: name.to_owned(),
            layout,
        });
    }
    profiles.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(profiles)
}

pub(super) fn save(
    dir: &Path,
    draft: &Draft,
    layout: &Layout,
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
    let data = encode(dir, draft, layout);
    crate::storage::save(&path(dir, name), &data, false).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => "Name already in use",
        _ => "Could not save this profile",
    })?;
    if let Some(old) = rename {
        let previous = path(dir, old);
        if Value::from_file(&previous).ok().as_ref() != Some(&data)
            || fs::remove_file(previous).is_err()
        {
            return Err("Saved a copy. The previous profile was kept.".into());
        }
    }
    Ok(())
}
