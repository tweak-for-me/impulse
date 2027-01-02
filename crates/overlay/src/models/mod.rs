//! What may stand in the game's world, in numbers: a unit is about a metre, and 0 the place it stands on. How they look is `body.wgsl`.

mod solid;

use std::f32::consts::TAU;

use model::{Body, Stand};
use overlay_sdk::{Shader, Shape};

use self::solid::{Arrow, Look, Motion, Round, SOLIDS, Solid, Spike, shape};

pub const SHADER: Shader = Shader::built(include_bytes!(concat!(env!("OUT_DIR"), "/body.shader")));

/// Metres in a unit.
const LIFE: f32 = 0.95;
/// Of the picture's height, up close.
const MOST: f32 = 0.27;

/// The last of a mark's own bytes, as the shader reads it: its part, and whether it is dim and still.
const BODY: u8 = 0;
const RING: u8 = 1;
const BEAM: u8 = 2;
const QUIET: u8 = 4;
const TRACKED: u8 = 8;
const AIMED: u8 = 16;

/// The marks that make up the one of a pin, back to front.
pub fn parts(stand: Stand) -> impl Iterator<Item = overlay_sdk::Stand> {
    use overlay_sdk::Stand as Stood;
    let (last, target) = match stand {
        Stand::Flat => (Stood::Flat, None),
        Stand::Over => (Stood::Over, None),
        Stand::Body { colour: [red, green, blue], quiet, target, aimed } => {
            let part = |part| Stood::Body([red, green, blue, part]);
            let flags = (u8::from(quiet) * QUIET) | (u8::from(target) * TRACKED) | (u8::from(aimed) * AIMED);
            (part(BODY | flags), target.then(|| [RING, BEAM].map(part)))
        }
    };
    target.into_iter().flatten().chain([last])
}

/// Then how far it comes from its axis to each side, in the shape's units.
pub fn model(Body { solid, custom, metre, share, count }: Body, height: u32) -> (Shape, f32) {
    if let Some(uniforms) = custom {
        let [half, top] = uniforms.size;
        let core = top * 0.6;
        let mut shape =
            Shape { top, middle: core, life: LIFE * metre * share, least: 0.045 * share, most: MOST * share, ..Shape::default() };
        shape.numbers[96..101].copy_from_slice(&[half, top, core, 0.7, 6.]);
        shape.numbers[104..120].copy_from_slice(&uniforms.numbers);
        limit(&mut shape, count);
        let pixels = shape.numbers[101] / (1.2 + 2. * half / top);
        shape.most = shape.most.min(pixels / height.max(1) as f32);
        return (shape, half);
    }
    // It would be lost in the distance without more.
    let (solids, least, look) = match solid {
        model::Solid::Medal => (medal(), 0.045, Look { core: 0.88, glow: 1., beam: 6., ..Look::default() }),
        model::Solid::Beacon => (beacon(), 0.09, Look { core: 0.62, glow: 0.45, beam: 6., ..Look::default() }),
        model::Solid::Chevrons => (chevrons(), 0.045, Look { core: 0.72, glow: 1., beam: 6., ..Look::default() }),
    };
    shape(solids, Look { life: LIFE * metre * share, least: least * share, most: MOST * share, ..look })
}

/// Keep the sum of all custom rectangles within 512 squared pixels, even looking straight down.
pub fn limit(shape: &mut Shape, bodies: usize) {
    shape.numbers[101] = (512. / (bodies.max(1) as f32).sqrt()).floor();
}

/// A coin with the icon on both faces, over a spike.
fn medal() -> [Solid; SOLIDS] {
    let coin = Round { radius: 0.335, half: 0.05, cut: 0.02, dish: [0.25, 0.016], band: [0.262, 0.285], icon: 0.165, ..Round::default() };
    let turn = Motion { swing: [0.22, 6.98], ..Motion::default() };
    let coin = Solid { form: coin.into(), motion: Motion { beat: [2.6, 0.], height: [0.88, 0.895], ..turn } };
    let spike = Solid { form: Spike { half: [0.105, 0.05], tall: 0.46 }.into(), motion: Motion { height: [0.04; 2], ..turn } };
    [coin, spike, Solid::default(), Solid::default()]
}

/// Rings that rise out of nothing one after another: a pin may hang in the air.
fn beacon() -> [Solid; SOLIDS] {
    let ring = Round { lies: true, radius: 0.19, half: 0.012, hole: 0.168, ..Round::default() };
    [0., 0.25, 0.5, 0.75].map(|late| {
        let motion = Motion { beat: [4., late], height: [0.02, 1.25], size: [1., 0.4], light: [0., 1.5], anew: 1., ..Motion::default() };
        Solid { form: ring.into(), motion }
    })
}

/// Three that point down, lit from the highest on.
fn chevrons() -> [Solid; SOLIDS] {
    let [low, middle, high] = [0., 1., 2.].map(|step| {
        let (half, tip) = (0.2 + 0.045 * step, 0.3 * (step + 1.));
        let motion = Motion {
            swing: [0.28, TAU / 0.8],
            beat: [1.5, (2. - step) * 0.2],
            height: [tip, tip - 0.045],
            light: [0.5, 1.3],
            sharp: 2.,
            ..Motion::default()
        };
        Solid { form: Arrow { half, rise: 0.62 * half, thick: 0.1, deep: 0.0375, cut: 0.017 }.into(), motion }
    });
    [low, middle, high, Solid::default()]
}

#[cfg(test)]
mod tests {
    use model::Solid::*;
    use overlay_sdk::Stand as Stood;

    use super::*;

    #[test]
    fn the_body_guide_compiles_for_every_driver() {
        let guide = include_str!("../../../../plugins/SHADERS.md").split_once("## Bodies and marks").unwrap().1;
        let source = guide.split_once("```wgsl\n").unwrap().1.split_once("```").unwrap().0;
        overlay_shader::safe::marks(source, crate::BODY_HOST).unwrap();
    }

    #[test]
    fn hostile_distances_and_loops_still_compile_for_every_driver() {
        overlay_shader::compile(concat!(include_str!("body.wgsl"), include_str!("solid.wgsl"), include_str!("builtin.wgsl"))).unwrap();
        for expr in [
            "loop { continue; } return 0.;",
            "var a: array<f32, 8>; a[u32(number(1))] = at.x; return a[u32(time)];",
            "return sqrt(-abs(at.x));",
            "return length(at) - 1e30;",
        ] {
            let text = format!("fn body(at: vec3f, time: f32) -> f32 {{ {expr} }}");
            let shader = overlay_shader::safe::marks(&text, crate::BODY_HOST).unwrap_or_else(|e| panic!("{expr}: {e}"));
            assert!(shader.bytes().len() < 1 << 20);
        }
    }

    #[test]
    fn a_crowd_cannot_spend_more_pixels_than_one_close_mark() {
        let mut shape = Shape::default();
        for count in 1..=1024 {
            limit(&mut shape, count);
            assert!(shape.numbers[101].powi(2) * count as f32 <= 512. * 512.);
        }
        assert_eq!(shape.numbers[101], 16.);
    }

    #[test]
    fn a_target_has_a_ring_and_a_beam_below_its_body() {
        let parts = |stand| parts(stand).collect::<Vec<_>>();
        let body = |quiet, target| Stand::Body { colour: [1, 2, 3], quiet, target, aimed: false };
        assert_eq!(parts(body(false, true)), [RING, BEAM, BODY | TRACKED].map(|part| Stood::Body([1, 2, 3, part])));
        assert_eq!(parts(body(true, false)), [Stood::Body([1, 2, 3, QUIET])]);
        assert_eq!([Stand::Flat, Stand::Over].map(parts), [[Stood::Flat], [Stood::Over]]);
    }

    #[test]
    fn a_solid_is_life_size_in_any_units_and_never_lost_nor_all_over_the_picture() {
        for solid in [Medal, Beacon, Chevrons] {
            for metre in [1., 100.] {
                let (shape, _) = model(Body { solid, custom: None, metre, share: 1., count: 1 }, 1080);
                // How high its head is, by the metres that the picture holds from bottom to top.
                let heads = [2., 8., 400.].map(|tall| shape.head([0.; 3], 1, tall * metre)[1] / metre);
                assert!(heads[0] < 0.6 && (1. ..1.3).contains(&heads[1]) && heads[2] > 17., "{solid:?}: {heads:?}");
            }
        }
    }
}
