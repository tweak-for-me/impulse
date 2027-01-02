const NONE = 0.;

fn wave(at: f32) -> f32 { return .5 - .5 * cos(6.2831853 * at); }

// Its turn, how high it is, how large and how bright.
fn pose(part: Solid, time: f32) -> vec4f {
    let beat = fract(time / part.swing.z + part.swing.w);
    let runs = part.light.w > .5;
    let go = select(pow(wave(beat), part.light.z), beat, runs);
    let light = select(go, sin(3.1415927 * beat), runs);
    return vec4f(part.swing.x * sin(6.2831853 * time / part.swing.y), mix(part.lift.x, part.lift.y, go), mix(part.lift.z, part.lift.w, go),
                 mix(part.light.x, part.light.y, light));
}
fn stock_poses(still: f32) -> array<vec4f, 4> {
    return array(pose(stage.numbers.solids[0], still), pose(stage.numbers.solids[1], still),
                 pose(stage.numbers.solids[2], still), pose(stage.numbers.solids[3], still));
}

fn turned(p: vec3f, by: f32) -> vec3f {
    let c = cos(by);
    let s = sin(by);
    return vec3f(c * p.x - s * p.z, p.y, s * p.x + c * p.z);
}

fn placed(p: vec3f, pose: vec4f) -> vec3f {
    return turned(vec3f(p.x, p.y - pose.y, p.z), pose.x) / pose.z;
}

fn corner_of(d: vec2f) -> f32 { return length(max(d, vec2f(0.))) + min(max(d.x, d.y), 0.); }

fn arrow(a: vec4f, b: vec4f, at: vec3f) -> f32 {
    let x = abs(at.x);
    let k = a.w / a.z;
    let half = b.x * .5;
    let d = vec2f(max((abs(at.y - k * x - half) - half) / sqrt(1. + k * k), x - a.z), abs(at.z) - b.y);
    return max(corner_of(d), (d.x + d.y + b.z) * .7071);
}

fn far_from(i: u32, p: vec3f, pose: vec4f) -> f32 {
    return from_solid(stage.numbers.solids[i], placed(p, pose)) * pose.z;
}

// How far the nearest solid is, and which: a loop over them would have to index what comes with the pixel.
fn stock_distance(p: vec3f, corner: Corner) -> vec2f {
    let solids = &stage.numbers.solids;
    var near = vec2f(1e9, 0.);
    if (*solids)[0].a.x != NONE { near = nearer(near, far_from(0u, p, corner.pose0), 0.); }
    if (*solids)[1].a.x != NONE { near = nearer(near, far_from(1u, p, corner.pose1), 1.); }
    if (*solids)[2].a.x != NONE { near = nearer(near, far_from(2u, p, corner.pose2), 2.); }
    if (*solids)[3].a.x != NONE { near = nearer(near, far_from(3u, p, corner.pose3), 3.); }
    return near;
}

fn nearer(near: vec2f, far: f32, which: f32) -> vec2f { return select(near, vec2f(far, which), far < near.x); }

fn pose_at(corner: Corner, which: f32) -> vec4f {
    var pose = select(corner.pose0, corner.pose1, which > .5);
    pose = select(pose, corner.pose2, which > 1.5);
    pose = select(pose, corner.pose3, which > 2.5);
    return pose;
}

fn arrow_light(n: vec3f) -> f32 { return step(.9, abs(n.z)); }
