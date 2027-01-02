mod atlas;
mod crowd;
mod cues;
mod focus;
mod painter;
mod road;

use client::{
    bindings::Global,
    map::{Place, world::Settings},
};
use gpui_kit::App;
use model::{Body, Projected, Projection};

use super::{
    Drawing, Hints, WorldContext,
    aim::FARTHEST,
    crosshair,
    interaction::{Display, Focus, Interaction},
};
use crate::{
    hotkeys::key_text,
    map::markers::{Detail, LabelAt},
    ui::text::Texts,
};
use crowd::{Aim, ProjectedPin, Spot};
use focus::Target;
pub(super) use painter::Painter;
use painter::{Beside, Shown, pose};

// Maps may place a pin by hand a metre behind a wall.
const SLACK: f32 = 1.;

impl Drawing {
    pub(super) fn show(
        &mut self,
        game: &WorldContext,
        interaction: &Interaction,
        hide: impl FnOnce(Option<&Projection>) -> bool,
        cx: &App,
    ) -> Display {
        let (in_game, layer) = (game.in_game.read(cx), game.layer.read(cx));
        let Some(scene) = in_game.scene() else { return Display::Unavailable };
        if in_game.veiled() {
            return Display::Hidden;
        }
        let live = game.live.read(cx);
        let Some((size, map)) = scene.frame().zip(live.copy(cx)) else { return Display::Unavailable };
        let draft = interaction.draft();
        if draft.is_some_and(|draft| !draft.belongs_to(map)) || layer.is_over() && !layer.peeking() {
            return Display::Unavailable;
        }
        let owner = game.settings.read(cx);
        let mut settings = owner.world();
        let matches = in_game.draws(owner);
        let art = owner.pin_pack().and_then(|p| p.art());
        if !matches {
            settings.solid = settings.solid.map(|_| model::Solid::Chevrons);
        }
        let language = cx.global::<Texts>().revision();
        if self.painter.as_ref().is_none_or(|painter| !painter.serves(size, settings.share(), map, language)) {
            // No visible sprite may refer to a reused atlas slot.
            scene.clear();
            self.painter = Some(Painter::new(size, settings.share(), map, cx));
            self.expanded_pin = None;
            return Display::Hidden;
        }
        let painter = self.painter.as_mut().unwrap();
        painter.images.pin_art(art, false);
        let Some(units) = game.coordinates(map, cx) else { return Display::Unavailable };
        let player = self.tracker.read(cx).on(units.frame);
        // A draft shows its exact place, never a body.
        settings.solid = settings.solid.filter(|_| draft.is_none() && scene.bodies());
        let pins = match player {
            Some(fix) => live.standing(fix, settings, draft.map(|draft| (&draft.place, draft.at)), cx),
            // The ring needs depth, only its distance label needs a player fix.
            None if interaction.aiming() => Vec::new(),
            None => return Display::Unavailable,
        };
        if pins.is_empty() && draft.is_some() {
            return Display::Unavailable;
        }
        let body = settings.solid.map(|solid| Body {
            solid,
            custom: art.filter(|_| matches).and_then(|a| a.body.as_ref()).map(|(_, uniforms)| *uniforms),
            count: pins.iter().filter(|pin| pose(pin, Spot::alone(0), false).stands(&settings)).count(),
            metre: units.span(1.),
            share: settings.share() * settings.design.map_or(1., |p| f32::from(p.body_percent) / 100.),
        });
        let mut pins: Vec<_> = pins
            .into_iter()
            .map(|pin| ProjectedPin { at: units.to_camera(pin.at), pin, projected: Projected::default(), visible: false })
            .collect();
        let projection = if draft.is_some() {
            None
        } else {
            let points: Vec<_> = pins.iter().map(|pin| pin.at).collect();
            scene.project(&points, body)
        };
        if hide(projection.as_ref()) {
            scene.clear();
            return Display::Hidden;
        }
        let aims = !interaction.aiming() && layer.in_front() && !layer.is_over() && game.camera.read(cx).found();
        let aim = aims.then(|| crosshair(size));
        let height = painter.images.head(settings.style, Detail::Full)[1];
        let layout = Layout { size, scale: painter.pin_scale, settings, aim, height };
        let (spots, focused) = match projection {
            Some(projection) => layout.arrange(&mut pins, projection, interaction, self.expanded_pin.as_ref()),
            None => ((0..pins.len()).map(Spot::alone).collect(), draft.map(|_| 0)),
        };
        self.expanded_pin = spots.first().filter(|spot| spot.parted).map(|spot| pins[spot.pin].pin.place.clone());
        let focus = focused.map(|i| {
            let pin = &pins[i].pin;
            let face = painter.face(pin, live, cx);
            let hints = Hints::new(pin, draft.map(|draft| (draft, units.frame)), interaction.aiming(), game, face, cx);
            Focus { place: pin.place.clone(), at: pin.at, hints }
        });
        let beside = focus.as_ref().filter(|_| !interaction.aiming() && interaction.wheel().is_none()).and_then(|focus| {
            let text = |global| game.layer.read(cx).key(global).map(|key| key_text(Some(key)));
            match &focus.hints {
                hints if hints.moved.is_some() => Some(Beside::Road(road::keys(text))),
                hints if game.uses_wheel(cx) => text(Global::PinWheel).filter(|_| !hints.can.is_empty()).map(Beside::Hold),
                hints => hints.keys.hold().filter(|_| settings.hold).map(Beside::Hold),
            }
        });
        let shown: Vec<_> = spots
            .into_iter()
            .map(|spot| {
                let (pin, anchor) = (&pins[spot.pin].pin, &pins[spot.place]);
                let aimed = Some(spot.pin) == focused;
                let fades = settings.fades() && !aimed && !pin.tracked() && !pin.level;
                let slack = if fades { units.span(SLACK) } else { 0. };
                Shown { pin, at: anchor.at, aimed, slack, spot, stands: anchor.projected.body.is_some() }
            })
            .collect();
        let marks = painter.marks(&shown, live, settings, beside, cx);
        if let Some(bgra) = painter.atlas.fresh() {
            scene.atlas(painter.atlas.size, bgra);
        }
        scene.dim(f32::from(settings.behind_walls) / 100.);
        scene.show(marks, body);
        let ring = game.ring(size, cx).filter(|_| interaction.aiming()).and_then(|at| {
            let distance = player.map(|fix| [units.to_camera(fix.position), units.ground]);
            painter.aim(at, distance, units.span(FARTHEST))
        });
        scene.aim(ring);
        Display::Visible(focus)
    }
}

struct Layout {
    size: (u32, u32),
    scale: f32,
    settings: Settings,
    aim: Option<[u32; 2]>,
    height: f32,
}

impl Layout {
    fn arrange(
        &self,
        pins: &mut [ProjectedPin],
        projection: Projection,
        interaction: &Interaction,
        expanded: Option<&Place>,
    ) -> (Vec<Spot>, Option<usize>) {
        let Projection { camera, focal, points } = projection;
        let within = |[x, y]: [f32; 2]| (0. ..self.size.0 as f32).contains(&x) && (0. ..self.size.1 as f32).contains(&y);
        for (i, (pin, mut point)) in pins.iter_mut().zip(points).enumerate() {
            if !pose(&pin.pin, Spot::alone(i), false).stands(&self.settings) {
                point.body = None;
            }
            pin.visible = point.pixel.is_some_and(within) || point.body.is_some_and(|body| within(body.head));
            pin.projected = point;
        }
        let index = |place: &Place| pins.iter().position(|pin| pin.pin.place == *place);
        let held = interaction.focused().and_then(index);
        let wheel = interaction.wheel().is_some();
        let aim = self.aim.map(|at| Aim {
            at: at.map(|v| v as f32),
            column: LabelAt::of(self.settings.style) == LabelAt::Beside,
            held: if wheel { held } else { expanded.and_then(index) },
            stays: wheel,
        });
        let spots = crowd::arrange(pins, camera.at, focal, self.scale, self.settings.grouping, aim);
        let focus = if wheel {
            held
        } else {
            self.aim.and_then(|aim| {
                let targets = spots.iter().flat_map(|spot| {
                    targets(spot, pins[spot.place].projected, self.height, self.scale, held == Some(spot.pin))
                        .map(|target| (spot.pin, target))
                });
                focus::closest(targets, aim, self.size.1, focal)
            })
        };
        (spots, focus)
    }
}

/// Split pins each own their flat marker, but only the anchor owns the body.
fn targets(spot: &Spot, Projected { pixel, body }: Projected, height: f32, scale: f32, held: bool) -> impl Iterator<Item = Target> + use<> {
    let [along, down] = spot.shift.map(|by| by * scale);
    let flat = body.map(|body| body.head).or(pixel);
    let flat = flat.map(|[x, y]| Target { at: [x + along, y + down], head: height * scale, half: 0., held });
    let body = pixel.zip(body).filter(|_| spot.place == spot.pin);
    flat.into_iter().chain(body.map(|(at, body)| Target { at, head: body.tall, half: body.half, held }))
}

#[test]
fn each_flag_of_a_column_is_aimed_at_separately_and_only_the_first_owns_the_body() {
    let spot = |pin, up| Spot { shift: [0., up], place: 0, parted: true, ..Spot::alone(pin) };
    let body = model::ProjectedBody { head: [520., 566.], tall: 100., half: 27. };
    let point = Projected { pixel: Some([500., 666.]), body: Some(body) };
    let spots = [spot(0, 0.), spot(1, -46.)];
    let pick = |aim| {
        let all = spots.iter().flat_map(|spot| targets(spot, point, 24.5, 1., false).map(|target| (spot.pin, target)));
        focus::closest(all, aim, 1080, 1000.)
    };
    assert_eq!([[520, 541], [520, 497], [500, 620], [500, 700]].map(pick), [Some(0), Some(1), Some(0), None]);
}
