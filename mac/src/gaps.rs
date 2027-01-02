// The phone reports a page's icons in order and never their cells. What a verified write told
// it to keep is recorded per page in the phone's folder, and put back on every read whose page
// still holds the same icons in the same order.
use crate::storage;
use homefolio::{
    Pins,
    recovery::{Report, Status},
};
use plist::{Dictionary, Value};
use std::{collections::BTreeMap, fs, path::Path};

const FILE: &str = "gaps.plist";

fn pages(source: &Value) -> Option<&[Value]> {
    source
        .as_dictionary()?
        .get("iconState")?
        .as_array()?
        .get(1..)
}

// From `finish_device`, for every write that was sent. A write replaces every fixed cell on the
// phone, so the last record goes whatever the result. A result that is not verified records
// nothing: the pages then show packed until the next verified write.
pub(super) fn remember(dir: &Path, report: &Report) {
    let path = dir.join(FILE);
    let lists = pages(&report.approved.source).filter(|_| report.status == Status::Verified);
    let kept: Vec<_> = report
        .pins
        .iter()
        .filter_map(|(&page, fixed)| {
            let cells = fixed
                .iter()
                .map(|(app, &cell)| (app.clone(), Value::Integer(cell.into())))
                .collect();
            Some(Value::Dictionary(Dictionary::from_iter([
                ("page", Value::Integer((page as u64).into())),
                ("icons", lists?.get(page)?.clone()),
                ("cells", Value::Dictionary(cells)),
            ])))
        })
        .collect();
    if kept.is_empty() || storage::save(&path, &Value::Array(kept), true).is_err() {
        let _ = fs::remove_file(&path);
    }
}

// The fixed cells of each page of `source` that was sent with some and has not changed since.
// A page that still holds its icons keeps its cells. Cells whose page changed go to another
// page with the same icons, as after a page was added before it, unless that page has its own.
pub(super) fn recall(dir: &Path, source: &Value) -> BTreeMap<usize, Pins> {
    let kept = Value::from_file(dir.join(FILE))
        .ok()
        .and_then(Value::into_array)
        .unwrap_or_default();
    let lists = pages(source).unwrap_or_default();
    let entries: Vec<_> = kept
        .iter()
        .filter_map(|entry| {
            let entry = entry.as_dictionary()?;
            let page = entry.get("page")?.as_unsigned_integer()? as usize;
            let cells = entry
                .get("cells")?
                .as_dictionary()?
                .iter()
                .map(|(app, cell)| Some((app.clone(), cell.as_unsigned_integer()?)))
                .collect::<Option<Pins>>()?;
            Some((page, entry.get("icons")?, cells))
        })
        .collect();
    let stays = |page: usize, icons: &Value| lists.get(page) == Some(icons);
    let mut found: BTreeMap<usize, Pins> = entries
        .iter()
        .filter(|(page, icons, _)| stays(*page, icons))
        .map(|(page, _, cells)| (*page, cells.clone()))
        .collect();
    for (page, icons, cells) in &entries {
        if !stays(*page, icons)
            && let Some(moved) =
                (0..lists.len()).find(|at| lists[*at] == **icons && !found.contains_key(at))
        {
            found.insert(moved, cells.clone());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use homefolio::recovery::{Reading, fixture};

    fn report(status: Status, pins: &BTreeMap<usize, Pins>) -> Report {
        let approved = Reading {
            device: "test".into(),
            source: fixture(),
            inspected: true,
        };
        Report {
            status,
            observed: Some(approved.clone()),
            approved,
            recording_error: None,
            pins: pins.clone(),
            unseen: false,
        }
    }

    #[test]
    fn a_verified_write_records_its_fixed_cells_for_pages_that_stay_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let pins = BTreeMap::from([(0, Pins::from([("example.notes".to_owned(), 3)]))]);
        remember(dir.path(), &report(Status::Verified, &pins));
        assert_eq!(recall(dir.path(), &fixture()), pins);

        // The page holds the same icons in another order: its cells are unknown now.
        let mut moved = fixture();
        moved.as_dictionary_mut().unwrap()["iconState"]
            .as_array_mut()
            .unwrap()[1]
            .as_array_mut()
            .unwrap()
            .reverse();
        assert!(recall(dir.path(), &moved).is_empty());

        // A page added before it moves the cells with the page. Of two pages with the same
        // icons, the recorded one keeps them.
        let page = |source: &Value, at: usize| {
            source.as_dictionary().unwrap()["iconState"]
                .as_array()
                .unwrap()[at]
                .clone()
        };
        let insert = |source: &mut Value, at: usize, list: Value| {
            source.as_dictionary_mut().unwrap()["iconState"]
                .as_array_mut()
                .unwrap()
                .insert(at, list);
        };
        let mut shifted = fixture();
        insert(&mut shifted, 1, Value::Array(Vec::new()));
        assert_eq!(
            recall(dir.path(), &shifted),
            BTreeMap::from([(1, pins[&0].clone())])
        );
        let mut twice = fixture();
        insert(&mut twice, 2, page(&fixture(), 1));
        assert_eq!(recall(dir.path(), &twice), pins);
        let mut twice = fixture();
        insert(&mut twice, 1, page(&fixture(), 1));
        assert_eq!(recall(dir.path(), &twice), pins);

        // A result that is not verified, or a write without fixed cells, drops the record.
        remember(
            dir.path(),
            &report(Status::Unknown("Send timed out"), &pins),
        );
        assert!(!dir.path().join(FILE).exists());
        assert!(recall(dir.path(), &fixture()).is_empty());
        remember(dir.path(), &report(Status::Verified, &pins));
        assert!(dir.path().join(FILE).exists());
        remember(dir.path(), &report(Status::Verified, &BTreeMap::new()));
        assert!(!dir.path().join(FILE).exists());
    }
}
