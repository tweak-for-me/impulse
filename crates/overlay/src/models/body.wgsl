// What stands in the world at a pin, for `overlay-shader`: solids traced in the pixels of one rectangle, no mesh and no depth buffer. In
// its own units: 0 is the place it stands on, y goes up and z to the viewer.
const SOLIDS = 4u;
// Half the side of its glow.
const GLOW = .8;
// Seconds: they would all move as one.
const APART = 7.;

// As in `solid.rs`.
struct Solid {
    // Its kind, then what the kind takes.
    a: vec4f,
    b: vec4f,
    c: vec4f,
    // How far it turns, the seconds of it and of its beat, how much of the first beat is over.
    swing: vec4f,
    // From and to: how high it is and how large.
    lift: vec4f,
    // From and to, how sharp the top of the wave is, and 1 for a beat that starts over: there it is how much of the solid shows.
    light: vec4f,
}

struct Numbers {
    solids: array<Solid, SOLIDS>,
    // Half its sides and how high it is, then where it burns and how much.
    bounds: vec4f,
    // The first is how high its beam goes.
    look: vec4f,
    values: array<vec4f, 4>,
}

// In the last byte of a mark's own, as in `mod.rs`: which part of the pin this is, and whether it is dim and still.
const PART = 3u;
const RING = 1u;
const BEAM = 2u;
const QUIET = 4u;
// How much of a quiet one shows: dim alone, black glass still catches the eye.
const FAINT = .35;

// Its light, from above.
const SKY = vec3f(.62, .74, .82);

struct Corner {
    @builtin(position) position: vec4f,
    // On the way through the pixel in the body's units, or a place in the plane of what is flat.
    @location(0) way: vec3f,
    @location(1) @interpolate(flat) eye: vec4f,
    @location(2) @interpolate(flat) colour: vec4f,
    @location(3) @interpolate(flat) icon: vec4f,
    // 1 for a quiet one, and its light.
    @location(4) @interpolate(flat) state: vec2f,
    @location(5) @interpolate(flat) pose0: vec4f,
    @location(6) @interpolate(flat) pose1: vec4f,
    @location(7) @interpolate(flat) pose2: vec4f,
    @location(8) @interpolate(flat) pose3: vec4f,
    // From the middle of its glow, which ends at 1.
    @location(9) glow: vec2f,
    @location(10) @interpolate(flat) part: u32,
}

@vertex
fn vertex(mark: Mark, @builtin(vertex_index) id: u32) -> Corner {
    let at = mark.at;
    let corner = vec2f(f32(id & 1u), f32(id >> 1u));
    let size = at.w;
    let up = stage.upward.xyz;
    // Its face is to the viewer, its axis to the sky.
    let back = -at.xyz + 1e-4 * size * stage.up.xyz;
    let front = normalize(back - dot(back, up) * up);
    var side = cross(up, front);
    side = select(side, -side, dot(side, stage.right.xyz) < 0.);
    let bits = u32(round(mark.own.w * 255.));
    let quiet = (bits & QUIET) != 0u;
    let apart = dot(mark.place.xyz, vec3f(.37, .73, .51)) / APART;
    let time = stage.frame.z + (apart - floor(apart)) * APART;

    var made: Corner;
    made.part = bits & PART;
    made.colour = vec4f(mark.own.rgb, 1.);
    made.icon = mark.sprite;
    made.state = vec2f(select(0., 1., quiet), mark.place.w * select(1., FAINT, quiet));
    if made.part == RING {
        let flat_ = (corner * 2. - 1.) * 1.2;
        made.position = clip(at.xyz + (side * flat_.x + front * flat_.y + up * .05) * size);
        made.way = vec3f(flat_, time);
        return made;
    }
    let tall = 1. / length(stage.up.xyz);
    if made.part == BEAM {
        let axis = at.xyz + up * mix(stage.numbers.bounds.z, stage.numbers.look.x, corner.y) * size;
        let across = normalize(cross(up, axis));
        let wide = max(.12 * size, dot(stage.forward.xyz, axis) * tall * 13. / stage.frame.y);
        made.position = clip(axis + across * (corner.x * 2. - 1.) * wide);
        made.way = vec3f(corner.x * 2. - 1., corner.y, time);
        return made;
    }
    // The part of the screen its box takes.
    var low = vec2f(1e9);
    var high = vec2f(-1e9);
    let bounds = stage.numbers.bounds;
    for (var i = 0u; i < 8u; i++) {
        let far = vec3f(select(-bounds.x, bounds.x, (i & 1u) != 0u), select(0., bounds.y, (i & 2u) != 0u), select(-bounds.x, bounds.x, (i & 4u) != 0u));
        let seen = clip(at.xyz + (side * far.x + up * far.y + front * far.z) * size);
        let place = seen.xy / max(seen.w, 1e-6);
        low = min(low, place);
        high = max(high, place);
    }
    let burns = clip(at.xyz + up * bounds.z * size);
    let middle = burns.xy / max(burns.w, 1e-6);
    let glow = GLOW * size * vec2f(length(stage.right.xyz), length(stage.up.xyz)) / max(burns.w, 1e-6);
    if bounds.w > 0. && !quiet {
        low = min(low, middle - glow);
        high = max(high, middle + glow);
    }
    let more = 3. / stage.frame.xy;
    var place = mix(low - more, high + more, corner);
    if custom() {
        // Projected corners behind the eye cannot grow the rectangle past its share.
        let centre = clip(at.xyz + up * bounds.y * .5 * size);
        let anchor = centre.xy / max(centre.w, 1e-6);
        let limit = stage.numbers.look.y / stage.frame.xy;
        place = clamp(place, anchor - limit, anchor + limit);
    }
    made.position = vec4f(place, 0., 1.);
    made.glow = (place - middle) / glow;
    let right = stage.right.xyz;
    let above = stage.up.xyz;
    let way = stage.forward.xyz + place.x * right / dot(right, right) + place.y * above / dot(above, above);
    made.way = vec3f(dot(way, side), dot(way, up), dot(way, front));
    // What a pixel takes, one deep.
    made.eye = vec4f(-vec3f(dot(at.xyz, side), dot(at.xyz, up), dot(at.xyz, front)) / size, 2. * tall / stage.frame.y);
    // A quiet one stands still.
    let still = select(time, .4, quiet);
    let poses = prepare(still, bits);
    made.pose0 = poses[0];
    made.pose1 = poses[1];
    made.pose2 = poses[2];
    made.pose3 = poses[3];
    return made;
}

fn trace(corner: Corner) -> vec4f {
    begin(corner);
    let long = length(corner.way);
    let way = corner.way / long;
    let eye = corner.eye.xyz;
    // Half of what a pixel takes, one far.
    let px = corner.eye.w * .5 * long;
    let bounds = stage.numbers.bounds;
    let one = (vec3f(-bounds.x, 0., -bounds.x) - eye) / way;
    let two = (bounds.xyx - eye) / way;
    let first = min(one, two);
    let last = max(one, two);
    let end = min(min(last.x, last.y), last.z);
    var t = max(max(first.x, first.y), max(first.z, 0.));
    var best = 1e3;
    var at = t;
    var which = 0.;
    for (var i = 0u; i < select(40u, 16u, custom()); i++) {
        if !(t < end) { break; }
        let near = nearest(eye + way * t, corner);
        let wide = max(px * t, 1e-6);
        if near.x < best * wide {
            best = near.x / wide;
            at = t;
            which = near.y;
        }
        if near.x < wide * .1 { break; }
        t += near.x;
    }
    let cover = 1. - smoothstep(0., 1.4, best);
    if cover < .01 { return vec4f(0.); }

    let p = eye + way * at;
    let wide = px * at;
    let h = vec2f(1., -1.) * max(wide, .0004);
    // One call site: inlining the distance four times can exhaust the compiler's deadline.
    let offsets = array(h.xyy, h.yyx, h.yxy, h.xxx);
    var slope = vec3f(0.);
    for (var i = 0u; i < 4u; i++) {
        let offset = offsets[i];
        slope += offset * nearest(p + offset, corner).x;
    }
    let n = select(-way, normalize(slope), dot(slope, slope) > 1e-20);
    return surface(corner, p, n, way, wide, which) * cover;
}

fn shade(corner: Corner, p: vec3f, n: vec3f, way: vec3f, colour: vec3f, power: f32, glow: f32) -> vec3f {
    let loud = 1. - corner.state.x;
    let facing = clamp(dot(n, -way), 0., 1.);
    // Black glass: the sky, a soft lamp above and a rim of its own colour.
    let lamp_at = normalize(vec3f(-.5, .75, .4));
    let key = max(dot(n, lamp_at), 0.);
    let back = reflect(way, n);
    let lamp = smoothstep(.5, .8, dot(back, lamp_at));
    let fresnel = .06 + .94 * pow(1. - facing, 4.);
    let around = mix(vec3f(.03), SKY, smoothstep(-.25, .8, back.y)) + lamp * .75;
    var glass = vec3f(.03, .034, .036) * (.6 + 1.2 * key) + around * mix(.12, .8, fresnel) + colour * .32 * pow(1. - facing, 2.5) * loud;
    // What burns inside shines on the glass around it.
    let off = p - vec3f(0., stage.numbers.bounds.z, 0.);
    glass += colour * .5 * exp(-dot(off, off) * 14.) * loud * min(power, 1.4);
    let bright = mix(colour, vec3f(1.), .1 + .3 * facing * facing) * (.55 + .5 * min(max(power, glow), 1.6));
    let light = mix(colour * .55 + .1, bright, loud);
    return mix(glass, light, min(glow, 1.));
}

fn line(far: f32, at: f32, half: f32, px: f32) -> f32 { return 1. - smoothstep(half - px * .5, half + px, abs(far - at)); }

// On a plane a hand over the ground: four arcs that turn, and a wave that leaves them.
fn ring(corner: Corner, px: f32) -> vec4f {
    let far = length(corner.way.xy);
    let time = corner.way.z;
    let cut = abs(fract(atan2(corner.way.y, corner.way.x) / 6.2831853 * 4. + time * .12) - .5) * 2.;
    let gap = 1. - smoothstep(.8, .8 + 4. * px / max(far, .1), cut);
    let go = fract(time / 2.2);
    let much = line(far, .5, .017, px) * gap + line(far, .5 + .6 * go, .006, px) * (1. - go) * .7;
    return vec4f(corner.colour.rgb * much * 1.05, much * .8);
}

fn beam(corner: Corner) -> vec4f {
    let x = abs(corner.way.x);
    let y = corner.way.y;
    let core = exp(-x * x * 45.);
    let along = smoothstep(0., .04, y) * (1. - y * y) * (.85 + .15 * sin(y * 22. - corner.way.z * 3.));
    let much = (core + exp(-x * x * 7.) * .3) * (1. - x) * along;
    return vec4f(mix(corner.colour.rgb, vec3f(1.), core * .35) * much, much * .7);
}

fn halo(corner: Corner) -> vec4f {
    let far = length(corner.glow);
    let much = exp(-far * far * 9.) * .3 * (1. - smoothstep(.7, 1., far)) * stage.numbers.bounds.w * (1. - corner.state.x);
    return vec4f(corner.colour.rgb * much, much * .15);
}

@fragment
fn pixel(corner: Corner) -> @location(0) vec4f {
    // Asked before anything forks.
    let px = fwidth(length(corner.way.xy));
    var colour: vec4f;
    if corner.part == RING { colour = ring(corner, px); }
    else if corner.part == BEAM { colour = beam(corner); }
    else {
        let front = trace(corner);
        colour = front + halo(corner) * (1. - front.a);
    }
    return seen(colour, corner.state.y);
}
