// A zero pixel budget selects stock solids until a replacement shader is ready.
fn custom() -> bool { return stage.numbers.look.y > 0.; }

var<private> flags: u32;
var<private> paint_colour: vec3f;

// Only the chevrons can be pending. Do not compile the medal, its texture filter and the beacon into every body.
fn from_solid(solid: Solid, at: vec3f) -> f32 { return arrow(solid.a, solid.b, at); }

fn tracked() -> bool { return (flags & 8u) != 0u; }
fn aimed() -> bool { return (flags & 16u) != 0u; }
fn ink() -> vec3f { return paint_colour; }
fn number(i: u32) -> f32 { return stage.numbers.values[min(i / 4u, 3u)][i % 4u]; }

fn prepare(still: f32, bits: u32) -> array<vec4f, 4> {
    if !custom() { return stock_poses(still); }
    return array(vec4f(still, f32(bits), 0., 0.), vec4f(), vec4f(), vec4f());
}

fn begin(corner: Corner) {
    if !custom() { return; }
    flags = u32(corner.pose0.y);
    paint_colour = corner.colour.rgb;
}

fn finite(x: f32) -> bool { return (bitcast<u32>(x) & 0x7f800000u) != 0x7f800000u; }

fn nearest(p: vec3f, corner: Corner) -> vec2f {
    if !custom() { return stock_distance(p, corner); }
    let d = body(p, corner.pose0.x);
    return vec2f(select(64., clamp(d, -64., 64.), finite(d)), 0.);
}

fn surface(corner: Corner, p: vec3f, n: vec3f, way: vec3f, wide: f32, which: f32) -> vec4f {
    if !custom() {
        let pose = pose_at(corner, which);
        let glow = arrow_light(turned(n, pose.x)) * pose.w;
        return vec4f(shade(corner, p, n, way, corner.colour.rgb, pose.w, glow), 1.);
    }
    var paint = tint(p, corner.pose0.x);
    if !(finite(paint.r) && finite(paint.g) && finite(paint.b) && finite(paint.a)) { paint = vec4f(ink(), .4); }
    let colour = clamp(paint.rgb, vec3f(0.), vec3f(1.));
    let burn = clamp(paint.a, 0., 2.);
    let lamp = shade(corner, p, n, way, colour, burn, burn);
    let light = .3 + .7 * max(dot(n, normalize(vec3f(-.5, .75, .4))), 0.);
    return vec4f(lamp + colour * light * (1. - min(burn, 1.)), 1.);
}
