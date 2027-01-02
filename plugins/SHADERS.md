# Drawing with shaders

A look can add a still picture, moving layers, or both. Keep the text readable against the page color alone. Impulse draws that first, even on a PC without effects.

## A complete example

Put these three files in a folder and open it with **Settings > Plugins > For authors > Watch folder**. Choose **Fireflies** in Appearance. You can change the glow without recompiling.

`manifest.json`

```json
{
  "api": 2,
  "id": "fireflies",
  "name": "Fireflies",
  "version": "1.0.0",
  "locales": ["en"],
  "settings": [
    { "id": "glow", "kind": "number", "label": "glow",
      "min": 0, "max": 1, "step": 0.05, "default": 0.6 }
  ],
  "looks": [{
    "id": "dusk",
    "title": "Fireflies",
    "patch": { "mode": "dark", "stage": "plain", "accent": "#baff76" },
    "layers": [{
      "at": "behind", "shader": "assets/lights.wgsl",
      "count": 48, "numbers": ["glow", 0.4]
    }]
  }]
}
```

`locales/en.ftl`

```ftl
glow = Glow
```

`assets/lights.wgsl`

```wgsl
fn place(i: u32) -> vec4f {
    let seed = f32(i);
    let home = vec2f(hash(vec2f(seed, 1.)), hash(vec2f(seed, 2.)));
    let t = layer.time * number(1) + seed;
    let center = home * layer.size + 18. * vec2f(sin(t), cos(t));
    return vec4f(center - 12., 24., 24.);
}

fn paint(at: vec2f, i: u32) -> vec4f {
    let d = length(at - 12.);
    let glow = exp2(-0.65 * d) * (1. - smoothstep(9., 12., d));
    return vec4f(layer.accent.rgb, glow * number(0));
}
```

## Where a layer goes

- `behind`: above the stage, below the page. `over`: on top of the page, below dialogs. Keep this one faint and clear of text.
- `button`, `panel`, `callout`, `dialog`: on each matching face, after its fill and before its contents. These are the same faces that take snow caps, not every clickable item.
- Layers at the same place draw in manifest order. A look takes up to 8. Use `count` from 1 to 1024 on the page, 1 to 64 per face.
- `numbers`: up to 16 finite numbers or IDs of this plugin's number or switch settings. A switch supplies 1 or 0. Edits take effect live.
- `background` on the look names a PNG, JPEG or WebP under `assets/`. It selects the image stage. The picture is centered and scaled to cover. Use `blur` and `dim` in `patch`, not a local `media` path. The image stays when motion is off.
- `picture` is different: a 16:10 screenshot under `assets/` for the listing. A miniature never runs the shader. See the [author guide](README.md) for publishing.

## What the functions see

All distances are logical pixels. The origin is the top left, positive y points down. A surface layer starts again at the corner of each face.

`fn paint(at: vec2f, i: u32) -> vec4f` runs per pixel. `at` is relative to **this box**, `i` is its zero-based index. Return straight sRGB red, green, blue and alpha, each 0 to 1. Impulse replaces nonfinite channels with zero, clamps, applies opacity and rounded clipping, then premultiplies. Do not multiply by alpha yourself.

With `count` omitted or 1 the box covers the whole layer. Above 1, also write `fn place(i: u32) -> vec4f`. Return left, top, width, height. Edges snap to device pixels. Oversized boxes are clipped; each gets at most `4 * layer area / count` pixels, trimming height if needed. Keep boxes small: even transparent pixels cost time.

| Input | Meaning |
| --- | --- |
| `layer.size` | `vec2f` width and height of the layer, not of one box |
| `layer.scale`, `layer.radius` | `f32` device pixels per logical pixel and corner radius (0 on the page) |
| `layer.count` | `u32` number of boxes |
| `layer.time` | `f32` seconds on the shared effects clock, wrapping after four hours |
| `layer.pointer`, `layer.wind` | `vec2f` smoothed pointer relative to the layer and a decaying push from its motion |
| `layer.accent`, `layer.page`, `layer.ink`, `layer.panel` | `vec4f` straight sRGB theme colors |
| `number(i: u32)` | `f32` parameter 0 to 15, unused slots zero |
| `hash(p: vec2f)`, `noise(p: vec2f)` | `f32` repeatable hash and smooth value noise, 0 to 1 |
| `rounded(at: vec2f, size: vec2f, radius: f32)` | `f32` distance to a rounded box, negative inside |

## Motion and limits

Full moves up to 75 frames per second. Reduced holds the scene still. None omits the layers. Motion also stops while the window is inactive or held for a game. Only hardware D3D11 draws these layers. Check all three settings, small text, dialogs and a busy page. Avoid flashes.

Write only WGSL functions, at most 64 KiB of UTF-8 per `.wgsl` file. No attributes, global declarations, bindings, entry points, textures, derivatives or recursion. You cannot sample the page. Prefer simple math to loops. All loops in one invocation share 1024 steps, including calls and nested loops. Larger bodies spend more per turn. Exhaustion breaks the loop. Dynamic indices are bounded; arrays may use 256 bytes each and local variables 1024 bytes per function. Expanded code and call depth are limited too.

Impulse compiles at inspection, including drafts, with a three-second limit per program. A package can use 24 distinct programs; one file used both with and without `place` counts twice. A failure names the file and line. Ship source only. Impulse checks the approved files again before using or rebuilding its local cache.

## Bodies and marks

A pin style is data. No module, permissions, driver files or compiled code. Put these three files in a folder:

`manifest.json`

```json
{
  "api": 2, "id": "pebble", "name": "Pebble", "version": "1.0.0", "locales": ["en"],
  "styles": [{
    "id": "stone", "title": "River stone",
    "body": { "shader": "assets/stone.wgsl", "size": [0.42, 0.86], "numbers": [0.38] },
    "marks": { "normal": "assets/stone.svg" }
  }]
}
```

`assets/stone.wgsl`

```wgsl
fn body(at: vec3f, time: f32) -> f32 {
    return length(at - vec3f(0., .4, 0.)) - number(0u);
}

fn tint(at: vec3f, time: f32) -> vec4f {
    let band = 1. - smoothstep(.025, .04, abs(at.y - .46));
    return vec4f(mix(vec3f(.3, .34, .39), ink(), band), band);
}
```

`assets/stone.svg`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 -32 32 32" data-icon="-8 -24 16">
  <circle cy="-16" r="14" fill="{fill}" stroke="{rim}" stroke-width="2"/>
</svg>
```

`size` is half-width (0.05 to 1) and height (0.25 to 2). The same half-width applies in depth. One unit is about a metre. The origin is the foot, +y is up, +z faces the viewer. `body` returns signed distance, positive outside. Overestimating a distance can skip a thin surface. `time` is seconds, held still for quiet pins. Optional `tint` gives sRGB and burn (0 for a matte surface, 1 for light, up to 2 for a hot core). The app keeps the lighting, glow, target ring, beam and fading.

`ink()` is the pin's `vec3f` colour. `tracked()` and `aimed()` are independent booleans. `number(i: u32)` reads up to 16 constants or ids of your number or switch settings (off 0, on 1). Edits apply live. Unused slots are zero.

Only functions, up to 64 KB of WGSL. No textures, derivatives, discard, globals or entry points. Keep the function short: 256 IR units after expanding calls. Loops share 32 credits per pixel, one per eight units per turn rounded up. The host takes at most 16 steps and four normal samples, then one tint. It clips the surface to your box. All custom body rectangles together get at most 512 x 512 pixels, so with 1,024 bodies each gets at most 16 x 16. A package is checked for both Direct3D and Vulkan before install.

`marks` can name `normal`, `tracked` and `aimed` independently. Missing roles use `design` or the built-in round mark. A distant dot stays a dot. Use a plain SVG with a `viewBox` containing the foot at 0,0 (8 to 64 units each way). `data-icon` is the left, top and side of a square inside it (4 to 40 units). Use spaces between numbers. The app adds the icon and Found tick. Use `{fill}` and `{rim}` for a shape's fill or stroke. Put colours on shapes or groups, not the root.

Use `path`, `rect`, `circle`, `ellipse`, `line`, `polygon`, `polyline` and `g`. No scripts, links, external resources, style sheets, text, filters or fonts. Up to 16 KB, 96 elements, eight nested groups and 512 path segments or points per file.
