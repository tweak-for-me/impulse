//! The shown map and what the user did with it, shared by the stage, the sidebar and the card.
//! They observe it; it notifies on what a person does (clicks, typing, the player's position), never per frame.

mod course;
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

use std::{path::PathBuf, rc::Rc, time::Duration};

use client::{
    map::{
        heading::Bearing,
        state::{Face, Layers, Saved, View},
    },
    storage::Paths,
};
use gpui_kit::{App, Context, Entity, EventEmitter, Subscription};
use image::RgbaImage;
use model::{Failure, Icon, Locale, Map, Point, Ref};
use rustc_hash::FxHashSet;

pub use groups::{GroupEdit, Home};
pub use listing::{Marks, Place};
pub use load::show;
pub use media::{Attach, Target};
pub use packs::{Changed, Compare};
pub use spot::{Found, Pinned, Spot, Then};
pub use teleport::Abilities;

use listing::Scope;

use super::{icons::Icons, markers::GroupIcon};
use crate::{
    Load,
    run::{Lease, Run},
};

// How often the open map wants the player's position, and the minimap, which follows the player.
const EVERY: Duration = Duration::from_secs(1);
const LIVE_EVERY: Duration = Duration::from_millis(250);

pub enum BoardEvent {
    /// A map went up; `first`: another map than the one shown, not a fresher copy of it; `retiled`: its tiles differ.
    Installed { first: bool, retiled: bool },
    /// The player moved, or was lost (`fix` false: the position is the last one); only the stage draws where. A notify
    /// tells whether there is a player at all.
    Moved { fix: bool },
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
    /// `Then::Found` marked a pin.
    Found(Found),
    /// A pin of the user's was deleted.
    MarkDeleted,
    /// TRACK THIS PIN (`None`: STOP): `Maps` owns what is tracked.
    Track(Option<Pinned>),
    /// NEXT UNFOUND.
    TrackNext,
    /// A word of a pin of the user's in a group changed: what a list or a search holds, not what the map counts.
    Relisted,
    /// The user's marks or records were written: news for their other PCs. A view, a camera or a filter is not.
    Edited,
}

impl BoardEvent {
    pub fn changes_places(&self) -> bool {
        matches!(self, Self::Installed { .. } | Self::Filtered | Self::Relisted | Self::MarkDeleted | Self::MarkMoved)
    }
}

impl EventEmitter<BoardEvent> for Board {}

pub struct Board {
    paths: Paths,
    // The shown map's (its saved state is kept under it) and its locale: boards share a copy only when both match.
    id: Option<Ref>,
    // What the source calls it, kept with the state for lists that cannot ask.
    title: String,
    locale: Option<Locale>,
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
    // Each pin's name, group, category and description, lowercased; made on the map's first search.
    haystacks: Vec<String>,
    query: String,
    // The user's pins in groups the search finds, matched on every change while one runs.
    matched: Rc<FxHashSet<Rc<str>>>,
    pub selected: Option<usize>,
    // The group whose places the sidebar lists; the map dims the other groups' pins.
    scope: Option<Scope>,
    // FROM PACKS: the open group lists only what the enabled packs change.
    packs_only: bool,
    // The user's own pin whose card is open.
    pub mark: Option<Rc<str>>,
    run: Option<Run>,
    pub player: Option<[f64; 3]>,
    pub bearing: Option<Bearing>,
    // `player` is a current fix with its height: a pin can keep it.
    pub here: bool,
    /// The tracker's last word was a fix: `player` is where the player is now.
    pub fixed: bool,
    // What went wrong last, shown on the map.
    pub note: Option<Failure>,
    // The open game's TELEPORT HEIGHT, which `Maps` keeps here.
    lift: f64,
    // What the open game's trainer can do, run or not; `Maps` keeps it here.
    abilities: Abilities,
    // The player's position is asked for only while the map is on screen, this often.
    open: bool,
    // A second screen watches the map: the player is asked for closed too, at the minimap's pace.
    panel: bool,
    pub(super) teleporting: bool,
    every: Duration,
    // Off for the minimap's board: the user's state of a map is written by the board they change it on.
    saves: bool,
    // A pack is on its way in.
    packing: bool,
    // COMPARE ON MAP, and what WITH PACKS marks.
    compare: Option<Compare>,
    pub changed: Option<Rc<Changed>>,
    // Done once the map asked for is in.
    waiting: Option<Then>,
    // What `Maps` tracks, as this board draws it.
    route: Option<course::Route>,
    _fixes: Option<(Lease, Subscription)>,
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
            title: String::new(),
            locale: None,
            map: Load::Pending,
            icons: None,
            art,
            settled: false,
            saved: Rc::default(),
            layers: Rc::default(),
            haystacks: Vec::new(),
            query: String::new(),
            matched: Rc::default(),
            selected: None,
            scope: None,
            packs_only: false,
            mark: None,
            run: None,
            player: None,
            bearing: None,
            here: false,
            fixed: false,
            note: None,
            lift: 0.,
            abilities: Abilities::default(),
            open: false,
            panel: false,
            teleporting: false,
            every,
            saves,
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

    pub fn asked(&self) -> Option<(&Ref, &Locale)> {
        self.id.as_ref().zip(self.locale.as_ref())
    }

    /// `face` as drawn; a picture not in yet, or none, the default mark.
    pub fn icon<'a>(&'a self, face: Option<&'a Face>, cx: &'a App) -> GroupIcon<'a> {
        let (Load::Ready(map), Some(face)) = (&self.map, face) else { return GroupIcon::Default };
        let icons = self.icons.as_ref().map(|(icons, _)| icons.read(cx));
        let picture = |picture: Option<&'a RgbaImage>| picture.map_or(GroupIcon::Default, |picture| GroupIcon::Picture(face, picture));
        match face {
            Face::Map(at) => {
                match map.categories.get(at.0).and_then(|category| category.groups.get(at.1)).and_then(|group| group.icon.as_ref()) {
                    Some(Icon::Glyph(glyph)) => GroupIcon::Glyph(*at, glyph),
                    Some(Icon::Image { .. }) => picture(icons.and_then(|icons| icons.get(*at))),
                    None => GroupIcon::Default,
                }
            }
            Face::Mine(name) => picture(icons.and_then(|icons| icons.mine(name))),
        }
    }

    /// Keeps what changed of the user's state of the map on screen; blocking, so saves land in order (small, on a click).
    pub fn save(&mut self, cx: &mut Context<Self>) {
        self.persist(super::PanelChange::Content, cx);
    }

    fn persist(&mut self, change: super::PanelChange, cx: &mut Context<Self>) {
        if !self.saves || !matches!(self.map, Load::Ready(_)) {
            return;
        }
        if self.saved_mut().flush() {
            cx.emit(BoardEvent::Edited);
            if self.panel {
                cx.emit(change);
            }
        }
    }

    /// The user's state of this map as another board changed it.
    pub fn adopt(&mut self, mut saved: Rc<Saved>, cx: &mut Context<Self>) {
        // ORIGINAL is the comparing board's alone.
        if saved.original() {
            Rc::make_mut(&mut saved).set_original(false);
        }
        self.saved = saved;
        self.recount();
        self.want_icons(cx);
        cx.emit(BoardEvent::Filtered);
        cx.notify();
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

    /// Changes what the user set (filters, layers) and keeps it.
    pub fn filter(&mut self, change: impl FnOnce(&mut View), cx: &mut Context<Self>) {
        change(self.saved_mut().view_mut());
        self.filtered(cx);
    }

    /// Changes the user's views or applies one, and keeps it.
    pub fn views(&mut self, change: impl FnOnce(&mut Saved, &Layers), cx: &mut Context<Self>) {
        let layers = self.layers.clone();
        change(self.saved_mut(), &layers);
        self.filtered(cx);
    }

    fn filtered(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    pub fn toggle_found(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let id = map.pins[pin].id.clone();
        self.saved_mut().toggle_found(&id);
        self.progressed(cx);
    }

    fn progressed(&mut self, cx: &mut Context<Self>) {
        self.recount();
        self.persist(super::PanelChange::Progress, cx);
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    /// After any change of the state: its groups and counts, and the open group, whose place may change.
    fn recount(&mut self) {
        if let Load::Ready(map) = &self.map {
            self.layers = Rc::new(Layers::new(map, &self.saved));
            let with_packs = self.compare == Some(Compare::WithPacks);
            self.changed = with_packs.then(|| Rc::new(packs::changed(map, &self.saved, &self.layers)));
            self.rescope();
            self.match_marks();
        }
    }

    /// Marks `places` found or not: a list's MARK ALL AS FOUND and CLEAR FOUND.
    pub fn set_found(&mut self, places: &[Place], on: bool, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let map = map.clone();
        let saved = self.saved_mut();
        for place in places {
            match place {
                Place::Map(pin) => saved.set_found(&map.pins[*pin].id, on),
                Place::Mine(id) => saved.set_found_mine(id, on),
            };
        }
        self.progressed(cx);
    }

    /// Opens a pin's card; `bring` also shows the pin up close.
    pub fn select(&mut self, pin: usize, bring: bool, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        if bring {
            cx.emit(BoardEvent::Bring { to: map.pins[pin].at, close: true });
        }
        (self.selected, self.mark) = (Some(pin), None);
        cx.emit(BoardEvent::Selected);
        cx.notify();
    }

    /// A pin a description links to.
    pub fn select_id(&mut self, id: &str, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        if let Some(index) = map.pins.iter().position(|pin| pin.id == id) {
            self.select(index, true, cx);
        }
    }

    /// Closes the open card; false when none was open.
    pub fn deselect(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.selected.is_some() || self.mark.is_some();
        if open {
            (self.selected, self.mark) = (None, None);
            cx.emit(BoardEvent::Selected);
            cx.notify();
        }
        open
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

pub fn plane((x, y): (f64, f64)) -> Point {
    Point { x, y }
}
