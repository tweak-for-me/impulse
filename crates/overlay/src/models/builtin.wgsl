fn custom() -> bool { return false; }
fn begin(corner: Corner) {}
fn prepare(still: f32, bits: u32) -> array<vec4f, 4> { return stock_poses(still); }
fn nearest(p: vec3f, corner: Corner) -> vec2f { return stock_distance(p, corner); }

const ROUND = 1.;
const SPIKE = 2.;

// How far a solid is, in its own units.
fn from_solid(solid: Solid, at: vec3f) -> f32 {
    let a = solid.a;
    let b = solid.b;
    if a.x == ROUND {
        let p = select(at, at.xzy, a.y > .5);
        let r = length(p.xy);
        let z = abs(p.z);
        let d = vec2f(select(r - a.z, max(r - a.z, b.y - r), b.y > 0.), z - a.w);
        let far = max(corner_of(d), (d.x + d.y + b.x) * .7071);
        // The dish.
        if b.z > 0. { return max(far, -corner_of(vec2f(r - b.z, a.w - b.w - z))); }
        return far;
    }
    if a.x == SPIKE {
        let q = abs(at.xz);
        let wide = normalize(a.yz);
        let deep = normalize(a.yw);
        return max(max(wide.x * q.x - wide.y * at.y, deep.x * q.y - deep.y * at.y), at.y - a.y);
    }
    return arrow(a, b, at);
}

fn band(at: f32, low: f32, high: f32, px: f32) -> f32 {
    return smoothstep(low - px, low + px, at) * (1. - smoothstep(high - px, high + px, at));
}

// How lit a solid's surface is there: `n` in its own axes.
fn lit(solid: Solid, at: vec3f, n: vec3f, px: f32) -> f32 {
    let a = solid.a;
    let b = solid.b;
    let c = solid.c;
    if a.x == ROUND {
        if b.y > 0. { return 1.; }
        let lies = a.y > .5;
        let r = length(select(at.xy, at.xz, lies));
        return band(r, c.x, c.y, px) * step(.8, abs(select(n.z, n.y, lies)));
    }
    if a.x == SPIKE {
        let edge = a.zw * at.y / a.y - abs(at.xz);
        let line = max(.55 * px, .0075);
        let near = min(edge.x, edge.y);
        let side = min(max(edge.x, edge.y), max(a.y - at.y, 0.));
        return 1. - smoothstep(line - .5 * px, line + px, select(side, near, n.y > .5));
    }
    return arrow_light(n);
}

// A tent over what the pixel takes: the atlas has no smaller copies of its pictures.
fn icon(uv: vec2f, part: vec4f, texels: f32) -> vec4f {
    let size = vec2f(textureDimensions(picture));
    // Whole texels, but for what the division lost.
    let low = round(part.xy * size);
    let high = low + round(part.zw * size);
    let at = mix(low, high, uv) - .5;
    let wide = clamp(texels, 1., 6.);
    let from_ = vec2i(ceil(at - wide));
    let to = vec2i(floor(at + wide));
    var sum = vec4f(0.);
    var all_ = 0.;
    for (var y = from_.y; y <= to.y; y++) {
        for (var x = from_.x; x <= to.x; x++) {
            let place = vec2f(f32(x), f32(y));
            let much = max(1. - abs(place - at) / wide, vec2f(0.));
            let share = much.x * much.y;
            all_ += share;
            if all(place >= low) && all(place < high) { sum += textureLoad(picture, vec2i(x, y), 0) * share; }
        }
    }
    return sum / max(all_, 1e-4);
}

fn surface(corner: Corner, p: vec3f, n: vec3f, way: vec3f, wide: f32, which: f32) -> vec4f {
    let solid = stage.numbers.solids[u32(which)];
    var pose = pose_at(corner, which);
    var there = 1.;
    if solid.light.w > .5 {
        there = min(pose.w, 1.);
        pose.w = max(pose.w, 1.);
    }
    let q = placed(p, pose);
    let m = turned(n, pose.x);
    let glow = clamp(lit(solid, q, m, wide / max(dot(n, -way), .2)) * pose.w, 0., 2.);
    var face = vec4f(0.);
    if solid.c.w > 0. && abs(m.z) > .8 {
        let uv = vec2f(q.x * sign(q.z), -q.y) / solid.c.w * .5 + .5;
        if all(uv > vec2f(0.)) && all(uv < vec2f(1.)) {
            let texels = f32(textureDimensions(picture).x) * corner.icon.z * wide / solid.c.w;
            face = icon(uv, corner.icon, texels);
        }
    }

    let seen = shade(corner, p, n, way, corner.colour.rgb, pose.w, glow);
    return vec4f(seen * (1. - face.a) + face.rgb * mix(.6, 1., 1. - corner.state.x), 1.) * there;
}
