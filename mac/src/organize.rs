use crate::layout::{locate, name};
use homefolio::{Draft, Error, Layout, List, PlacementId, Position};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub(super) enum Scope<'a> {
    Selection(&'a [PlacementId]),
    Page(List),
    All,
}

#[derive(Clone, Copy)]
pub(super) enum Order<'a> {
    Name,
    Color(&'a BTreeMap<PlacementId, u32>),
    Category(&'a BTreeMap<PlacementId, List>),
}

/// Return ordinary apps in layout order, independent of click order.
pub(super) fn candidates(draft: &Draft, scope: Scope) -> Vec<PlacementId> {
    let mut apps = Vec::new();
    for (&list, items) in draft.layout() {
        for &id in items {
            let included = match scope {
                Scope::Selection(ids) => ids.contains(&id),
                Scope::Page(page) => list == page,
                Scope::All => matches!(list, List::Page(_)),
            };
            if included
                && draft.snapshot().movable(id)
                && !draft.snapshot().widget(id)
                && !draft.layout().contains_key(&List::Folder(id, 0))
            {
                apps.push(id);
            }
        }
    }
    apps
}

/// One category under New folders: the apps that move, into a new folder named after the
/// category or into the one folder that already has that name.
#[derive(Debug, PartialEq)]
pub(super) struct Step {
    pub name: String,
    pub apps: Vec<PlacementId>,
    pub new: bool,
}

/// What New folders would do: a copy of the draft with every step the model accepts, those
/// steps, and the first refusal.
pub(super) struct FolderPlan {
    pub draft: Draft,
    pub steps: Vec<Step>,
    pub refused: Option<Error>,
}

/// Categories go into folders one at a time, in name order, on a copy of the draft. A category
/// named like exactly one folder in the layout adds its apps in scope to that folder, after its
/// last app, as a drop on the folder does. Any other category with at least two apps in scope
/// becomes a new folder at its first app's place, which cannot be in a folder or the App
/// Library, so such apps go last. A step the model refuses is left out and its apps stay in
/// place.
pub(super) fn into_folders(
    draft: &Draft,
    scope: Scope,
    categories: &BTreeMap<PlacementId, &str>,
) -> FolderPlan {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for id in candidates(draft, scope) {
        if let Some(&category) = categories.get(&id) {
            groups.entry(category).or_default().push(id);
        }
    }
    let mut plan = FolderPlan {
        draft: draft.clone(),
        steps: Vec::new(),
        refused: None,
    };
    for (category, mut apps) in groups {
        let copy = &mut plan.draft;
        let mut named = copy.layout().keys().filter_map(|list| match *list {
            List::Folder(id, 0) if name(copy, id) == category => Some(id),
            _ => None,
        });
        let existing = named.next().filter(|_| named.next().is_none());
        let result = if let Some(folder) = existing {
            apps.retain(
                |&id| !matches!(locate(copy, id).list, List::Folder(at, _) if at == folder),
            );
            if apps.is_empty() {
                continue;
            }
            let list = List::Folder(folder, copy.folder_pages(folder) - 1);
            let index = copy.layout()[&list].len();
            copy.move_items(&apps, Position { list, index })
        } else if apps.len() < 2 {
            continue;
        } else {
            apps.sort_by_key(|&id| {
                matches!(locate(copy, id).list, List::Folder(..) | List::Library)
            });
            copy.create_folder(&apps, category).map(drop)
        };
        match result {
            Ok(()) => plan.steps.push(Step {
                name: category.to_owned(),
                apps,
                new: existing.is_none(),
            }),
            Err(error) => {
                plan.refused.get_or_insert(error);
            }
        }
    }
    plan
}

/// A copy of the draft with the folders on the pages in scope emptied onto those pages.
/// A folder that holds a protected app stays. Under `Scope::All` the apps that find no cell
/// on their page take the free cells of the other pages, in page order, and only then new
/// last pages. A selection or a folder page has nothing to unpack.
pub(super) fn unpacked(draft: &Draft, scope: Scope) -> Result<Draft, Error> {
    let mut copy = draft.clone();
    let only = match scope {
        Scope::All => None,
        Scope::Page(page @ List::Page(_)) => Some(page),
        _ => return Ok(copy),
    };
    let folders: Vec<_> = draft
        .layout()
        .iter()
        .filter(|&(&list, _)| matches!(list, List::Page(_)) && only.is_none_or(|page| page == list))
        .flat_map(|(_, ids)| ids.iter().copied())
        .filter(|&id| draft.folder_pages(id) > 0)
        .collect();
    let parked = draft.shelf().len();
    for id in folders {
        match copy.dissolve_folder(id) {
            Ok(()) | Err(Error::Fixed(_)) => {}
            Err(error) => return Err(error),
        }
    }
    // Dissolving appends to the shelf, so what follows the parked items came out of folders.
    let over = copy.shelf()[parked..].to_vec();
    if over.is_empty() {
        return Ok(copy);
    }
    if let Some(page) = only {
        return Err(Error::Overflow(page));
    }
    let mut next = copy.layout().clone();
    next.get_mut(&List::Shelf).expect("shelf").truncate(parked);
    let mut over = over.into_iter();
    for (_, ids) in next
        .iter_mut()
        .filter(|(list, _)| matches!(list, List::Page(_)))
    {
        // A cell before a protected record stays free: an app there would change the record's
        // place among the page's items.
        let fixed = |id: &PlacementId| !id.is_gap() && !draft.snapshot().movable(*id);
        let from = ids.iter().rposition(fixed).map_or(0, |at| at + 1);
        let free = ids[from..].iter_mut().filter(|id| id.is_gap());
        for (cell, app) in free.zip(over.by_ref()) {
            *cell = app;
        }
    }
    let rest: Vec<_> = over.collect();
    let (columns, rows) = draft.snapshot().grid(List::Page(0));
    for (extra, apps) in rest.chunks(columns * rows).enumerate() {
        next.insert(List::Page(copy.page_count() + extra), apps.to_vec());
    }
    copy.replace_layout(next)?;
    Ok(copy)
}

/// Unclassified apps and missing artwork reserve their slots in the relevant mode.
/// Pages the result touches are packed again in their new order, so organizing closes them.
pub(super) fn propose(draft: &Draft, scope: Scope, order: Order) -> Result<Layout, Error> {
    let mut apps = candidates(draft, scope);
    match order {
        Order::Name => apps.sort_by_cached_key(|&id| name(draft, id).to_lowercase()),
        Order::Color(colors) => {
            apps.retain(|id| colors.contains_key(id));
            apps.sort_by_key(|id| colors[id]);
        }
        Order::Category(targets) => apps.retain(|id| targets.contains_key(id)),
    }

    let mut layout = draft.layout().clone();
    let included: BTreeSet<_> = apps.iter().copied().collect();
    let targets = match order {
        Order::Category(targets) => targets.values().copied().collect(),
        _ => BTreeSet::new(),
    };
    let mut touched = Vec::new();
    for (&list, items) in &mut layout {
        if matches!(list, List::Page(_))
            && (targets.contains(&list) || items.iter().any(|id| included.contains(id)))
        {
            items.retain(|id| !id.is_gap());
            touched.push(list);
        }
    }
    let before = layout.clone();
    if let Order::Category(targets) = order {
        let mut groups = Layout::new();
        for id in apps {
            let list = targets[&id];
            if list == List::Dock || !layout.contains_key(&list) {
                return Err(Error::InvalidList(list));
            }
            groups.entry(list).or_default().push(id);
        }
        for (&list, items) in &mut layout {
            let mut group = groups.remove(&list).unwrap_or_default().into_iter();
            items.clear();
            for (index, &id) in before[&list].iter().enumerate() {
                if included.contains(&id) {
                    items.extend(group.next());
                } else {
                    // Dense lists cannot leave a gap before an excluded item.
                    if items.len() != index {
                        return Err(Error::Fixed(id));
                    }
                    items.push(id);
                }
            }
            items.extend(group);
        }
    } else {
        let slots = layout
            .values_mut()
            .flatten()
            .filter(|id| included.contains(*id));
        for (slot, id) in slots.zip(apps) {
            *slot = id;
        }
    }
    for list in touched {
        let List::Page(page) = list else { continue };
        let items: Vec<_> = layout[&list]
            .iter()
            .copied()
            .filter(|&id| draft.snapshot().movable(id))
            .collect();
        layout.insert(list, draft.packed_page(page, &items)?);
    }
    draft.snapshot().validate(&layout)?;
    Ok(layout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    // Organizing returns touched pages without gaps. The sample's gaps all trail, so
    // dropping them compares the arrangement.
    fn packed(layout: &Layout) -> Layout {
        let mut layout = layout.clone();
        layout
            .values_mut()
            .for_each(|ids| ids.retain(|id| !id.is_gap()));
        layout
    }

    fn named(draft: &Draft, label: &str) -> PlacementId {
        draft
            .layout()
            .values()
            .flatten()
            .copied()
            .find(|&id| name(draft, id) == label)
            .unwrap()
    }

    #[test]
    fn business_and_entertainment_use_only_chosen_slots_and_undo_together() {
        for folders in [false, true] {
            let mut draft = sample::load();
            let original = draft.layout().clone();
            let destination = |label, page| {
                if folders {
                    List::Folder(named(&draft, label), 0)
                } else {
                    List::Page(page)
                }
            };
            let business = destination("Business", 4);
            let entertainment = destination("Entertainment", 5);
            let targets = BTreeMap::from([
                (named(&draft, "Files"), business),
                (named(&draft, "Messages"), business),
                (named(&draft, "Focus"), business),
                (named(&draft, "Photos"), entertainment),
                (named(&draft, "Podcasts"), entertainment),
                (named(&draft, "Books"), entertainment),
            ]);
            let order = Order::Category(&targets);
            let next = propose(&draft, Scope::All, order).unwrap();
            let changes = draft.preview_layout(&next).unwrap();
            assert_eq!(changes.len(), targets.len());
            for change in changes {
                assert_eq!(change.to.list, targets[&change.id]);
            }
            assert_eq!(draft.layout(), &original);
            draft.replace_layout(next).unwrap();
            let repeated = propose(&draft, Scope::All, order).unwrap();
            assert_eq!(packed(&repeated), packed(draft.layout()));
            draft.replace_layout(repeated).unwrap();
            assert!(draft.undo());
            assert_eq!(draft.layout(), &original);
            assert!(!draft.undo());
        }
    }

    #[test]
    fn grouping_rejects_overflow_and_displacement_but_allows_a_full_page_swap() {
        let draft = sample::load();
        let full = List::Page(3);
        let last = List::Page(7);
        let lantern = named(&draft, "Lantern");
        let group = |targets| propose(&draft, Scope::All, Order::Category(&targets));
        assert_eq!(
            group(BTreeMap::from([(lantern, full)])),
            Err(Error::Overflow(full))
        );
        let first = draft.layout()[&full][0];
        let next = group(BTreeMap::from([(lantern, full), (first, last)])).unwrap();
        assert_eq!(next[&full][0], lantern);
        assert_eq!(packed(&next)[&last].last(), Some(&first));
        assert_eq!(draft.preview_layout(&next).unwrap().len(), 2);

        let orbit = named(&draft, "Orbit");
        assert_eq!(
            group(BTreeMap::from([(orbit, List::Page(0))])),
            Err(Error::Fixed(named(&draft, "Stars")))
        );
        for invalid in [List::Dock, List::Page(99)] {
            assert_eq!(
                group(BTreeMap::from([(lantern, invalid)])),
                Err(Error::InvalidList(invalid))
            );
        }
        assert!(draft.preview().is_empty());
    }

    #[test]
    fn selection_includes_explicit_dock_and_folder_apps_and_keeps_equal_names_stable() {
        let draft = sample::load();
        let dock_maps = draft.layout()[&List::Dock][1];
        let page = List::Page(0);
        let travel = draft.layout()[&page][0];
        let widget = draft.layout()[&page][1];
        let tickets = &draft.layout()[&List::Folder(travel, 0)];
        let camera = named(&draft, "Camera");
        let weather = named(&draft, "Weather");
        let ids = [
            tickets[1], tickets[0], weather, camera, dock_maps, travel, widget,
        ];
        let next = propose(&draft, Scope::Selection(&ids), Order::Name).unwrap();
        assert_eq!(next[&List::Dock][1], camera);
        assert_eq!(next[&page][3], dock_maps);
        assert_eq!(next[&page][6], tickets[0]);
        assert_eq!(next[&List::Folder(travel, 0)], [tickets[1], weather]);
        assert_eq!(&next[&page][..3], &draft.layout()[&page][..3]);
    }

    #[test]
    fn all_pages_name_sort_leaves_dock_folders_and_fixed_slots_alone() {
        let mut draft = sample::load();
        let next = propose(&draft, Scope::All, Order::Name).unwrap();
        for (&list, items) in draft.layout() {
            if !matches!(list, List::Page(_)) {
                assert_eq!(&next[&list], items);
            }
            for (index, &id) in items.iter().enumerate() {
                if !id.is_gap() && !draft.snapshot().movable(id)
                    || draft.layout().contains_key(&List::Folder(id, 0))
                {
                    assert_eq!(next[&list][index], id);
                }
            }
        }
        draft.replace_layout(next).unwrap();
        assert!(
            candidates(&draft, Scope::All)
                .iter()
                .map(|&id| name(&draft, id).to_lowercase())
                .is_sorted()
        );
        assert_eq!(
            packed(&propose(&draft, Scope::All, Order::Name).unwrap()),
            packed(draft.layout())
        );
    }

    #[test]
    fn sorting_a_page_closes_its_gaps_and_leaves_other_pages_alone() {
        let mut draft = sample::load();
        let page = List::Page(7);
        let late = draft.layout()[&page].len() - 2;
        let orbit = named(&draft, "Orbit");
        draft
            .move_item(
                orbit,
                homefolio::Position {
                    list: page,
                    index: late,
                },
            )
            .unwrap();
        assert!(draft.layout()[&page][0].is_gap());
        let next = propose(&draft, Scope::Page(page), Order::Name).unwrap();
        let sorted = &next[&page];
        let last = sorted.iter().rposition(|id| !id.is_gap()).unwrap();
        assert!(sorted[..last].iter().all(|id| !id.is_gap()));
        assert_eq!(sorted[0], named(&draft, "Constellations"));
        for (list, ids) in draft.layout() {
            if *list != page {
                assert_eq!(&next[list], ids);
            }
        }
    }

    #[test]
    fn organizing_the_page_with_protected_records_keeps_their_cells_and_order() {
        let draft = sample::load();
        let page = List::Page(1);
        let fixed: Vec<_> = draft.layout()[&page]
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, id)| !id.is_gap() && !draft.snapshot().movable(*id))
            .collect();
        assert_eq!(fixed.len(), 2);
        let lantern = named(&draft, "Lantern");
        let targets = BTreeMap::from([(lantern, page)]);
        for next in [
            propose(&draft, Scope::Page(page), Order::Name).unwrap(),
            propose(&draft, Scope::All, Order::Category(&targets)).unwrap(),
        ] {
            for &(index, id) in &fixed {
                assert_eq!(next[&page][index], id);
            }
            assert!(!draft.preview_layout(&next).unwrap().is_empty());
        }
    }

    // The saved names of the six demo apps, under these two categories.
    fn six<'a>(draft: &Draft, first: &'a str, second: &'a str) -> BTreeMap<PlacementId, &'a str> {
        [
            ("Files", first),
            ("Messages", first),
            ("Focus", first),
            ("Photos", second),
            ("Podcasts", second),
            ("Books", second),
            ("Camera", "Photo"),
        ]
        .map(|(app, category)| (named(draft, app), category))
        .into()
    }

    // Commit a plan the way the sheet does: the copy becomes the draft, as one edit.
    fn commit(draft: &mut Draft, plan: &FolderPlan) {
        let folders = plan.draft.folders();
        draft
            .restore_folders(plan.draft.layout().clone(), &folders)
            .unwrap();
        assert_eq!(draft.materialize(), plan.draft.materialize());
    }

    #[test]
    fn categories_become_new_folders_at_their_first_app_and_undo_together() {
        let mut draft = sample::load();
        let original = draft.layout().clone();
        let fixed: Vec<_> = original
            .iter()
            .flat_map(|(&list, ids)| ids.iter().enumerate().map(move |(i, &id)| (list, i, id)))
            .filter(|&(list, _, id)| {
                !id.is_gap() && !draft.snapshot().movable(id)
                    || !matches!(list, List::Page(_))
                    || draft.layout().contains_key(&List::Folder(id, 0))
            })
            .collect();
        let plan = into_folders(&draft, Scope::All, &six(&draft, "Work", "Fun"));
        let ids = |names: &[&str]| names.iter().map(|n| named(&draft, n)).collect::<Vec<_>>();
        let step = |name: &str, apps: &[&str]| Step {
            name: name.to_owned(),
            apps: ids(apps),
            new: true,
        };
        // In name order. Photo has one app, so it stays.
        assert_eq!(
            plan.steps,
            [
                step("Fun", &["Photos", "Podcasts", "Books"]),
                step("Work", &["Files", "Messages", "Focus"]),
            ]
        );
        assert_eq!(plan.refused, None);
        assert_eq!(draft.layout(), &original);
        let photos = locate(&draft, named(&draft, "Photos"));
        let camera = locate(&draft, named(&draft, "Camera"));
        commit(&mut draft, &plan);
        assert_eq!(draft.folder_edits().len(), 2);
        let fun = draft.layout()[&photos.list][photos.index];
        assert_eq!(name(&draft, fun), "Fun");
        assert_eq!(draft.layout()[&List::Folder(fun, 0)], plan.steps[0].apps);
        let work = locate(&draft, named(&draft, "Files")).list;
        assert_eq!(draft.layout()[&work], plan.steps[1].apps);
        assert_eq!(locate(&draft, named(&draft, "Camera")), camera);
        for (list, index, id) in fixed {
            assert_eq!(draft.layout()[&list][index], id, "{}", name(&draft, id));
        }
        assert!(draft.undo());
        assert_eq!(draft.layout(), &original);
        assert!(draft.folder_edits().is_empty());
        assert!(!draft.undo());
    }

    #[test]
    fn a_category_named_like_one_folder_joins_it_and_like_two_makes_a_new_one() {
        let mut draft = sample::load();
        let original = draft.layout().clone();
        let business = named(&draft, "Business");
        let entertainment = named(&draft, "Entertainment");
        let inside = original[&List::Folder(business, 0)].clone();
        let categories = six(&draft, "Business", "Entertainment");
        let plan = into_folders(&draft, Scope::All, &categories);
        let work = ["Files", "Messages", "Focus"].map(|app| named(&draft, app));
        let play = ["Photos", "Podcasts", "Books"].map(|app| named(&draft, app));
        let step = |name: &str, apps: &[PlacementId], new| Step {
            name: name.to_owned(),
            apps: apps.to_vec(),
            new,
        };
        let joined = [
            step("Business", &work, false),
            step("Entertainment", &play, false),
        ];
        assert_eq!(plan.steps, joined);
        commit(&mut draft, &plan);
        // The apps follow the folder's own, and no second folder appears.
        let all = [inside, joined[0].apps.clone()].concat();
        assert_eq!(draft.layout()[&List::Folder(business, 0)], all);
        assert_eq!(draft.layout()[&List::Folder(entertainment, 0)].len(), 5);
        assert!(draft.folder_edits().is_empty());
        assert_eq!(draft.folder_pages(business), 1);
        // Asked again, the apps are in their folders and nothing is left to do.
        let again = into_folders(&draft, Scope::All, &categories);
        assert!(again.steps.is_empty() && again.refused.is_none());
        // One app is enough to join a folder. The selection reaches into another folder.
        let tickets = original[&List::Folder(named(&draft, "Travel"), 0)][0];
        let one = BTreeMap::from([(tickets, "Design")]);
        let plan = into_folders(&draft, Scope::Selection(&[tickets]), &one);
        let design = List::Folder(named(&draft, "Design"), 0);
        assert_eq!(plan.draft.layout()[&design].last(), Some(&tickets));
        assert!(draft.undo());
        assert_eq!(draft.layout(), &original);
        assert!(!draft.undo());

        // Two folders with the name: neither is chosen, so the category makes a new one.
        draft
            .rename_folder(named(&draft, "Design"), "Business")
            .unwrap();
        let plan = into_folders(&draft, Scope::All, &categories);
        let mixed = [
            step("Business", &work, true),
            step("Entertainment", &play, false),
        ];
        assert_eq!(plan.steps, mixed);
        let renamed = draft.layout().clone();
        commit(&mut draft, &plan);
        assert_eq!(draft.folder_edits().len(), 2);
        assert_eq!(draft.layout()[&List::Folder(business, 0)].len(), 2);
        assert!(draft.undo());
        assert_eq!(draft.layout(), &renamed);
    }

    #[test]
    fn a_category_that_would_shift_a_protected_record_stays_and_the_others_go_ahead() {
        let mut draft = sample::protected_page();
        let original = draft.layout().clone();
        let page = List::Page(0);
        let [alpha, bravo, fixed, charlie, delta] = original[&page][..5] else {
            panic!("five items");
        };
        assert!(!draft.snapshot().movable(fixed));
        let categories = BTreeMap::from([
            (alpha, "Games"),
            (bravo, "Games"),
            (charlie, "Tools"),
            (delta, "Tools"),
        ]);
        // All at once the model refuses both, as it refuses the first alone.
        let groups = [
            (vec![alpha, bravo], "Games".to_owned()),
            (vec![charlie, delta], "Tools".to_owned()),
        ];
        assert_eq!(
            draft.clone().create_folders(&groups),
            Err(Error::Fixed(fixed))
        );
        let plan = into_folders(&draft, Scope::All, &categories);
        let tools = Step {
            name: "Tools".to_owned(),
            apps: vec![charlie, delta],
            new: true,
        };
        assert_eq!(plan.steps, [tools]);
        assert_eq!(plan.refused, Some(Error::Fixed(fixed)));
        commit(&mut draft, &plan);
        let after = &draft.layout()[&page];
        assert_eq!(after[..3], [alpha, bravo, fixed]);
        assert_eq!(draft.layout()[&List::Folder(after[3], 0)], [charlie, delta]);
        assert!(after[4].is_gap());
        assert!(draft.undo());
        assert_eq!(draft.layout(), &original);
        assert!(!draft.undo());

        // Refused everywhere: nothing to commit, and the refusal is kept.
        let games: BTreeMap<_, _> = categories.into_iter().take(2).collect();
        let plan = into_folders(&draft, Scope::All, &games);
        assert!(plan.steps.is_empty());
        assert_eq!(plan.refused, Some(Error::Fixed(fixed)));
        assert_eq!(plan.draft.layout(), &original);
    }

    fn folder_lists(draft: &Draft) -> Vec<PlacementId> {
        let folder = |list: &List| match *list {
            List::Folder(id, _) => Some(id),
            _ => None,
        };
        draft.layout().keys().filter_map(folder).collect()
    }

    #[test]
    fn unpacking_then_sorting_all_pages_takes_apps_out_of_folders_as_one_undo() {
        let mut draft = sample::load();
        let original = draft.layout().clone();
        let travel = named(&draft, "Travel");
        let inside: Vec<_> = ["Design", "Business", "Entertainment"]
            .iter()
            .flat_map(|folder| original[&List::Folder(named(&draft, folder), 0)].clone())
            .collect();
        assert_eq!(inside.len(), 6);
        let copy = unpacked(&draft, Scope::All).unwrap();
        let next = propose(&copy, Scope::All, Order::Name).unwrap();
        assert_eq!(draft.layout(), &original);
        let changes = draft.preview_layout(&next).unwrap();
        let moved: BTreeSet<_> = changes.iter().map(|change| change.id).collect();
        assert!(inside.iter().all(|id| moved.contains(id)));
        draft.replace_layout(next).unwrap();
        // Travel holds a protected record, so it is the one folder that stays.
        assert_eq!(folder_lists(&draft), [travel, travel]);
        for id in inside {
            assert!(matches!(locate(&draft, id).list, List::Page(_)));
        }
        assert!(
            candidates(&draft, Scope::All)
                .iter()
                .map(|&id| name(&draft, id).to_lowercase())
                .is_sorted()
        );
        assert_eq!(draft.layout()[&List::Dock], original[&List::Dock]);
        assert!(draft.shelf().is_empty());
        assert!(draft.undo());
        assert_eq!(draft.layout(), &original);
        assert!(!draft.undo());
    }

    #[test]
    fn unpacking_a_full_page_refuses_that_page_and_all_pages_uses_a_free_cell_elsewhere() {
        let mut draft = sample::load();
        let full = List::Page(3);
        let apps = [draft.layout()[&full][0], draft.layout()[&full][1]];
        draft.create_folder(&apps, "Hikes").unwrap();
        let lantern = named(&draft, "Lantern");
        let second = homefolio::Position {
            list: full,
            index: 1,
        };
        draft.move_item(lantern, second).unwrap();
        let parked = named(&draft, "Orbit");
        let shelf = homefolio::Position {
            list: List::Shelf,
            index: 0,
        };
        draft.move_item(parked, shelf).unwrap();
        let before = draft.layout().clone();

        assert_eq!(
            unpacked(&draft, Scope::Page(full)).err(),
            Some(Error::Overflow(full))
        );
        // All pages: the app that finds no cell on its page takes the first free cell of the
        // other pages, and nothing else moves.
        let pages = draft.page_count();
        let copy = unpacked(&draft, Scope::All).unwrap();
        assert_eq!(draft.layout(), &before);
        assert_eq!(copy.page_count(), pages);
        assert_eq!(copy.layout()[&full][..2], [apps[0], lantern]);
        let free = before[&List::Page(0)]
            .iter()
            .position(|id| id.is_gap())
            .unwrap();
        let mut first = before[&List::Page(0)].clone();
        first[free] = apps[1];
        assert_eq!(copy.layout()[&List::Page(0)], first);
        // Pages without a folder keep their cells, free ones included.
        for page in [1, 6, 7].map(List::Page) {
            assert_eq!(copy.layout()[&page], before[&page]);
        }
        assert_eq!(copy.shelf(), [parked]);

        let next = propose(&copy, Scope::All, Order::Name).unwrap();
        draft.replace_layout(next).unwrap();
        assert_eq!(draft.page_count(), pages);
        assert_eq!(draft.shelf(), [parked]);
        assert!(draft.undo());
        assert_eq!(draft.layout(), &before);
    }

    #[test]
    fn unpacking_all_pages_adds_a_last_page_only_for_what_no_free_cell_takes() {
        use sample::{folder, phone, record};
        let app = |name| record("bundleIdentifier", name);
        // Two cells a page. The second page has one free cell.
        let inside = vec![app("Alpha"), app("Bravo"), app("Charlie"), app("Delta")];
        let draft = phone(
            2,
            1,
            vec![vec![folder("Box", inside), app("Echo")], vec![app("Fig")]],
        );
        let ids = |names: &[&str]| names.iter().map(|n| named(&draft, n)).collect::<Vec<_>>();
        let copy = unpacked(&draft, Scope::All).unwrap();
        assert_eq!(copy.layout()[&List::Page(0)], ids(&["Alpha", "Echo"]));
        assert_eq!(copy.layout()[&List::Page(1)], ids(&["Fig", "Bravo"]));
        assert_eq!(copy.layout()[&List::Page(2)], ids(&["Charlie", "Delta"]));
        assert_eq!(copy.page_count(), 3);
        assert!(copy.shelf().is_empty());

        // A free cell before a protected record stays free: filling it would change the
        // record's place among the page's items. Here a widget left the first page and Bravo
        // took one of its cells, so the record still has two items before it.
        let widget = plist::Dictionary::from_iter([
            ("gridSize", "small"),
            ("containerBundleIdentifier", "example.widget"),
        ]);
        let first = vec![
            widget.into(),
            app("Alpha"),
            record("displayIdentifier", "Fixed"),
        ];
        let inside = vec![app("Xray"), app("Yankee"), app("Zulu")];
        let mut second = vec![folder("Box", inside)];
        second.extend(["Bravo", "Charlie", "Delta", "Echo", "Fig", "Golf", "Hotel"].map(app));
        let mut draft = phone(4, 2, vec![first, second]);
        let ids = |draft: &Draft, names: &[&str]| -> Vec<_> {
            let id = |n: &&str| match *n {
                "" => PlacementId::GAP,
                n => named(draft, n),
            };
            names.iter().map(id).collect()
        };
        let widget = draft.layout()[&List::Page(0)][0];
        let mut next = draft.layout().clone();
        next.insert(List::Page(0), ids(&draft, &["Bravo", "", "Alpha", "Fixed"]));
        next.get_mut(&List::Page(1)).unwrap()[1] = PlacementId::GAP;
        next.get_mut(&List::Shelf).unwrap().push(widget);
        draft.replace_layout(next).unwrap();
        let copy = unpacked(&draft, Scope::All).unwrap();
        assert_eq!(
            copy.layout()[&List::Page(0)],
            ids(&draft, &["Bravo", "", "Alpha", "Fixed", "Zulu", "", "", ""])
        );
        let second = [
            "Xray", "Yankee", "Charlie", "Delta", "Echo", "Fig", "Golf", "Hotel",
        ];
        assert_eq!(copy.layout()[&List::Page(1)], ids(&draft, &second));
        assert_eq!(copy.page_count(), 2);
        assert_eq!(copy.shelf(), [widget]);
    }

    #[test]
    fn unpacking_keeps_to_its_page_and_leaves_the_dock_and_other_scopes_alone() {
        let mut draft = sample::load();
        let design = named(&draft, "Design");
        let business = named(&draft, "Business");
        let dock = homefolio::Position {
            list: List::Dock,
            index: 0,
        };
        draft.move_item(business, dock).unwrap();
        let travel = named(&draft, "Travel");
        let selection = [draft.layout()[&List::Folder(design, 0)][0]];
        for scope in [
            Scope::Selection(&selection),
            Scope::Page(List::Folder(design, 0)),
            Scope::Page(List::Dock),
            Scope::Page(List::Page(0)),
        ] {
            let copy = unpacked(&draft, scope).unwrap();
            assert_eq!(copy.layout(), draft.layout());
        }
        let page = List::Page(2);
        let copy = unpacked(&draft, Scope::Page(page)).unwrap();
        let entertainment = named(&draft, "Entertainment");
        assert_eq!(
            folder_lists(&copy),
            [travel, travel, business, entertainment]
        );
        let next = propose(&copy, Scope::Page(page), Order::Name).unwrap();
        let sorted: Vec<_> = next[&page]
            .iter()
            .filter(|id| !id.is_gap())
            .map(|&id| name(&draft, id))
            .collect();
        assert_eq!(sorted.len(), 12);
        assert!(sorted.is_sorted());
        for (list, ids) in draft.layout() {
            if *list != page && !matches!(list, List::Folder(id, _) if *id == design) {
                assert_eq!(&next[list], ids);
            }
        }
        let all = unpacked(&draft, Scope::All).unwrap();
        assert_eq!(folder_lists(&all), [travel, travel, business]);
    }

    #[test]
    fn color_sort_stays_on_page_and_skips_missing_art() {
        let mut draft = sample::load();
        let page = List::Page(7);
        let items = &draft.layout()[&page];
        let colors = BTreeMap::from([
            (items[0], 3),
            (items[1], 2),
            (items[2], 2),
            (named(&draft, "Camera"), 5),
        ]);
        let mut expected = draft.layout().clone();
        expected.get_mut(&page).unwrap()[..3].rotate_left(1);
        let sort =
            |draft: &Draft| propose(draft, Scope::Page(page), Order::Color(&colors)).unwrap();
        assert_eq!(packed(&sort(&draft)), packed(&expected));
        draft.replace_layout(expected.clone()).unwrap();
        assert_eq!(draft.layout(), &expected);
        assert_eq!(packed(&sort(&draft)), packed(draft.layout()));
    }
}
