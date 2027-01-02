struct Layer {
    size: vec2f, scale: f32, time: f32,
    pointer: vec2f, wind: vec2f,
    radius: f32, count: u32, opacity: f32, pad: f32,
    accent: vec4f, page: vec4f, ink: vec4f, panel: vec4f,
    numbers: array<vec4f, 4>,
    origin: vec2f, viewport: vec2f,
    clip: vec4f,
}
@group(0) @binding(2) var<uniform> layer: Layer;

fn number(i: u32) -> f32 {
    return layer.numbers[i >> 2u][i & 3u];
}

fn hash(p: vec2f) -> f32 {
    var q = fract(p.xyx * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2f) -> f32 {
    let q = floor(p);
    let f = fract(p);
    let s = f * f * (3. - 2. * f);
    return mix(mix(hash(q), hash(q + vec2f(1., 0.)), s.x), mix(hash(q + vec2f(0., 1.)), hash(q + 1.), s.x), s.y);
}

fn rounded(at: vec2f, size: vec2f, radius: f32) -> f32 {
    let q = abs(at - size * 0.5) - size * 0.5 + radius;
    return length(max(q, vec2f(0.))) + min(max(q.x, q.y), 0.) - radius;
}

fn finite4(v: vec4f) -> vec4f {
    let bits = bitcast<vec4u>(v) & vec4u(0x7fffffffu);
    return select(vec4f(0.), v, bits < vec4u(0x7f800000u));
}

struct Point {
    @builtin(position) position: vec4f,
    @location(0) at: vec2f,
    @location(1) @interpolate(flat) index: u32,
}

@vertex fn vertex(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Point {
    let unit = vec2f(f32(v & 1u), f32(v >> 1u));
    let pixels = round(layer.size * layer.scale);
    let rect = finite4(BOX * layer.scale);
    let origin = round(clamp(rect.xy, -pixels, pixels));
    let extent = round(clamp(rect.zw, vec2f(0.), pixels));
    // Each instance gets an equal share, including overlaps. Whole pixel edges bound raster work too.
    let height = floor(4. * pixels.x * pixels.y / (f32(layer.count) * max(1., extent.x)));
    let pos = origin + unit * vec2f(extent.x, min(height, extent.y));
    let cut = clamp(layer.origin + clamp(pos, vec2f(0.), pixels), layer.clip.xy, layer.clip.zw);
    let clip = cut / layer.viewport * vec2f(2., -2.) + vec2f(-1., 1.);
    return Point(vec4f(clip, 0., 1.), (cut - layer.origin - origin) / layer.scale, i);
}

@fragment fn pixel(p: Point) -> @location(0) vec4f {
    let color = saturate(finite4(paint(p.at, p.index)));
    var alpha = color.a * layer.opacity;
    if layer.radius > 0. {
        let at = (p.position.xy - layer.origin) / layer.scale;
        alpha *= saturate(0.5 - rounded(at, layer.size, layer.radius) * layer.scale);
    }
    return vec4f(color.rgb * alpha, alpha);
}
