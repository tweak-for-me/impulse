//! The shown map and what the user did with it, shared by the stage, the sidebar and the card.
//! They observe it; it notifies on what a person does (clicks, typing, the player's position), never per frame.

mod card;
mod course;
mod facts;
mod groups;
mod icons;
mod listing;
mod load;
mod marks;
mod media;
mod merge;
mod packs;
mod spot;
mod teleport;
mod tracking;

use std::{path::PathBuf, rc::Rc, sync::Arc, time::Duration};

pub use client::map::{Pinned, Place, listing::Marks, plane};
use client::{
    library::GameId,
    map::{
        Located,
        listing::Search,
        state::{Face, Layers, Look, PinEdit, Saved, View},
    },
    storage::Paths,
};
use gpui_kit::{App, Context, Entity, EntityId, EventEmitter, SharedString, Subscription};
use model::{Camera, Failure, Icon, Locale, Map, Point, Ref};

use super::{markers::GroupIcon, pictures::icons::Icons, screen::MapScreen};
use crate::{
    Load,
    run::{Fix, Lease, MapRun},
};
pub use facts::Found;
pub use groups::{GroupEdit, Home};
pub use load::show;
pub use media::{Attach, Target};
pub use packs::{Changed, Compare};
pub use spot::{Spot, Then};
pub use teleport::Abilities;

// How often the open map wants the player's position, and the minimap, which follows the player.
const EVERY: Duration = Duration::from_secs(1);
const LIVE_EVERY: Duration = Duration::from_millis(250);

pub enum BoardEvent {
    /// A map went up; `first`: another map than the one shown, not a fresher copy of it; `retiled`: its tiles differ.
    Installed { first: bool, retiled: bool },
    /// The player moved, or was lost (`fix` false: the position is the last one); only the stage draws where. A notify
    /// tells whether there is a player at all.
    Moved { fix: bool },
    /// The player looks another way, where they were.
    Turned,
    /// `map`, one of the user's with no place in the game yet, was shown while the camera is where it is.
    Begun { map: Ref, camera: Camera },
    /// The camera was told again, or lost, while the map has no place in the game.
    Sighted,
    /// The user says that on `map` the player, where the camera is, stands `at` this point.
    Stood { map: Ref, camera: Camera, at: Point },
    /// What shows changed: filters, layers, the search, found pins.
    Filtered,
    /// A pin or a mark of the user's was opened or closed.
    Selected,
    /// A new mark's card is open: its name takes the focus.
    MarkAdded,
    /// The open mark changed elsewhere than in its card: dragged, typed, imported.
    MarkMoved,
    /// The view should show `to`; `close`: near enough to tell pins apart.
    Bring { to: Point, close: bool },
    /// The trainer moved the player to `to`, from where the run's last fix with its height had them.
    Teleported { to: [f64; 3], from: Option<[f64; 3]> },
    /// `Then::Mark` marked a pin found.
    Found(SharedString),
    /// A pin of the user's was deleted, to say so: what shows came with `Filtered`.
    MarkDeleted,
    /// TRACK THIS PIN (`None`: STOP): `Maps` owns what is tracked.
    Track(Option<Place>),
    /// NEXT UNFOUND.
    TrackNext,
    /// A word of a pin of the user's in a group changed: what a list or a search holds, not what the map counts.
    Relisted,
    /// The user's marks or records were written: news for their other PCs. A view, a camera or a filter is not.
    Edited,
}

impl BoardEvent {
    pub fn changes_places(&self) -> bool {
        matches!(self, Self::Installed { .. } | Self::Filtered | Self::Relisted | Self::MarkMoved)
    }
}

impl EventEmitter<BoardEvent> for Board {}

/// Changes to the shared map, independent of any screen's filters and selection.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MapChange {
    Offers,
    Content,
    Note(Rc<str>),
    Files,
    Progress,
    Player,
    /// What the trainer can do on the map: TELEPORTABLE ONLY follows it.
    Abilities,
    /// The user's views, or the desktop's filters they are compared with.
    Views,
}

impl EventEmitter<MapChange> for Board {}

/// A map, the game it is for, its language and its revision.
type Asked<'a> = (&'a Ref, Option<&'a GameId>, &'a Locale, Option<&'a str>);

pub struct Board {
    paths: Paths,
    // The shown map's (its saved state is kept under it), its game, which the user may tie it to, and its locale: boards
    // share a copy only when all match.
    id: Option<Ref>,
    game: Option<GameId>,
    // What the source calls it, kept with the state for lists that cannot ask.
    title: String,
    locale: Option<Locale>,
    revision: Option<String>,
    pub map: Load<Rc<Map>>,
    // The copy's picture icons, shared with a board that takes the copy; it notifies this board when they are in.
    icons: Option<(Entity<Icons>, Subscription)>,
    art: PathBuf,
    // The copy is its load's last word: a board taking it needs no load of its own.
    settled: bool,
    // Shared so a frame can hold it while it paints.
    pub saved: Rc<Saved>,
    /// The map's groups and the user's, counted; shared so a frame can hold it.
    pub layers: Rc<Layers>,
    search: Search,
    /// The place whose card is open.
    pub card: Option<Place>,
    draft: Option<(Rc<str>, PinEdit)>,
    run: Option<MapRun>,
    // Queued moves hold only a weak reference to this run's generation.
    run_id: Arc<u32>,
    pub(super) route_id: u32,
    pub(super) presenting: bool,
    // The last fix on this map, and whether the tracker places the player there now.
    pub(super) player: Option<Fix>,
    // Who told it: another tracker counts from elsewhere.
    told_by: Option<EntityId>,
    pub(super) fixed: bool,
    // What went wrong last, shown on the map.
    pub note: Option<Failure>,
    // The open game's TELEPORT HEIGHT, which `Maps` keeps here.
    lift: f64,
    // What the open game's trainer can do, run or not; `Maps` keeps it here.
    abilities: Abilities,
    // The player's position is asked for only while the map is on screen, this often.
    open: bool,
    // The window that shows it can be seen.
    seen: bool,
    every: Duration,
    // Off for the minimap's board: the user's state of a map is written by the board they change it on.
    saves: bool,
    found_watch: std::rc::Weak<()>,
    // A pack is on its way in.
    packing: bool,
    // COMPARE ON MAP, and what WITH PACKS marks.
    compare: Option<Compare>,
    pub changed: Option<Rc<Changed>>,
    // Done once the map asked for is in.
    waiting: Option<Then>,
    // What `Maps` tracks, as this board draws it.
    route: Option<course::Route>,
    _fixes: Option<(Lease, Vec<Subscription>)>,
}

impl Board {
    /// `art`: the pictures' cache, which icon sheets come from.
    pub fn new(paths: Paths, art: PathBuf) -> Self {
        Self::with(paths, art, EVERY, true)
    }

    /// The minimap's: it follows the player closely and never writes the user's state.
    pub fn live(paths: Paths, art: PathBuf) -> Self {
        Self::with(paths, art, LIVE_EVERY, false)
    }

    fn with(paths: Paths, art: PathBuf, every: Duration, saves: bool) -> Self {
        Self {
            paths,
            id: None,
            game: None,
            title: String::new(),
            locale: None,
            revision: None,
            map: Load::Pending,
            icons: None,
            art,
            settled: false,
            saved: Rc::default(),
            layers: Rc::default(),
            search: Search::default(),
            card: None,
            draft: None,
            run: None,
            run_id: 0.into(),
            route_id: 0,
            presenting: false,
            player: None,
            told_by: None,
            fixed: false,
            note: None,
            lift: 0.,
            abilities: Abilities::default(),
            open: false,
            seen: true,
            every,
            saves,
            found_watch: Default::default(),
            packing: false,
            compare: None,
            changed: None,
            waiting: None,
            route: None,
            _fixes: None,
        }
    }

    pub fn id(&self) -> Option<&Ref> {
        self.id.as_ref()
    }

    pub fn game(&self) -> Option<&GameId> {
        self.game.as_ref()
    }

    pub fn asked(&self) -> Option<Asked<'_>> {
        Some((self.id.as_ref()?, self.game.as_ref(), self.locale.as_ref()?, self.revision.as_deref()))
    }

    pub fn icon<'a>(&'a self, face: Option<&'a Face>, cx: &'a App) -> GroupIcon<'a> {
        use super::pictures::icons::Picture;
        let (Load::Ready(map), Some(face)) = (&self.map, face) else { return GroupIcon::Default };
        if let Face::Map(at) = face {
            match map.categories.get(at.0).and_then(|category| category.groups.get(at.1)).and_then(|group| group.icon.as_ref()) {
                Some(Icon::Glyph(glyph)) => return GroupIcon::Glyph(*at, glyph),
                Some(Icon::Image { .. }) => {}
                None => return GroupIcon::Default,
            }
        }
        match self.icons.as_ref().map(|(icons, _)| icons.read(cx).get(face)) {
            Some(Picture::Ready(picture)) => GroupIcon::Picture(face, picture),
            Some(Picture::Loading) => GroupIcon::Pending,
            _ => GroupIcon::Default,
        }
    }

    /// Keeps what changed of the user's state of the map on screen; blocking, so saves land in order (small, on a click).
    pub fn save(&mut self, cx: &mut Context<Self>) {
        if !self.saves || !matches!(self.map, Load::Ready(_)) {
            return;
        }
        if let Some(change) = self.commit_text() {
            cx.emit(change);
            cx.emit(BoardEvent::Relisted);
            cx.notify();
        }
        if self.saved_mut().flush() {
            cx.emit(BoardEvent::Edited);
        }
    }

    /// The user's state of this map as another board changed it.
    pub fn adopt(&mut self, saved: Rc<Saved>, cx: &mut Context<Self>) {
        self.saved = saved.effective();
        self.recount();
        self.want_icons(cx);
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    fn content_mut(&mut self, cx: &mut Context<Self>) -> &mut Saved {
        cx.emit(MapChange::Content);
        self.saved_mut()
    }

    fn saved_mut(&mut self) -> &mut Saved {
        Rc::make_mut(&mut self.saved)
    }

    /// The stage's camera, kept with the map at the next save.
    pub fn keep_camera(&mut self, kept: Option<KeptCamera>) {
        let (camera, angle) = (kept.map(|kept| (kept.x, kept.y, kept.span)), kept.map_or(0., |kept| kept.angle));
        if (self.saved.view().camera, self.saved.view().angle) != (camera, angle) {
            let view = self.saved_mut().view_mut();
            (view.camera, view.angle) = (camera, angle);
        }
    }

    /// Changes what the user set of this map (filters, its style) and keeps it.
    pub fn filter(&mut self, change: impl FnOnce(&mut View), cx: &mut Context<Self>) {
        change(self.saved_mut().view_mut());
        self.filtered(cx);
    }

    /// One of SHOW ON MAP's switches: every map's, or this one's alone under a view that keeps its layers.
    pub fn set_layer(&mut self, layer: fn(&mut Look) -> &mut bool, on: bool, cx: &mut Context<Self>) {
        if !self.saved.keeps_look() {
            MapScreen::edit(|screen| *layer(&mut screen.look) = on, cx);
        }
        self.filter(|view| *layer(&mut view.look) = on, cx);
    }

    /// A switch was set on another map's board.
    pub fn look_changed(&mut self, cx: &mut Context<Self>) {
        if self.follow_look(cx) {
            cx.emit(BoardEvent::Filtered);
            cx.notify();
        }
    }

    /// Takes every map's layers, unless the view on keeps its own; whether they changed.
    fn follow_look(&mut self, cx: &App) -> bool {
        let look = MapScreen::get(cx).look;
        let changes = !self.saved.keeps_look() && self.saved.view().look != look;
        if changes {
            self.saved_mut().view_mut().look = look;
        }
        changes
    }

    /// Changes the user's views or applies one, and keeps it.
    pub fn views(&mut self, change: impl FnOnce(&mut Saved, &Layers), cx: &mut Context<Self>) {
        let layers = self.layers.clone();
        change(self.saved_mut(), &layers);
        cx.emit(MapChange::Views);
        self.filtered(cx);
    }

    fn filtered(&mut self, cx: &mut Context<Self>) {
        self.follow_look(cx);
        self.save(cx);
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    /// After a change of the pins, the groups or what of them is found or hidden.
    fn edited(&mut self, cx: &mut Context<Self>) {
        self.recount();
        self.filtered(cx);
    }

    /// A copy's FOUND marks the map's pin it stands in for.
    pub fn toggle_found(&mut self, place: &Place, cx: &mut Context<Self>) {
        let unfound = self.unfound(std::slice::from_ref(place));
        let Load::Ready(map) = &self.map else { return };
        match place {
            Place::Map(index) => {
                let id = map.pins[*index].id.clone();
                self.saved_mut().toggle_found(&id);
            }
            Place::Mine(id) => self.saved_mut().toggle_found_mine(id),
        }
        cx.emit(MapChange::Progress);
        self.edited(cx);
        self.tell_found(&unfound, cx);
    }

    /// M: the open card's FOUND.
    pub fn toggle_selected_found(&mut self, cx: &mut Context<Self>) {
        if let Some(place) = self.card.clone() {
            self.toggle_found(&place, cx);
        }
    }

    /// After any change of the state: its groups and counts, and the open group, whose place may change.
    fn recount(&mut self) {
        if let Load::Ready(map) = &self.map {
            self.layers = Rc::new(Layers::new(map, &self.saved));
            let with_packs = self.compare == Some(Compare::WithPacks);
            self.changed = with_packs.then(|| Rc::new(packs::changed(map, &self.saved, &self.layers)));
            self.search.recount(&self.saved, &self.layers);
        }
    }

    /// Marks `places` found or not: a list's MARK ALL AS FOUND and CLEAR FOUND.
    pub fn set_found(&mut self, places: &[Place], on: bool, cx: &mut Context<Self>) {
        let unfound = if on { self.unfound(places) } else { Vec::new() };
        self.mark(places, on, cx);
        self.tell_found(&unfound, cx);
    }

    fn mark(&mut self, places: &[Place], on: bool, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let map = map.clone();
        let saved = self.saved_mut();
        let mut changed = false;
        for place in places {
            changed |= place.set_found(&map, saved, on);
        }
        if changed {
            cx.emit(MapChange::Progress);
        }
        self.edited(cx);
    }

    /// `place` as the user and the enabled packs have it.
    pub fn locate(&self, place: &Place) -> Option<Located<'_>> {
        place.locate(self.map.ready()?, &self.saved, &self.layers)
    }

    pub fn on_screen(&self, id: &Ref) -> bool {
        self.open && self.id.as_ref() == Some(id)
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The map up, and its id.
    fn shown(&self) -> Option<(&Rc<Map>, &Ref)> {
        let Load::Ready(map) = &self.map else { return None };
        Some((map, self.id.as_ref()?))
    }

    /// Whether what shows it can be seen: an open map nobody sees asks the trainer for nothing.
    pub fn set_seen(&mut self, seen: bool, cx: &mut Context<Self>) {
        if self.seen != seen {
            self.seen = seen;
            if self.open {
                self.watch(cx);
            }
        }
    }

    /// Another screen shows the map: it alone asks while nobody sees the open one.
    pub(super) fn set_presenting(&mut self, presenting: bool, cx: &mut Context<Self>) {
        self.presenting = presenting;
        if self.open && !self.seen {
            self.watch(cx);
        }
    }

    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        if !open {
            self.set_compare(None, cx);
        }
        self.watch(cx);
    }
}

/// The stage's camera as kept with the map's state: its center, span and turn.
#[derive(Clone, Copy)]
pub struct KeptCamera {
    pub x: f64,
    pub y: f64,
    pub span: f64,
    pub angle: f64,
}
