//! PIN THERE probes for depth on entry. Only a subsequent press can place a pin.

use std::time::Duration;

use futures::future::{self, Either};
use gpui_kit::Context;
use model::Surface;

use super::{Coordinates, WorldPins};
use crate::{map::Ground, ui::key};

// A game that stops drawing never answers.
const WITHIN: Duration = Duration::from_secs(3);
// A starry sky can have depth too.
pub(in crate::overlay::world) const FARTHEST: f32 = 2000.;

pub(in crate::overlay::world) fn request(pins: &mut WorldPins, place: bool, cx: &mut Context<WorldPins>) {
    let game = &pins.game;
    let scene = game.in_game.read(cx).scene();
    let pick = scene.and_then(|scene| Some(scene.pick(game.ring(scene.frame()?, cx)?)));
    let Some(pick) = pick else {
        pins.interaction.end_aim();
        return;
    };
    let ground = game.live.read(cx).ground(cx);
    let task = cx.spawn(async move |pins, cx| {
        let surface = match future::select(pick, cx.background_executor().timer(WITHIN)).await {
            Either::Left((surface, _)) => surface,
            Either::Right(_) => Surface::Nothing,
        };
        pins.update(cx, |pins, cx| {
            let unsupported = surface == Surface::Unsupported;
            let placed = matches!(surface, Surface::Point(at) if place && ground.is_some_and(|ground| put(pins, &ground, at, cx)));
            if placed || unsupported {
                pins.interaction.end_aim();
                pins.show(cx);
            }
            if unsupported || place && !placed {
                pins.game.notes.update(cx, |notes, cx| notes.world_nowhere(unsupported.then_some(key::OVERLAY_WORLD_NO_DEPTH), cx));
            }
        })
        .ok();
    });
    pins.interaction.aim(task);
}

fn put(pins: &mut WorldPins, ground: &Ground, at: [f32; 3], cx: &mut Context<WorldPins>) -> bool {
    let game = &pins.game;
    let live = game.live.read(cx);
    if live.ground(cx).as_ref() != Some(ground) {
        return false;
    }
    let Some(units) = Coordinates::resolve(&ground.frame, ground.places, game.camera.read(cx).fit()) else { return false };
    // This answer can arrive seconds after the request, or after the camera is lost. Check the current one, not the last mark tick.
    let Some(camera) = game.in_game.read(cx).scene().and_then(|scene| scene.camera()) else { return false };
    let distance = (0..3).map(|i| (at[i] - camera.at[i]).powi(2)).sum::<f32>().sqrt();
    if !distance.is_finite() || distance > units.span(FARTHEST) {
        return false;
    }
    let position = units.to_map(at);
    match &mut pins.interaction.mode {
        super::Mode::Aiming { draft: Some(draft), .. } => {
            if !live.copy(cx).is_some_and(|map| draft.belongs_to(map)) {
                return false;
            }
            draft.move_to(position);
            true
        }
        super::Mode::Aiming { draft: None, .. } => game.maps.update(cx, |maps, cx| maps.pin_at(ground, position, cx)),
        _ => false,
    }
}
