mod art;
mod board;
mod bridge;
mod connection;
mod device;
mod folder;
mod gaps;
mod genres;
mod kept;
mod layout;
mod mcp;
mod organize;
mod organizer_panel;
mod profiles;
#[cfg(any(debug_assertions, test))]
mod recovery;
#[cfg(any(debug_assertions, test))]
mod sample;
#[cfg(any(debug_assertions, test))]
mod sharing;
mod storage;
#[cfg(test)]
mod tests;
#[cfg(any(feature = "updates", test))]
mod updates;

use gpui::{
    App, Bounds, Context, FocusHandle, Image, KeyDownEvent, TitlebarOptions, Window, WindowBounds,
    WindowOptions, prelude::*, px, size,
};
use homefolio::{Draft, Error, Layout, List, PlacementId, Position};
use layout::{destination, locate, matches, page_number, pages};
use std::{collections::BTreeMap, sync::Arc};

// A test sets this to see what a release build does: the ordinary test run is a development
// build.
#[cfg(test)]
thread_local! {
    pub(crate) static RELEASE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// A development build opens on an invented phone, which it can rehearse on and share over MCP.
// A release build opens with no layout. What must not be in its binary is behind `cfg` too.
fn development() -> bool {
    #[cfg(test)]
    return !RELEASE.get();
    #[cfg(not(test))]
    cfg!(debug_assertions)
}

// What only a development build can hold: a rehearsal on the sample and a share of it over
// MCP. A release build has neither, so nothing can make one and these fields stay empty.
#[cfg(not(any(debug_assertions, test)))]
enum Rehearsal {}
#[cfg(not(any(debug_assertions, test)))]
enum Share {}
#[cfg(any(debug_assertions, test))]
use {bridge::Share, recovery::Rehearsal};
#[cfg(any(debug_assertions, test))]
gpui::actions!(homefolio, [Simulate, Sharing]);

// Menu commands. Each one replays the keystroke the editor already handles, so the menu bar,
// the key bindings and the key handler share one set of rules.
macro_rules! commands {
    ($($menu:literal $label:literal $keys:literal $action:ident),* $(,)?) => {
        gpui::actions!(
            homefolio,
            [Quit, Backups, CompareIphone, $($action),*]
        );

        fn bindings() -> Vec<gpui::KeyBinding> {
            let mut all = vec![gpui::KeyBinding::new("cmd-q", Quit, None)];
            $(all.push(gpui::KeyBinding::new($keys, $action, None));)*
            all
        }

        fn menu(name: &'static str) -> Vec<gpui::MenuItem> {
            let mut items = Vec::new();
            $(if $menu == name {
                items.push(gpui::MenuItem::action($label, $action));
            })*
            items
        }

        impl Editor {
            fn commands(el: gpui::Stateful<gpui::Div>, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
                el$(.on_action(cx.listener(|this, _: &$action, window, cx| {
                    this.replay($keys, window, cx);
                })))*
                .on_action(cx.listener(|this, _: &Backups, window, cx| {
                    this.open_backups(window, cx);
                }))
                .on_action(cx.listener(|this, _: &CompareIphone, window, cx| {
                    this.compare_iphone(window, cx);
                }))
            }
        }
    };
}

commands! {
    "File" "Read iPhone" "cmd-r" ReadPhone,
    "File" "Profiles…" "cmd-p" Profiles,
    "File" "Close Window" "cmd-w" CloseWindow,
    "Edit" "Undo" "cmd-z" Undo,
    "Edit" "Redo" "cmd-shift-z" Redo,
    "Edit" "Find…" "cmd-f" Find,
    "Edit" "Organize…" "cmd-o" Organize,
    "Edit" "New Folder" "alt-cmd-n" NewFolder,
    "Edit" "Nudge Left" "cmd-left" NudgeLeft,
    "Edit" "Nudge Right" "cmd-right" NudgeRight,
    "Edit" "Nudge Up" "cmd-up" NudgeUp,
    "Edit" "Nudge Down" "cmd-down" NudgeDown,
    "View" "App Library" "cmd-l" ToggleLibrary,
    "View" "Shelf" "cmd-shift-l" ToggleShelf,
    "View" "Review Changes" "cmd-i" Review,
    "View" "Zoom In" "cmd-=" ZoomIn,
    "View" "Zoom Out" "cmd--" ZoomOut,
    "View" "Actual Size" "cmd-0" ActualSize,
    "Page" "Move Page Left" "alt-cmd-left" PageLeft,
    "Page" "Move Page Right" "alt-cmd-right" PageRight,
    "Page" "Delete Page" "cmd-backspace" DeletePage,
}

struct Installed;
impl gpui::Global for Installed {}

// Key bindings and the menu bar, once per app.
fn install_commands(cx: &mut App) {
    if cx.has_global::<Installed>() {
        return;
    }
    cx.set_global(Installed);
    cx.bind_keys(bindings());
    cx.on_action(|_: &Quit, cx| cx.quit());
    let mut file = menu("File");
    // These have no shortcut and run directly.
    let mut direct = vec![
        gpui::MenuItem::action("Backups…", Backups),
        gpui::MenuItem::action("Compare with iPhone", CompareIphone),
    ];
    let view = menu("View");
    #[cfg(any(debug_assertions, test))]
    let view = install_development(&mut direct, view, cx);
    direct.push(gpui::MenuItem::separator());
    file.splice(2..2, direct);
    cx.set_menus([
        gpui::Menu::new("Homefolio").items([gpui::MenuItem::action("Quit Homefolio", Quit)]),
        gpui::Menu::new("File").items(file),
        gpui::Menu::new("Edit").items(menu("Edit")),
        gpui::Menu::new("View").items(view),
        gpui::Menu::new("Page").items(menu("Page")),
    ]);
    #[cfg(all(feature = "updates", not(test)))]
    updates::start(cx);
}

// A development build's own commands: File ▸ Simulate Apply and Restore… and, after Review
// Changes, View ▸ MCP Server… with ⌘K.
#[cfg(any(debug_assertions, test))]
fn install_development(
    file: &mut Vec<gpui::MenuItem>,
    mut view: Vec<gpui::MenuItem>,
    cx: &mut App,
) -> Vec<gpui::MenuItem> {
    if development() {
        cx.bind_keys([gpui::KeyBinding::new("cmd-k", Sharing, None)]);
        file.push(gpui::MenuItem::action(
            "Simulate Apply and Restore…",
            Simulate,
        ));
        view.insert(3, gpui::MenuItem::action("MCP Server…", Sharing));
    }
    view
}

// What a window opens on: the invented phone in a development build. A release build has no
// layout before its first read, so an empty phone stands in.
fn opening_draft() -> Draft {
    #[cfg(any(debug_assertions, test))]
    {
        if development() {
            return sample::load();
        }
    }
    layout::phone(4, 6, vec![Vec::new()])
}

struct Editor {
    draft: Draft,
    // No layout yet: a release build before its first read. `draft` is then an empty stand-in
    // that is never drawn or edited.
    blank: bool,
    connection: connection::Connection,
    icons: BTreeMap<PlacementId, Arc<Image>>,
    // Average icon colour of apps that own a widget, for the widget's card.
    tints: BTreeMap<PlacementId, Option<gpui::Hsla>>,
    status: String,
    wallpaper: Arc<Image>,
    glyphs: BTreeMap<(&'static str, u32), Arc<Image>>,
    scroll: gpui::ScrollHandle,
    zoom: f32,
    zooming: bool,
    show_library: bool,
    show_shelf: bool,
    library_scroll: gpui::ScrollHandle,
    shelf_scroll: gpui::ScrollHandle,
    // Left edge of the zoom track and the distance between pages, from the last render.
    slider: f32,
    span: f32,
    // Where each icon sat after the last edit, and how far it then moved within its list.
    cells: BTreeMap<PlacementId, (List, isize, isize)>,
    slides: BTreeMap<PlacementId, (isize, isize)>,
    slide: (std::time::Instant, usize),
    focus: BTreeMap<List, Vec<FocusHandle>>,
    // The Home Screen page in view. Folders open in a drawer beside it and never become active.
    active: List,
    // The folder whose drawer is open, and its page.
    open: Option<(PlacementId, usize)>,
    // The drawer last drawn, the page it follows and its width with the gap, a closing one,
    // and when one last opened or closed, until the slide ends.
    drawn: Option<(PlacementId, usize, f32)>,
    closing: Option<(usize, f32)>,
    moved: Option<std::time::Instant>,
    // The open folder's name while it is edited, and whether all of it is selected.
    naming: Option<(String, bool)>,
    // A folder tile the pointer rests on, by dock copy, and the ticket of the timer that will
    // preview it.
    held: Option<(PlacementId, Option<List>, usize)>,
    ticket: usize,
    peek: Option<(PlacementId, Option<List>)>,
    columns: usize,
    selected: Vec<PlacementId>,
    hover: Option<Position>,
    // The page cell under the pointer while a dragged item is over its own tile. The entry
    // there is the item itself, so the cell is the target.
    anchor: Option<(List, usize, usize)>,
    // The part of an occupied tile under the pointer during a drag.
    zone: Option<(Position, board::DropZone)>,
    // The pointer's offset from the dragged tile's top-left when the drag started.
    grab: gpui::Point<gpui::Pixels>,
    popup: Option<(gpui::Point<gpui::Pixels>, board::Popup)>,
    // Where a dragged page caption would land, as an insertion index between pages.
    page_drop: Option<usize>,
    query: Option<String>,
    result: usize,
    review: bool,
    // Show full layout is open. It closes again whenever a sheet opens.
    full_layout: bool,
    rehearsal: Option<Rehearsal>,
    device_panel: Option<device::Panel>,
    review_scroll: gpui::ScrollHandle,
    review_focus: FocusHandle,
    // The dialog is open: a read found another layout, and loading it would lose changes or
    // undo history.
    confirm_read: bool,
    profiles: Option<profiles::Profiles>,
    kept: kept::Kept,
    organizer: Option<organizer_panel::Organizer>,
    // An App Store lookup under way. It outlives the Organize sheet that started it.
    lookup: Option<gpui::Task<()>>,
    // The MCP sheet is open, and the share it started.
    sharing: bool,
    share: Option<Share>,
    pending: Option<homefolio::proposals::Pending>,
    #[cfg(test)]
    data_root: tempfile::TempDir,
}

impl Editor {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        install_commands(cx);
        let mut editor = Self {
            draft: opening_draft(),
            blank: !development(),
            connection: connection::Connection::default(),
            icons: BTreeMap::new(),
            tints: BTreeMap::new(),
            status: String::new(),
            wallpaper: art::svg(include_str!("coast.svg")),
            glyphs: board::glyphs(),
            scroll: gpui::ScrollHandle::new(),
            zoom: 1.,
            zooming: false,
            show_library: false,
            show_shelf: false,
            library_scroll: gpui::ScrollHandle::new(),
            shelf_scroll: gpui::ScrollHandle::new(),
            slider: 0.,
            span: 0.,
            cells: BTreeMap::new(),
            slides: BTreeMap::new(),
            slide: (std::time::Instant::now(), 0),
            focus: BTreeMap::new(),
            active: List::Page(0),
            open: None,
            drawn: None,
            closing: None,
            moved: None,
            naming: None,
            held: None,
            ticket: 0,
            peek: None,
            columns: 1,
            selected: Vec::new(),
            hover: None,
            anchor: None,
            zone: None,
            grab: gpui::Point::default(),
            popup: None,
            page_drop: None,
            query: None,
            result: 0,
            review: false,
            full_layout: false,
            rehearsal: None,
            device_panel: None,
            review_scroll: gpui::ScrollHandle::new(),
            review_focus: cx.focus_handle().tab_stop(true),
            confirm_read: false,
            profiles: None,
            kept: kept::Kept::default(),
            organizer: None,
            lookup: None,
            sharing: false,
            share: None,
            pending: None,
            #[cfg(test)]
            data_root: tempfile::tempdir().unwrap(),
        };
        if editor.blank {
            // Nothing to lay out or load. The start screen's button holds the focus.
            editor.sync_slots(cx);
            window.focus(&editor.review_focus, cx);
        } else {
            editor.start(window, cx);
            #[cfg(any(debug_assertions, test))]
            sample::load_icons(cx);
        }
        editor
    }

    // A development build's own menu commands.
    #[cfg(any(debug_assertions, test))]
    fn development_commands(
        el: gpui::Stateful<gpui::Div>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        if !development() {
            return el;
        }
        el.on_action(cx.listener(|this, _: &Simulate, window, cx| {
            this.open_simulation(window, cx);
        }))
        .on_action(cx.listener(|this, _: &Sharing, window, cx| {
            this.replay("cmd-k", window, cx);
        }))
    }

    // A menu command runs as the keystroke the editor already handles.
    fn replay(&mut self, keys: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let event = KeyDownEvent {
            keystroke: gpui::Keystroke::parse(keys).unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        self.key(&event, window, cx);
    }

    fn install(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.draft = draft;
        self.blank = false;
        self.bring_back(cx);
        self.icons.clear();
        self.tints.clear();
        self.start(window, cx);
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.revoke();
        self.clear(window, cx);
        self.open = None;
        self.naming = None;
        self.focus.clear();
        self.load_wallpaper(cx);
        self.sync_slots(cx);
        // A new layout appears in place.
        self.slides.clear();
        let list = List::Page(0);
        let index = self.draft.layout()[&list]
            .iter()
            .position(|&id| {
                let snapshot = self.draft.snapshot();
                snapshot.movable(id) && !snapshot.widget(id) && !self.is_folder(id)
            })
            .unwrap_or(0);
        self.go(Position { list, index }, window, cx);
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_active_drag(window);
        self.selected.clear();
        self.hover = None;
        self.anchor = None;
        self.zone = None;
        self.popup = None;
        self.page_drop = None;
        self.held = None;
        self.peek = None;
        self.query = None;
        self.review = false;
        self.rehearsal = None;
        self.device_panel = None;
        self.profiles = None;
        self.organizer = None;
        self.sharing = false;
        self.confirm_read = false;
        self.status.clear();
        cx.notify();
    }

    fn open_panel(&mut self, profiles: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.blank || self.connection.busy() || cx.has_active_drag() {
            return;
        }
        if !self.data_dir().is_absolute() {
            self.status = "Cannot find your home directory".into();
            cx.notify();
            return;
        }
        self.query = None;
        self.hover = None;
        self.review = false;
        self.status.clear();
        window.focus(&self.review_focus, cx);
        if profiles {
            self.open_profiles(window, cx);
        } else {
            self.open_organizer(cx);
        }
        cx.notify();
    }

    fn close_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.device_panel, Some(device::Panel::Working(_))) {
            return;
        }
        let restore = matches!(self.device_panel, Some(device::Panel::Pending(..)));
        if self.rehearsal.take().is_some() || self.device_panel.take().is_some() {
            window.focus(&self.review_focus, cx);
            cx.notify();
            // Cancel and Esc on the restore confirmation go back to the list it came from.
            if restore {
                self.open_device(window, cx);
            }
            return;
        }
        if self.sharing {
            self.status.clear();
        }
        self.profiles = None;
        self.organizer = None;
        self.sharing = false;
        self.jump(self.active, window, cx);
    }

    // A sheet that covers the toolbar and takes the keys.
    fn modal(&self) -> bool {
        self.confirm_read
            || self.sharing
            || self.profiles.is_some()
            || self.organizer.is_some()
            || self.rehearsal.is_some()
            || self.device_panel.is_some()
    }

    // Work in this window that a restart would lose or cut short. Undo history alone is not.
    // Only the updater asks so far, before it relaunches.
    #[cfg(any(feature = "updates", test))]
    fn holds_work(&self, cx: &App) -> bool {
        // A move under way: a drag, or items picked up to place.
        cx.has_active_drag()
            || !self.selected.is_empty()
            // A folder name being typed.
            || self.naming.is_some()
            // Edits since the draft was loaded. A rename leaves the layout as it was.
            || self.draft.layout() != self.draft.snapshot().original()
            || !self.draft.folder_edits().is_empty()
            // A draft shared over MCP, with or without a proposal to review.
            || self.share.is_some()
            // A read or a comparison, an App Store lookup, and any sheet: a job on the phone
            // and its result are sheets.
            || self.connection.busy()
            || self.lookup.is_some()
            || self.modal()
    }

    // Only a live session can change the phone.
    fn can_apply(&self) -> bool {
        self.connection.ready() && !self.connection.busy()
    }

    // Backups are stored per phone. Listing them needs no connection.
    fn open_backups(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal() {
            return;
        }
        if self.connection.live() {
            self.open_device(window, cx);
        } else {
            self.status = "Read an iPhone to see its backups".into();
            cx.notify();
        }
    }

    // Discard Changes: back to the layout the draft started from, with no folder edits, as
    // one edit that ⌘Z brings back.
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let original = self.draft.snapshot().original().clone();
        match self
            .draft
            .restore_folders(original, &homefolio::Folders::default())
        {
            Ok(()) => {
                self.clear(window, cx);
                self.sync_slots(cx);
                self.jump(self.active, window, cx);
                self.status = "Changes discarded · ⌘Z brings them back".into();
            }
            Err(error) => {
                self.status = self.explain(error);
                cx.notify();
            }
        }
    }

    fn name(&self, id: PlacementId) -> &str {
        layout::name(&self.draft, id)
    }

    fn is_folder(&self, id: PlacementId) -> bool {
        self.draft.folder_pages(id) > 0
    }

    // None for a gap or an append slot.
    fn item(&self, pos: Position) -> Option<PlacementId> {
        let id = self.draft.layout()[&pos.list].get(pos.index).copied();
        id.filter(|id| !id.is_gap())
    }

    fn title(&self, list: List) -> String {
        match list {
            List::Dock => "Dock".into(),
            List::Page(n) => format!("Page {}", n + 1),
            List::Folder(id, n) => format!("{} · page {}", self.name(id), n + 1),
            List::Library => "App Library".into(),
            List::Shelf => "Shelf".into(),
        }
    }

    fn location(&self, pos: Position) -> String {
        self.location_in(self.draft.layout(), pos)
    }

    // Pages by one-based cell, other lists by order. `layout` is the one `pos` indexes.
    fn location_in(&self, layout: &Layout, pos: Position) -> String {
        let cell = layout
            .get(&pos.list)
            .and_then(|ids| self.draft.cells(pos.list, ids).get(pos.index).copied());
        match (pos.list, cell) {
            (List::Page(n), Some(cell)) => format!(
                "Page {}, row {}, column {}",
                n + 1,
                cell.row + 1,
                cell.column + 1
            ),
            (List::Page(n), None) => format!("Page {}", n + 1),
            (list, _) => format!("{} · #{}", self.title(list), pos.index + 1),
        }
    }

    fn visible(&self) -> Vec<PlacementId> {
        let layout = self.draft.layout();
        // Pages in the scrolled viewport, plus one on each side.
        let first = if self.span > 0. {
            (f32::from(-self.scroll.offset().x) / self.span) as usize
        } else {
            0
        };
        let library = self.show_library.then_some(List::Library);
        let mut ids: Vec<_> = [List::Dock, List::Shelf]
            .into_iter()
            .chain(library)
            .chain(
                pages(&self.draft, self.active)
                    .into_iter()
                    .skip(first.saturating_sub(1))
                    // An open drawer can push one more page into view.
                    .take(self.columns + 2 + usize::from(self.open.is_some())),
            )
            .flat_map(|list| layout[&list].iter().copied())
            .filter(|id| !id.is_gap())
            .collect();
        let thumbnails: Vec<_> = ids
            .iter()
            .filter_map(|&id| layout.get(&List::Folder(id, 0)))
            .flat_map(|items| items.iter().take(9).copied())
            .collect();
        ids.extend(thumbnails);
        // The open folder's pages and a previewed folder's apps.
        for folder in [self.open.map(|o| o.0), self.peek.map(|p| p.0)]
            .into_iter()
            .flatten()
        {
            ids.extend(
                pages(&self.draft, List::Folder(folder, 0))
                    .iter()
                    .flat_map(|list| layout[list].iter().copied()),
            );
        }
        ids
    }

    fn sync_slots(&mut self, cx: &mut Context<Self>) {
        self.keep(cx);
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.revision() != self.draft.revision())
        {
            self.pending = None;
        }
        // Pages come and go. Forget handles of lists that no longer exist.
        let layout = self.draft.layout();
        self.focus.retain(|list, _| layout.contains_key(list));
        if !layout.contains_key(&self.active) {
            self.active = List::Page(self.draft.page_count() - 1);
        }
        // An edit or undo can remove the open folder or its last pages.
        self.open = self.open.and_then(|(id, page)| {
            let pages = self.draft.folder_pages(id);
            (pages > 0).then(|| (id, page.min(pages - 1)))
        });
        if self.open.is_none() {
            self.naming = None;
        }
        let mut cells = BTreeMap::new();
        for (&list, ids) in self.draft.layout() {
            let handles = self.focus.entry(list).or_default();
            handles.resize_with(ids.len() + 1, || cx.focus_handle().tab_stop(true));
            if !matches!(list, List::Library | List::Shelf) {
                for (&id, cell) in ids.iter().zip(self.draft.slots(list)) {
                    if !id.is_gap() {
                        cells.insert(id, (list, cell.column as isize, cell.row as isize));
                    }
                }
            }
        }
        // ponytail: a slide starts from the last resting cell, so an edit made mid-slide jumps. Track live offsets if that shows.
        self.slides = cells
            .iter()
            .filter_map(|(id, &(list, column, row))| {
                let &(from, c, r) = self.cells.get(id)?;
                (from == list && (c, r) != (column, row)).then_some((*id, (c - column, r - row)))
            })
            .collect();
        self.cells = cells;
        self.slide = (std::time::Instant::now(), self.slide.1 + 1);
    }

    fn focused(&self, window: &Window) -> Option<Position> {
        self.focus.iter().find_map(|(&list, handles)| {
            handles
                .iter()
                .position(|h| h.is_focused(window))
                .map(|index| Position { list, index })
        })
    }

    fn go(&mut self, pos: Position, window: &mut Window, cx: &mut Context<Self>) {
        match pos.list {
            List::Page(page) => {
                self.active = pos.list;
                self.scroll.scroll_to_item(page);
            }
            // Focus in a folder opens its drawer and keeps its page in view.
            List::Folder(id, page) => {
                if self.open.is_none_or(|o| o.0 != id) {
                    self.naming = None;
                }
                self.open = Some((id, page));
                if let List::Page(n) = locate(&self.draft, id).list {
                    self.active = List::Page(n);
                    self.scroll.scroll_to_item(n);
                }
            }
            List::Library => {
                self.show_library = true;
                self.library_scroll.scroll_to_item(pos.index);
            }
            List::Shelf => {
                self.show_shelf = true;
                self.shelf_scroll.scroll_to_item(pos.index);
            }
            List::Dock => {}
        }
        self.hover = None;
        self.review = false;
        window.focus(&self.focus[&pos.list][pos.index], cx);
        cx.notify();
    }

    fn jump(&mut self, list: List, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft.layout().contains_key(&list) {
            self.query = None;
            self.go(Position { list, index: 0 }, window, cx);
        }
    }

    fn step(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let lists = pages(&self.draft, self.active);
        let next = if forward {
            page_number(self.active) + 1
        } else {
            page_number(self.active) + lists.len() - 1
        };
        self.jump(lists[next % lists.len()], window, cx);
    }

    fn explain(&self, error: Error) -> String {
        self.explain_for(&self.selected, error)
    }

    // `movers` are the items being moved.
    fn explain_for(&self, movers: &[PlacementId], error: Error) -> String {
        let widget = movers.iter().any(|&id| self.draft.snapshot().widget(id));
        match error {
            Error::Overflow(list) => {
                format!("{} is full · Move something out first", self.title(list))
            }
            Error::Fixed(id) => format!(
                "{} must stay in place · Choose a different position",
                self.name(id)
            ),
            Error::EmptyFolder(id) => format!("Keep at least one item in {}", self.name(id)),
            Error::NestedFolder(_) => "Folders can only move to pages or the dock".into(),
            Error::UnsupportedWidget(pos) if matches!(pos.list, List::Page(_)) && widget => {
                "Widgets cannot overlap. Choose cells without a widget.".into()
            }
            Error::UnsupportedWidget(pos) if matches!(pos.list, List::Page(_)) => {
                "Widgets cannot be swapped under. Move the widget instead.".into()
            }
            Error::UnsupportedWidget(_) => "Widgets can only sit on a page or the shelf".into(),
            Error::InvalidPosition(pos) if pos.list == List::Library => {
                "Only apps can go back to the App Library".into()
            }
            Error::InvalidList(List::Page(_)) => "There is no page on that side".into(),
            other => other.to_string(),
        }
    }

    fn select(&mut self, id: PlacementId, cx: &mut Context<Self>) {
        self.status.clear();
        if !self.draft.snapshot().movable(id) {
            self.status = format!("{} has a fixed position", self.name(id));
        } else if self.selected.contains(&id) {
            self.selected.retain(|&item| item != id);
        } else {
            self.selected.push(id);
        }
        cx.notify();
    }

    fn activate(
        &mut self,
        pos: Position,
        add: bool,
        insert: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.query = None;
        self.go(pos, window, cx);
        if let Some(id) = self.item(pos) {
            if add {
                self.select(id, cx);
                return;
            }
            if self.is_folder(id) && !insert {
                self.toggle_folder(id, window, cx);
                return;
            }
            if self.selected.is_empty() || self.selected.contains(&id) {
                self.select(id, cx);
                return;
            }
        }
        self.place(pos, window, cx);
    }

    fn place(&mut self, pos: Position, window: &mut Window, cx: &mut Context<Self>) {
        let to = destination(&self.draft, &self.selected, pos);
        self.commit_move(|draft, ids| draft.move_items(ids, to), window, cx);
    }

    // Insert the selection before the item at `pos`, or after it.
    fn insert(&mut self, pos: Position, after: bool, window: &mut Window, cx: &mut Context<Self>) {
        let before = Position {
            index: pos.index + usize::from(after),
            ..pos
        };
        self.commit_move(|draft, ids| draft.insert_items(ids, before), window, cx);
    }

    // Place the selection with its top-left at a page cell.
    fn place_at_cell(
        &mut self,
        (list, row, column): (List, usize, usize),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_move(
            |draft, ids| draft.move_to_cell(ids, list, row, column),
            window,
            cx,
        );
    }

    // A move, an undo or a redo never opens a folder: for a place inside a closed one, focus
    // goes to the folder's tile.
    fn resting(&self, at: Position) -> Position {
        match at.list {
            List::Folder(id, _) if self.open.is_none_or(|open| open.0 != id) => {
                locate(&self.draft, id)
            }
            _ => at,
        }
    }

    fn commit_move(
        &mut self,
        edit: impl FnOnce(&mut Draft, &[PlacementId]) -> Result<(), Error>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected.is_empty() {
            return;
        }
        let label = self.selection_label();
        let first = self.selected[0];
        let selected = self.selected.clone();
        match edit(&mut self.draft, &selected) {
            Ok(()) => {
                // A swap or a displacing widget can leave the item at another index.
                let at = locate(&self.draft, first);
                let focus = self.resting(at);
                self.clear(window, cx);
                self.sync_slots(cx);
                self.go(focus, window, cx);
                self.status = format!("{label} moved to {}", self.location(at));
            }
            Err(error) => {
                self.status = self.explain(error);
                self.hover = None;
                cx.notify();
            }
        }
    }

    // Move one page item by a cell under the move rule. Focus and selection follow it.
    fn nudge(&mut self, rows: isize, columns: isize, window: &mut Window, cx: &mut Context<Self>) {
        let id = match self.selected.as_slice() {
            [id] => Some(*id),
            [] => self.focused(window).and_then(|pos| self.item(pos)),
            _ => None,
        };
        let Some(id) = id.filter(|&id| matches!(locate(&self.draft, id).list, List::Page(_)))
        else {
            self.status = "Select one item on a page to nudge it".into();
            cx.notify();
            return;
        };
        match self.draft.nudge(id, rows, columns) {
            Ok(()) => {
                self.sync_slots(cx);
                let at = locate(&self.draft, id);
                self.go(at, window, cx);
                self.status = format!("{} moved to {}", self.name(id), self.location(at));
            }
            Err(Error::InvalidPosition(_)) => {
                self.status = format!("{} is already at the edge", self.name(id));
                cx.notify();
            }
            Err(error) => {
                self.status = self.explain_for(&[id], error);
                cx.notify();
            }
        }
    }

    // Repack one page as a single undoable edit.
    fn close_gaps(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        let revision = self.draft.revision();
        match self.draft.close_gaps(page) {
            Ok(()) => {
                self.clear(window, cx);
                self.sync_slots(cx);
                self.jump(List::Page(page), window, cx);
                self.status = if self.draft.revision() == revision {
                    format!("Page {} has no gaps to close", page + 1)
                } else {
                    format!("Closed the gaps on page {}", page + 1)
                };
            }
            Err(error) => {
                self.status = self.explain(error);
                cx.notify();
            }
        }
    }

    // Move the whole page, keeping it in view. One undo puts it back.
    fn move_page(&mut self, from: usize, to: usize, window: &mut Window, cx: &mut Context<Self>) {
        if from == to {
            return;
        }
        match self.draft.move_page(from, to) {
            Ok(()) => {
                self.clear(window, cx);
                self.sync_slots(cx);
                self.jump(List::Page(to), window, cx);
                self.status = format!("Page {} is now page {}", from + 1, to + 1);
            }
            Err(error) => {
                self.status = self.explain(error);
                cx.notify();
            }
        }
    }

    // Insert an empty page at `at` and focus it.
    fn add_page(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        match self.draft.add_page(at) {
            Ok(()) => {
                self.clear(window, cx);
                self.sync_slots(cx);
                self.jump(List::Page(at), window, cx);
                self.status = format!("Added page {}", at + 1);
            }
            Err(error) => {
                self.status = self.explain(error);
                cx.notify();
            }
        }
    }

    // Delete a page, sending its items to the shelf. Focus the page now at that index.
    fn delete_page(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        let shelf = self.draft.shelf().len();
        match self.draft.delete_page(page) {
            Ok(()) => {
                self.clear(window, cx);
                self.sync_slots(cx);
                let at = page.min(self.draft.page_count() - 1);
                self.jump(List::Page(at), window, cx);
                let moved = self.draft.shelf().len() - shelf;
                self.status = match moved {
                    0 => format!("Deleted page {}", page + 1),
                    1 => format!("Deleted page {} · 1 item moved to the shelf", page + 1),
                    n => format!("Deleted page {} · {n} items moved to the shelf", page + 1),
                };
            }
            Err(Error::InvalidList(_)) => {
                self.status = board::ONLY_PAGE.into();
                cx.notify();
            }
            Err(Error::Fixed(_)) => {
                self.status = board::PROTECTED_PAGE.into();
                cx.notify();
            }
            Err(error) => {
                self.status = self.explain(error);
                cx.notify();
            }
        }
    }

    fn history(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        let focused = self.focused(window).and_then(|pos| self.item(pos));
        self.clear(window, cx);
        let changed = if redo {
            self.draft.redo()
        } else {
            self.draft.undo()
        };
        self.sync_slots(cx);
        // Undoing a new folder removes the focused tile itself.
        let layout = self.draft.layout();
        if let Some(id) = focused.filter(|id| layout.values().any(|ids| ids.contains(id))) {
            self.go(self.resting(locate(&self.draft, id)), window, cx);
        } else {
            self.jump(self.active, window, cx);
        }
        self.status = match (changed, redo) {
            (true, true) => "Redid the last change",
            (true, false) => "Undid the last change",
            (false, true) => "Nothing to redo",
            (false, false) => "Nothing to undo",
        }
        .into();
    }

    fn review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query = None;
        if self.review {
            self.jump(self.active, window, cx);
        } else {
            self.review = true;
            self.full_layout = false;
            self.review_scroll.set_offset(gpui::Point::default());
            window.focus(&self.review_focus, cx);
            cx.notify();
        }
    }

    fn find(&mut self, query: String, offset: isize, window: &mut Window, cx: &mut Context<Self>) {
        self.result = 0;
        let found = matches(&self.draft, &query);
        if !found.is_empty() {
            self.result = offset.rem_euclid(found.len() as isize) as usize;
            self.go(found[self.result], window, cx);
        } else {
            self.jump(self.active, window, cx);
        }
        self.query = Some(query);
        cx.notify();
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cx.has_active_drag() {
            self.clear(window, cx);
        } else if self.loading(cx).is_some() {
            self.connection.loading = None;
            self.jump(self.active, window, cx);
        } else if self.query.take().is_some() {
            // Esc closes the find field first.
        } else if self.review {
            self.review(window, cx);
        } else if !self.selected.is_empty() {
            self.clear(window, cx);
        } else if self.open.is_some() {
            self.close_folder(window, cx);
        }
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let k = key.key.as_str();
        let shift = key.modifiers.shift;
        self.hover = None;
        self.peek = None;
        if self.popup.take().is_some() {
            cx.notify();
            if k == "escape" {
                return;
            }
        }
        if matches!(self.device_panel, Some(device::Panel::Working(_))) {
            window.prevent_default();
            cx.stop_propagation();
            return;
        }
        if key.modifiers.platform && matches!(k, "q" | "w") {
            window.remove_window();
            return;
        }
        // No layout yet: only reading a phone does anything.
        if self.blank {
            if key.modifiers.platform && k == "r" && !self.connection.busy() {
                self.read_usb(false, window, cx);
                window.prevent_default();
            }
            return;
        }
        // The layout-changed dialog takes every key. Esc keeps the draft. It can appear while
        // you type, so only ⌘Return that is not held loads the iPhone: Return alone, a repeat
        // or another modifier replaces nothing.
        if self.confirm_read {
            match k {
                "escape" => self.keep_draft(window, cx),
                "enter" if !event.is_held && key.modifiers == gpui::Modifiers::command() => {
                    self.read_usb(true, window, cx)
                }
                _ => {}
            }
            window.prevent_default();
            cx.stop_propagation();
            return;
        }
        if self.rehearsal.is_some() || self.device_panel.is_some() {
            match k {
                "escape" => self.close_panel(window, cx),
                "tab" => {
                    if shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    // A job's dialog holds the focus itself. Keep Tab inside it, so Space
                    // cannot press the toolbar it covers and dismiss a result.
                    let dialog = self
                        .device_panel
                        .as_ref()
                        .is_some_and(|p| !matches!(p, device::Panel::Copies { .. }));
                    if dialog && !self.review_focus.contains_focused(window, cx) {
                        window.focus(&self.review_focus, cx);
                    }
                }
                _ => return,
            }
            window.prevent_default();
            return;
        }
        if self.naming.is_some() && !self.review && self.organizer.is_none() {
            self.naming_key(event, cx);
            window.prevent_default();
            return;
        }
        if self.profiles.is_some() {
            self.profile_key(event, window, cx);
            return;
        }
        if self.organizer.is_some() {
            self.organizer_key(event, window, cx);
            return;
        }
        #[cfg(any(debug_assertions, test))]
        {
            if self.sharing {
                self.sharing_key(event, window, cx);
                return;
            }
        }
        if cx.has_active_drag() && matches!(k, "space" | "enter") {
            window.prevent_default();
            return;
        }
        if key.modifiers.platform {
            match k {
                "p" | "o" => self.open_panel(k == "p", window, cx),
                #[cfg(any(debug_assertions, test))]
                "k" if development() => self.open_sharing(window, cx),
                "f" => self.find(String::new(), 0, window, cx),
                "z" => self.history(shift, window, cx),
                "i" => self.review(window, cx),
                "=" | "+" => self.set_zoom(self.zoom + 0.1, cx),
                "-" => self.set_zoom(self.zoom - 0.1, cx),
                "0" => self.set_zoom(1., cx),
                "l" => {
                    if shift {
                        self.show_shelf = !self.show_shelf;
                    } else {
                        self.show_library = !self.show_library;
                    }
                    cx.notify();
                }
                // The find field and the review keep the pages still.
                "left" | "right" | "up" | "down" if self.query.is_some() || self.review => {}
                "left" | "right" if key.modifiers.alt => {
                    if let List::Page(page) = self.active {
                        let to = if k == "left" {
                            page.saturating_sub(1)
                        } else {
                            page + 1
                        };
                        self.move_page(page, to, window, cx);
                    }
                }
                // Delete the active page when nothing is selected or being typed.
                "backspace" if self.selected.is_empty() && self.query.is_none() && !self.review => {
                    match self.active {
                        List::Page(page) => self.delete_page(page, window, cx),
                        _ => return,
                    }
                }
                "left" => self.nudge(0, -1, window, cx),
                "right" => self.nudge(0, 1, window, cx),
                "up" => self.nudge(-1, 0, window, cx),
                "down" => self.nudge(1, 0, window, cx),
                "r" if !self.connection.busy() => self.read_usb(false, window, cx),
                // The Apply sheet's shortcut. Return alone, a repeat or another modifier
                // never applies, so a stray key cannot write to the phone.
                "enter"
                    if self.review
                        && !event.is_held
                        && key.modifiers == gpui::Modifiers::command()
                        && self.apply_offered() =>
                {
                    self.apply_now(window, cx)
                }
                "n" if key.modifiers.alt => {
                    let focused = self.focused(window).and_then(|pos| self.item(pos));
                    self.new_folder(self.folder_candidates(focused), window, cx);
                }
                "v" if self.query.is_some() => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.find(text.trim().to_owned(), 0, window, cx);
                    }
                }
                _ => return,
            }
        } else if key.modifiers.alt && !key.modifiers.control && k == "enter" {
            // Option-Return inserts the selection before the focused item.
            let focused = self.focused(window).filter(|&pos| self.item(pos).is_some());
            match focused {
                Some(pos) if !self.selected.is_empty() && self.query.is_none() && !self.review => {
                    self.insert(pos, false, window, cx)
                }
                _ => return,
            }
        } else if key.modifiers.control || key.modifiers.alt {
            return;
        } else if k == "escape" {
            self.cancel(window, cx);
        } else if let Some(mut query) = self.query.clone() {
            let mut offset = 0;
            match k {
                "enter" => {
                    self.query = None;
                    window.prevent_default();
                    cx.notify();
                    return;
                }
                "up" => offset = self.result as isize - 1,
                "down" | "tab" => offset = self.result as isize + 1,
                _ if folder::type_text(&mut query, key, cx) => {}
                _ => return,
            }
            self.find(query, offset, window, cx);
        } else if k == "tab" {
            if shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            cx.notify();
        } else if k == "/" {
            self.find(String::new(), 0, window, cx);
        } else if self.review {
            match k {
                "up" | "down" => self.scroll_review(k == "down", cx),
                _ => return,
            }
        } else if k == "d" {
            self.jump(List::Dock, window, cx);
        } else if let Some(n) = k.parse::<usize>().ok().filter(|n| *n > 0) {
            self.jump(List::Page(n - 1), window, cx);
        } else if matches!(k, "[" | "]") {
            self.step(k == "]", window, cx);
        } else if let Some(mut pos) = self.focused(window) {
            let slots = self.draft.slots(pos.list);
            let last = slots.len() - 1;
            match k {
                "space" | "enter" if !event.is_held => {
                    self.activate(pos, k == "space", shift, window, cx)
                }
                "left" | "right" | "up" | "down" | "home" | "end" => {
                    pos.index = match k {
                        "left" => pos.index.saturating_sub(1),
                        "right" => pos.index + 1,
                        "up" | "down" => layout::vertical_neighbor(&slots, pos.index, k == "down"),
                        "home" => 0,
                        _ => last,
                    }
                    .min(last);
                    self.go(pos, window, cx);
                }
                _ => return,
            }
        } else {
            return;
        }
        window.prevent_default();
    }
}

// `ready` runs on the new window's editor before it is first drawn.
fn open_editor(
    cx: &mut App,
    ready: impl FnOnce(&mut Editor, &mut Window, &mut Context<Editor>) + 'static,
) {
    let bounds = Bounds::centered(None, size(px(940.), px(786.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(610.), px(650.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Homefolio".into()),
                // The toolbar draws into the title bar, beside the traffic lights.
                appears_transparent: true,
                traffic_light_position: Some(gpui::point(px(18.), px(18.))),
            }),
            ..Default::default()
        },
        move |window, cx| {
            cx.new(|cx| {
                let mut editor = Editor::new(window, cx);
                ready(&mut editor, window, cx);
                editor
            })
        },
    )
    .detach_and_log_err(cx);
}

fn main() -> std::io::Result<()> {
    if std::env::args_os().nth(1).is_some_and(|arg| arg == "--mcp") {
        use std::io::IsTerminal;
        if std::io::stdin().is_terminal() {
            eprintln!(
                "Homefolio MCP server ready on stdio. Waiting for an MCP client. Press Ctrl-C to exit."
            );
        }
        return mcp::serve(
            std::io::stdin().lock(),
            std::io::stdout().lock(),
            bridge::call,
        );
    }
    gpui_platform::application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        open_editor(cx, |_, _, _| {});
        cx.activate(true);
    });
    Ok(())
}
