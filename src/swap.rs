use crate::{Draft, List, Snapshot, positions};
use plist::Value;
use std::collections::BTreeSet;

fn installed_id(app: &Value) -> Option<&str> {
    let app = app.as_dictionary()?;
    for key in ["IsPlaceholder", "IsDemotedApp"] {
        if let Some(flag) = app.get(key)
            && flag.as_boolean()?
        {
            return None;
        }
    }
    if let Some(tags) = app.get("SBAppTags") {
        for tag in tags.as_array()? {
            if tag.as_string()? == "hidden" {
                return None;
            }
        }
    }
    app.get("CFBundleIdentifier")?
        .as_string()
        .filter(|id| !id.trim().is_empty())
}

// Inspect the raw inventory before the editor filters hidden apps and deduplicates IDs.
fn check_apps(snapshot: &Snapshot) -> Result<(), &'static str> {
    let inventory = snapshot.source().as_dictionary().unwrap()["inventory"]
        .as_array()
        .unwrap();
    let mut available = BTreeSet::new();
    for app in inventory {
        if !available.insert(installed_id(app).ok_or("Ambiguous inventory")?) {
            return Err("Ambiguous inventory");
        }
    }
    for (id, _) in positions(snapshot.original()) {
        if snapshot.widget(id) {
            return Err("Widget or stack");
        }
        if !snapshot.movable(id) {
            return Err("Unsupported record");
        }
        let record = snapshot
            .record(id)
            .and_then(Value::as_dictionary)
            .ok_or("Unsupported record")?;
        let bundle = record
            .get("bundleIdentifier")
            .and_then(Value::as_string)
            .ok_or("Ambiguous app")?;
        if !available.remove(bundle)
            || record
                .get("displayIdentifier")
                .is_some_and(|v| v.as_string() != Some(bundle))
        {
            return Err("Ambiguous app");
        }
    }
    if !available.is_empty() {
        return Err("Unaccounted inventory");
    }
    Ok(())
}

impl Draft {
    /// Rehearse the two-app swap offline. A match cannot establish visibility, physical
    /// spacing or App Library membership. These still need independent inspection.
    pub fn rehearse_swap(&self) -> Result<Option<Value>, &'static str> {
        let snapshot = self.snapshot();
        let original = snapshot.original();
        let layout = self.layout();
        snapshot
            .validate(layout)
            .map_err(|_| "Invalid placements")?;
        if !self.shelf().is_empty() {
            return Err("Nonempty shelf");
        }
        if original.contains_key(&List::Page(1)) || layout.contains_key(&List::Page(1)) {
            return Err("Page count");
        }
        if original
            .keys()
            .chain(layout.keys())
            .any(|list| matches!(list, List::Folder(..)))
        {
            return Err("Folders");
        }
        check_apps(snapshot)?;
        let page = List::Page(0);
        let mut swapped = original[&page].clone();
        if swapped.iter().filter(|id| !id.is_gap()).count() != 2 {
            return Err("Expected two page apps");
        }
        if layout[&List::Dock] != original[&List::Dock] {
            return Err("Dock changed");
        }
        if layout[&List::Library] != original[&List::Library] {
            return Err("Off-page apps changed");
        }
        if layout == original {
            return Ok(None);
        }
        swapped.swap(0, 1);
        if layout[&page] != swapped {
            return Err("Page gaps");
        }
        Ok(Some(self.materialize()))
    }
}
