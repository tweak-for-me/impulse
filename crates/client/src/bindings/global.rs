//! The app's own hotkeys, shared by every game.

use model::{
    Key, Modifiers, Trigger,
    keyboard::{DELETE, DOWN, ENTER, EQUALS, ESCAPE, LEFT, LEFT_SHIFT, MINUS, PAGE_DOWN, PAGE_UP, RIGHT, RIGHT_SHIFT, UP},
    mouse::{MBUTTON, RBUTTON, WHEEL_DOWN, WHEEL_UP},
};

use self::Group::{Aiming, Always, Editing, Focus, Wheel};

const CTRL_SHIFT: Modifiers = Modifiers { control: true, shift: true, alt: false, win: false };
const NONE: Modifiers = Modifiers { control: false, shift: false, alt: false, win: false };

/// What goes on with the pins in the game: some keys act only meanwhile.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Pinning {
    /// A place for a pin is looked for.
    pub aiming: bool,
    pub editing: bool,
    /// A pin is aimed at, and the wheel may open on it.
    pub wheel: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Global {
    Overlay,
    Minimap,
    ZoomIn,
    ZoomOut,
    Pins,
    PinHere,
    PinShot,
    PinThere,
    PinPut,
    MarkNearby,
    ShowNearby,
    TeleportNearby,
    TeleportBack,
    TrackNext,
    PinFound,
    PinTrack,
    PinTravel,
    PinEdit,
    PinShow,
    PinWheel,
    PinLeft,
    PinRight,
    PinUp,
    PinDown,
    PinFar,
    PinNear,
    PinFast,
    PinSave,
    PinCancel,
    PinDelete,
}

/// When an action's key acts, and which keys it takes.
#[derive(Clone, Copy)]
enum Group {
    /// A chord, at any time.
    Always,
    /// As `Always`, but it does nothing with no pin aimed at.
    Focus,
    /// Any key, while a place for a pin is looked for.
    Aiming,
    /// Any key that can be held, while the wheel may open.
    Wheel,
    /// A plain key, while a pin is edited.
    Editing,
}

struct Row {
    action: Global,
    name: &'static str,
    key: Option<Key>,
    group: Group,
    required: bool,
}

const fn row(action: Global, name: &'static str, key: Option<Key>, group: Group) -> Row {
    Row { action, name, key, group, required: false }
}

impl Row {
    /// It never goes without a key.
    const fn required(self) -> Self {
        Self { required: true, ..self }
    }
}

const fn chord(vk: u8) -> Option<Key> {
    Some(Key::new(CTRL_SHIFT, vk))
}

const fn lone(vk: u8) -> Option<Key> {
    Some(Key::new(NONE, vk))
}

/// All there is to an action, in the enum's order.
const ROWS: &[Row] = &[
    row(Global::Overlay, "overlay", chord(b'O'), Always).required(),
    row(Global::Minimap, "minimap", chord(b'M'), Always),
    row(Global::ZoomIn, "zoom-in", chord(EQUALS), Always),
    row(Global::ZoomOut, "zoom-out", chord(MINUS), Always),
    row(Global::Pins, "pins", None, Always),
    row(Global::PinHere, "pin-here", chord(b'P'), Always),
    row(Global::PinShot, "pin-shot", chord(b'S'), Always),
    row(Global::PinThere, "pin-there", chord(b'X'), Always),
    row(Global::PinPut, "pin-put", lone(RBUTTON), Aiming).required(),
    row(Global::MarkNearby, "mark-nearby", chord(b'F'), Always),
    row(Global::ShowNearby, "show-nearby", chord(b'N'), Always),
    row(Global::TeleportNearby, "teleport-nearby", chord(b'T'), Always),
    row(Global::TeleportBack, "teleport-back", chord(b'B'), Always),
    row(Global::TrackNext, "track-next", chord(b'R'), Always),
    row(Global::PinFound, "pin-found", chord(b'G'), Focus),
    row(Global::PinTrack, "pin-track", chord(b'K'), Focus),
    row(Global::PinTravel, "pin-travel", chord(b'J'), Focus),
    row(Global::PinEdit, "pin-edit", chord(b'E'), Focus),
    row(Global::PinShow, "pin-show", chord(b'L'), Focus),
    row(Global::PinWheel, "pin-wheel", lone(MBUTTON), Wheel),
    row(Global::PinLeft, "pin-left", lone(LEFT), Editing),
    row(Global::PinRight, "pin-right", lone(RIGHT), Editing),
    row(Global::PinUp, "pin-up", lone(UP), Editing),
    row(Global::PinDown, "pin-down", lone(DOWN), Editing),
    row(Global::PinFar, "pin-far", lone(PAGE_UP), Editing),
    row(Global::PinNear, "pin-near", lone(PAGE_DOWN), Editing),
    row(Global::PinFast, "pin-fast", lone(LEFT_SHIFT), Editing),
    row(Global::PinSave, "pin-save", lone(ENTER), Editing),
    row(Global::PinCancel, "pin-cancel", lone(ESCAPE), Editing).required(),
    row(Global::PinDelete, "pin-delete", lone(DELETE), Editing),
];

/// The actions of `group`; one more or fewer than `N` does not compile.
const fn of<const N: usize>(group: Group) -> [Global; N] {
    let mut found = [Global::Overlay; N];
    let (mut at, mut count) = (0, 0);
    while at < ROWS.len() {
        if ROWS[at].group as u8 == group as u8 {
            found[count] = ROWS[at].action;
            count += 1;
        }
        at += 1;
    }
    assert!(count == N);
    found
}

impl Global {
    pub const ALL: [Self; ROWS.len()] = {
        let mut all = [Self::Overlay; ROWS.len()];
        let mut at = 0;
        while at < ROWS.len() {
            all[at] = ROWS[at].action;
            assert!(all[at] as usize == at, "`ROWS` keeps the enum's order: `row` finds an action's by it");
            at += 1;
        }
        all
    };
    pub const FOCUS: [Self; 5] = of(Focus);
    pub const EDIT: [Self; 10] = of(Editing);

    const fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }

    /// `None`: bound only by who wants it.
    pub const fn default_key(self) -> Option<Key> {
        self.row().key
    }

    pub fn required(self) -> bool {
        self.row().required
    }

    pub fn active(self, now: Pinning) -> bool {
        match self.row().group {
            Always | Focus => true,
            Aiming => now.aiming,
            Wheel => now.wheel,
            // The ring takes the pin that is moved: only Cancel is left of its keys.
            Editing => now.editing && (!now.aiming || self == Self::PinCancel),
        }
    }

    /// What fires it bound to `key`: Faster's own is Shift, of either side.
    pub fn triggers(self, key: Key) -> impl Iterator<Item = Trigger> {
        let other = (self == Self::PinFast && Some(key) == self.default_key()).then(|| Key::new(NONE, RIGHT_SHIFT));
        [key].into_iter().chain(other).map(Trigger::of)
    }

    pub(super) fn key(self, vks: impl IntoIterator<Item = u8>) -> Option<Key> {
        let vks: Vec<_> = vks.into_iter().collect();
        // Faster's is a modifier alone, which no chosen key may be.
        let default = self.default_key().filter(|key| key.vks().eq(vks.iter().copied()));
        default.or_else(|| match self.row().group {
            Always | Focus => Key::from_vks(vks),
            Aiming => Key::any(vks),
            // A notch cannot be held.
            Wheel => Key::any(vks).filter(|key| !matches!(key.button(), Some(WHEEL_UP | WHEEL_DOWN))),
            // Plain keys work with the speed modifier. Raw mouse buttons can leak into the game.
            Editing => Key::any(vks).filter(|key| key.button().is_none() && key.vks().count() == 1),
        })
    }

    /// Its name in the files, kept across builds.
    pub fn name(self) -> &'static str {
        self.row().name
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn each_action_is_kept_under_a_name_of_its_own() {
        assert_eq!(Global::ALL.map(Global::name).into_iter().collect::<HashSet<_>>().len(), Global::ALL.len());
    }
}
