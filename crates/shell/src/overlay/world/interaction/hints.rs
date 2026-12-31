//! What the bar of keys tells: of the pin under the crosshair, or of the one being moved.

use std::{sync::Arc, time::Instant};

use client::{bindings::Global, map::world::Help};
use gpui_kit::{App, RenderImage, SharedString};
use i18n::Key as Message;
use model::{Key, Modifiers};

use super::edit::Draft;
use crate::overlay::{Layer, world::WorldContext};
use crate::{
    hotkeys::{caption, key_text},
    map::Standing,
    ui::{key, text::t},
};

#[derive(Clone, PartialEq)]
pub(in crate::overlay) struct Hints {
    pub name: SharedString,
    pub group: Option<SharedString>,
    /// As it stands in the game; `None`: a sample.
    pub face: Option<Arc<RenderImage>>,
    /// Metres.
    pub distance: u32,
    /// Of the pin being moved: how far along the ground and up, in metres.
    pub moved: Option<[f64; 2]>,
    pub(super) shortcuts: [Option<Global>; Global::FOCUS.len()],
    /// What may be done and is told.
    pub can: Vec<(Global, Message)>,
    pub keys: Keys,
}

impl Hints {
    pub(in crate::overlay::world) fn new(
        pin: &Standing,
        draft: Option<(&Draft, &model::Frame)>,
        aiming: bool,
        game: &WorldContext,
        face: Option<Arc<RenderImage>>,
        cx: &App,
    ) -> Self {
        let live = game.live.read(cx);
        let layer = game.layer.read(cx);
        let maps = game.maps.read(cx);
        let shortcuts =
            Global::FOCUS.map(|action| (draft.is_none() && !aiming && maps.can_act_live(&pin.place, action, cx)).then_some(action));
        let can = match draft {
            Some((draft, _)) => moving(draft.confirming(Instant::now()), !game.in_game.read(cx).world_over(), aiming),
            None => offered(pin, shortcuts.into_iter().flatten(), game, cx),
        };
        let keys = Keys::new(can.iter().copied(), layer, layer.held);
        let moved = draft.map(|(draft, frame)| draft.moved(frame));
        Self {
            name: pin.name.clone(),
            group: live.group(&pin.place, cx),
            face,
            distance: pin.distance.round() as u32,
            moved,
            shortcuts,
            can,
            keys,
        }
    }
}

/// What may be done, and by which keys.
#[derive(Clone, PartialEq)]
pub(in crate::overlay) struct Keys {
    pub each: Vec<(Global, Message, Key)>,
    /// The modifiers all of them take, told once.
    shared: Option<Modifiers>,
    held: bool,
}

impl Keys {
    pub fn new(can: impl IntoIterator<Item = (Global, Message)>, layer: &Layer, held: Modifiers) -> Self {
        let each: Vec<_> = can.into_iter().filter_map(|(global, does)| Some((global, does, layer.key(global)?))).collect();
        let shared = shared(each.iter().map(|&(.., key)| key.parts().0));
        Self { held: shared == Some(held), each, shared }
    }

    /// Whether the bar waits for them.
    pub fn wait(&self) -> bool {
        self.shared.is_some() && !self.held
    }

    /// What to hold for the keys as `text` tells them, unless it is held.
    pub fn hold(&self) -> Option<SharedString> {
        let &(.., key) = self.each.first().filter(|_| self.wait())?;
        let (whole, bare) = (key_text(Some(key)), key_text(Some(key.parts().1)));
        Some(whole.strip_suffix(&*bare)?.trim_end_matches('+').to_owned().into())
    }

    pub fn text(&self, key: Key) -> SharedString {
        key_text(Some(if self.shared.is_some() { key.parts().1 } else { key }))
    }
}

fn shared(mut each: impl Iterator<Item = Modifiers>) -> Option<Modifiers> {
    let first = each.next().filter(|first| *first != Modifiers::default())?;
    each.all(|other| other == first).then_some(first)
}

fn offered(pin: &Standing, actions: impl Iterator<Item = Global>, game: &WorldContext, cx: &App) -> Vec<(Global, Message)> {
    let settings = game.settings.read(cx).prefs().world;
    if settings.help == Help::Off {
        return Vec::new();
    }
    let label = |action| match action {
        Global::PinFound if pin.marker.found => key::WORLD_UNFOUND,
        Global::PinTrack if pin.tracked() => key::MAP_ROUTE_STOP,
        _ => caption(action),
    };
    actions.filter(|&action| settings.shows_action(action)).map(|action| (action, label(action))).collect()
}

/// While a pin is moved. `ring`: PIN THERE can place it, and `aiming` it does.
pub(super) fn moving(confirming: bool, ring: bool, aiming: bool) -> Vec<(Global, Message)> {
    let delete = if confirming { key::WORLD_CONFIRM } else { caption(Global::PinDelete) };
    let keys = [
        (Global::PinPut, caption(Global::PinPut), aiming),
        (Global::PinSave, caption(Global::PinSave), !aiming),
        (Global::PinCancel, caption(Global::PinCancel), true),
        (Global::PinDelete, delete, !aiming),
        (Global::PinFast, caption(Global::PinFast), !aiming),
        (Global::PinThere, caption(Global::PinThere), ring && !aiming),
    ];
    keys.into_iter().filter(|(.., shown)| *shown).map(|(global, does, _)| (global, does)).collect()
}

impl Hints {
    pub(in crate::overlay::world) fn sample(game: &WorldContext, cx: &App) -> Hints {
        let settings = game.settings.read(cx).prefs().world;
        let can = Global::FOCUS.into_iter().filter(|global| settings.shows_action(*global)).map(|global| (global, caption(global)));
        Hints {
            name: t(cx, key::OVERLAY_NEARBY_SAMPLE_NAME),
            group: Some(t(cx, key::OVERLAY_NEARBY_SAMPLE_GROUP)),
            face: None,
            distance: 24,
            moved: None,
            shortcuts: Default::default(),
            can: Vec::new(),
            keys: Keys::new(can, game.layer.read(cx), Modifiers::default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTRL: Modifiers = Modifiers { control: true, alt: false, shift: false, win: false };

    #[test]
    fn modifiers_are_told_once_when_all_keys_take_the_same() {
        let alt = Modifiers { alt: true, ..Modifiers::default() };
        assert_eq!(shared([CTRL, CTRL].into_iter()), Some(CTRL));
        assert_eq!(shared([CTRL, alt].into_iter()), None);
        assert_eq!(shared([Modifiers::default(); 2].into_iter()), None, "single keys, as those of a move");
        assert_eq!(shared([].into_iter()), None);
    }

    #[test]
    fn keys_wait_only_for_what_they_share() {
        let keys = |shared, held| Keys { each: vec![(Global::PinFound, key::WORLD_FOUND, Key::new(CTRL, b'G'))], shared, held };
        let told = |keys: Keys| (keys.hold().map(String::from), keys.text(Key::new(CTRL, b'G')).to_string());
        assert_eq!(told(keys(Some(CTRL), false)), (Some("CTRL".into()), "G".into()));
        assert_eq!(told(keys(Some(CTRL), true)), (None, "G".into()));
        assert_eq!(told(keys(None, false)), (None, "CTRL+G".into()));
    }
}
