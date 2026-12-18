//! Deterministic fixture for the map rendering spike: a synthetic topographic island (no real data, no labels).
//! Writes `whole.jpg` (4096x4096) and the `{z}-{x}-{y}.jpg` 256px pyramid for z=0..=4, all cut from one full-resolution render.
use image::{ExtendedColorType, codecs::jpeg::JpegEncoder};
use std::{
    error::Error,
    f32::consts::TAU,
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

#[path = "../../fixture.rs"]
mod fixture;
use fixture::{MAX_LEVEL, SIDE as N, TILE, Tile};

const NF: f32 = N as f32;
const QUALITY: u8 = 86;
/// Town centre as a fraction of the image: inside the viewport x .45-.55, y .4-.6.
const TOWN: (f32, f32) = (0.52, 0.49);
type Col = [f32; 3];

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn mix(a: Col, b: Col, t: f32) -> Col {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1) ^ s.wrapping_mul(0x9e37_79b9);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let q = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (ux, uy) = (q(fx), q(fy));
    let c = |dx: i32, dy: i32| hash(xi as i32 + dx, yi as i32 + dy, s);
    lerp(lerp(c(0, 0), c(1, 0), ux), lerp(c(0, 1), c(1, 1), ux), uy)
}

fn fbm(x: f32, y: f32, octaves: u32, s: u32) -> f32 {
    let (mut sum, mut amp, mut norm, mut f) = (0.0, 0.5, 0.0, 1.0);
    for o in 0..octaves {
        sum += amp * noise(x * f + 17.3 * o as f32, y * f - 9.1 * o as f32, s + o);
        norm += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / norm
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / 16_777_216.0
    }
}

/// Runs `f(row index, row)` over the rows of `buf` on all cores.
fn par_rows<T: Send>(buf: &mut [T], row_len: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let per = N.div_ceil(threads);
    std::thread::scope(|s| {
        for (c, chunk) in buf.chunks_mut(per * row_len).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (r, row) in chunk.chunks_mut(row_len).enumerate() {
                    f(c * per + r, row)
                }
            });
        }
    });
}

/// Elevation: below 0 is water (sea or lake), above is land.
fn height(u: f32, v: f32) -> f32 {
    let wu = u + 0.14 * (fbm(u * 2.5, v * 2.5, 3, 11) - 0.5);
    let wv = v + 0.14 * (fbm(u * 2.5 + 9.0, v * 2.5 + 4.0, 3, 12) - 0.5);
    let d = ((wu - 0.5).powi(2) + ((wv - 0.5) * 1.08).powi(2)).sqrt();
    let m = (0.38 - d) / 0.38 + 0.9 * (fbm(u * 4.0, v * 4.0, 4, 13) - 0.5);
    let base = if m < 0.0 { 0.35 * m } else { 0.12 * (1.0 - (-8.0 * m).exp()) };
    let ridge = 1.0 - ((fbm(u * 7.0, v * 7.0, 5, 14) - 0.5) * 2.6).clamp(-1.0, 1.0).abs();
    let town = smooth(0.04, 0.25, ((u - TOWN.0).powi(2) + (v - TOWN.1).powi(2)).sqrt());
    let (lu, lv) = (u + 0.02 * (fbm(u * 20.0, v * 20.0, 2, 16) - 0.5), v + 0.02 * (fbm(u * 20.0 + 5.0, v * 20.0, 2, 17) - 0.5));
    let lake = |cu: f32, cv: f32, s: f32| (-((lu - cu).powi(2) + (lv - cv).powi(2)) / (s * s)).exp();
    let (g1, g2) = (lake(0.535, 0.585, 0.03), lake(0.60, 0.76, 0.024));
    let relief = 0.55 * ridge * ridge * smooth(0.08, 0.5, m) * (0.08 + 0.92 * town) * (1.0 - (g1 + g2).min(1.0));
    let detail = 0.024 * (fbm(u * 30.0, v * 30.0, 3, 15) - 0.5) * smooth(0.0, 0.1, m);
    base + relief + detail - 0.22 * g1 - 0.2 * g2
}

/// Coverage of a ~1px contour line at integer multiples of `h * per`, faded out where lines would be closer than ~2px.
fn contour(h: f32, g: f32, per: f32) -> f32 {
    let v = h * per;
    let slope = g * per + 1e-9;
    (1.1 - (v - v.round()).abs() / slope).clamp(0.0, 1.0) * ((1.0 / slope - 2.0) / 3.0).clamp(0.0, 1.0)
}

fn shade(h: &[f32], y: usize, row: &mut [u8]) {
    for x in 0..N {
        let hc = h[y * N + x];
        let (u, v) = (x as f32 / NF, y as f32 / NF);
        let gx = (h[y * N + (x + 1).min(N - 1)] - h[y * N + x.saturating_sub(1)]) * 0.5;
        let gy = (h[(y + 1).min(N - 1) * N + x] - h[y.saturating_sub(1) * N + x]) * 0.5;
        let g = gx.hypot(gy);
        let col = if hc <= 0.0 {
            let c = mix([50.0, 104.0, 110.0], [10.0, 27.0, 45.0], (-hc / 0.2).clamp(0.0, 1.0).sqrt());
            let c = mix(c, [92.0, 150.0, 148.0], (1.0 + hc / 0.012).clamp(0.0, 1.0) * 0.35);
            mix(c, [84.0, 150.0, 156.0], contour(hc, g, 25.0) * 0.14)
        } else {
            let rock = (smooth(0.3, 0.55, hc) + smooth(0.5, 1.3, g * 600.0) * 0.6).min(1.0);
            let low = mix([66.0, 82.0, 60.0], [88.0, 100.0, 76.0], smooth(0.04, 0.3, hc));
            let forest = 1.0 - 0.2 * smooth(0.52, 0.68, fbm(u * 40.0, v * 40.0, 3, 21)) * (1.0 - rock);
            let c = mix(low, [128.0, 132.0, 138.0], rock).map(|c| c * forest);
            let c = mix(c, [150.0, 146.0, 120.0], (1.0 - hc / 0.012).clamp(0.0, 1.0) * 0.55);
            let (nx, ny) = (-gx * 600.0, -gy * 600.0);
            let lit = (-0.55 * nx - 0.6 * ny + 0.58) / (nx * nx + ny * ny + 1.0).sqrt();
            let light = (1.0 + 1.5 * (lit - 0.58)).clamp(0.5, 1.5);
            let grain = (hash(x as i32, y as i32, 7) - 0.5) * 6.0;
            let c = c.map(|c| c * light + grain);
            let c = mix(c, [34.0, 42.0, 34.0], contour(hc, g, 60.0) * 0.2);
            mix(c, [34.0, 42.0, 34.0], contour(hc, g, 12.0) * 0.3)
        };
        for k in 0..3 {
            row[x * 3 + k] = (col[k] + 0.5).clamp(0.0, 255.0) as u8;
        }
    }
}

struct Canvas {
    px: Vec<u8>,
    h: Vec<f32>,
    river: Vec<bool>,
}

impl Canvas {
    fn at(&self, x: f32, y: f32) -> f32 {
        self.h[(y as usize).min(N - 1) * N + (x as usize).min(N - 1)]
    }

    /// Water pixels are never painted; `dry` also skips the river.
    fn put(&mut self, x: i32, y: i32, col: Col, a: f32, dry: bool, mark: bool) {
        if a <= 0.0 || x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
            return;
        }
        let i = y as usize * N + x as usize;
        if self.h[i] <= 0.0 || (dry && self.river[i]) {
            return;
        }
        self.river[i] |= mark && a > 0.5;
        for k in 0..3 {
            self.px[i * 3 + k] = (lerp(self.px[i * 3 + k] as f32, col[k], a) + 0.5) as u8;
        }
    }

    fn stamp(&mut self, (cx, cy): (f32, f32), r: f32, col: Col, dry: bool, mark: bool) {
        for y in (cy - r - 1.0).floor() as i32..=(cy + r + 1.0).ceil() as i32 {
            for x in (cx - r - 1.0).floor() as i32..=(cx + r + 1.0).ceil() as i32 {
                let d = (x as f32 - cx).hypot(y as f32 - cy);
                self.put(x, y, col, (r + 0.5 - d).clamp(0.0, 1.0), dry, mark);
            }
        }
    }

    fn line(&mut self, a: (f32, f32), b: (f32, f32), r: f32, col: Col, dry: bool) {
        let n = ((b.0 - a.0).hypot(b.1 - a.1) / 0.7).ceil().max(1.0) as usize;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.stamp((lerp(a.0, b.0, t), lerp(a.1, b.1, t)), r, col, dry, false);
        }
    }

    /// Rotated rectangle (`cs`, `sn` of its angle) over dry land.
    fn rect(&mut self, c: (f32, f32), half: (f32, f32), (cs, sn): (f32, f32), col: Col, a: f32) {
        let e = half.0.hypot(half.1) + 1.0;
        for y in (c.1 - e).floor() as i32..=(c.1 + e).ceil() as i32 {
            for x in (c.0 - e).floor() as i32..=(c.0 + e).ceil() as i32 {
                let (dx, dy) = (x as f32 - c.0, y as f32 - c.1);
                let (lx, ly) = (dx * cs + dy * sn, -dx * sn + dy * cs);
                let cover = (half.0 - lx.abs()).min(half.1 - ly.abs()) + 0.5;
                self.put(x, y, col, cover.clamp(0.0, 1.0) * a, true, false);
            }
        }
    }
}

fn spline(p: &[(f32, f32)], t: f32) -> (f32, f32) {
    let i = (t as usize).min(p.len() - 2);
    let f = t - i as f32;
    let g = |k: isize| p[(i as isize + k).clamp(0, p.len() as isize - 1) as usize];
    let (p0, p1, p2, p3) = (g(-1), g(0), g(1), g(2));
    let cr = |a: f32, b: f32, c: f32, d: f32| {
        0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f)
    };
    (cr(p0.0, p1.0, p2.0, p3.0), cr(p0.1, p1.1, p2.1, p3.1))
}

/// A meandering river from the highlands through the town into the first lake, and out of it to the sea.
fn river(cv: &mut Canvas) {
    let pts: Vec<_> = [
        (0.39, 0.24),
        (0.43, 0.31),
        (0.44, 0.39),
        (0.48, 0.45),
        (0.49, 0.50),
        (0.52, 0.545),
        (0.535, 0.585),
        (0.565, 0.65),
        (0.55, 0.73),
        (0.60, 0.80),
        (0.62, 0.88),
        (0.63, 0.99),
    ]
    .map(|(x, y)| (x * NF, y * NF))
    .to_vec();
    let last = (pts.len() - 1) as f32;
    let samples = 9000;
    let path: Vec<_> = (0..=samples)
        .map(|i| {
            let t = i as f32 / samples as f32;
            let (a, b) = (spline(&pts, t * last), spline(&pts, ((t + 0.0005).min(1.0)) * last));
            let len = (b.0 - a.0).hypot(b.1 - a.1).max(1e-3);
            let wave = (t * last * TAU * 2.3).sin() * 16.0 + (t * last * TAU * 5.1 + 1.0).sin() * 7.0;
            let wave = wave * smooth(0.0, 0.5, t * last);
            ((a.0 - (b.1 - a.1) / len * wave, a.1 + (b.0 - a.0) / len * wave), 1.6 + 4.5 * t)
        })
        .collect();
    for (grow, col, mark) in [(1.3, [34.0, 70.0, 88.0], false), (0.0, [86.0, 140.0, 170.0], true)] {
        for &(p, r) in &path {
            cv.stamp(p, r + grow, col, false, mark);
        }
    }
}

/// Walks a road over the terrain: it prefers level ground, wanders a little, branches, and stops at water.
fn walk(cv: &Canvas, rng: &mut Rng, segs: &mut [Vec<[f32; 4]>; 3], (mut x, mut y): (f32, f32), mut a: f32, steps: u32, class: usize) {
    let slope_w = [40.0, 30.0, 20.0][class];
    for s in 0..steps {
        let hc = cv.at(x, y);
        let mut best: Option<(f32, f32, f32, f32)> = None;
        for k in -2..=2_i32 {
            let aa = a + k as f32 * 0.2 + (rng.f() - 0.5) * 0.12;
            let (nx, ny) = (x + aa.cos() * 8.0, y + aa.sin() * 8.0);
            if nx < 8.0 || ny < 8.0 || nx > NF - 8.0 || ny > NF - 8.0 || cv.at(nx, ny) < 0.006 {
                continue;
            }
            let cost = (cv.at(nx, ny) - hc).abs() * slope_w + k.abs() as f32 * 0.03 + rng.f() * 0.02;
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, nx, ny, aa));
            }
        }
        let Some((_, nx, ny, aa)) = best else { return };
        segs[class].push([x, y, nx, ny]);
        (x, y, a) = (nx, ny, aa);
        if class < 2 && s > 10 && s % 36 == 0 {
            let side = if rng.f() < 0.5 { 1.0 } else { -1.0 };
            let (da, steps) = (side * (0.9 + rng.f() * 0.5), 28 + (rng.f() * 50.0) as u32);
            walk(cv, rng, segs, (x, y), a + da, steps, class + 1);
        }
    }
}

fn roads(cv: &mut Canvas) {
    let mut rng = Rng(0x5eed);
    let mut segs: [Vec<[f32; 4]>; 3] = Default::default();
    for i in 0..6 {
        let a = 0.4 + i as f32 * TAU / 6.0 + (rng.f() - 0.5) * 0.4;
        walk(cv, &mut rng, &mut segs, (TOWN.0 * NF, TOWN.1 * NF), a, 230, 0);
    }
    // (class, radius, colour): casings first, then fills with the major roads on top.
    let kinds = [(0, 3.5, [214.0, 178.0, 92.0]), (1, 2.3, [232.0, 224.0, 200.0]), (2, 1.5, [212.0, 206.0, 186.0])];
    for (casing, order) in [(true, [0, 1, 2]), (false, [2, 1, 0])] {
        for k in order {
            let (class, r, col) = kinds[k];
            for s in &segs[class] {
                let (r, col) = if casing { (r + 1.4, [36.0, 42.0, 38.0]) } else { (r, col) };
                cv.line((s[0], s[1]), (s[2], s[3]), r, col, false);
            }
        }
    }
}

/// A rotated street grid with ground tint and buildings, ragged-edged around the town centre.
fn town(cv: &mut Canvas) {
    const CELL: f32 = 26.0;
    let (cx, cy) = (TOWN.0 * NF, TOWN.1 * NF);
    let (sn, cs) = 0.38_f32.sin_cos();
    let pt = |i: f32, j: f32| (cx + (i * cs - j * sn) * CELL, cy + (i * sn + j * cs) * CELL);
    let (mut ground, mut edges, mut blocks) = (vec![], vec![], vec![]);
    for j in -16..16_i32 {
        for i in -16..16_i32 {
            let (fi, fj) = (i as f32, j as f32);
            let c = pt(fi + 0.5, fj + 0.5);
            let rd = (fi + 0.5).hypot(fj + 0.5) * CELL;
            let lim = 300.0 * (0.7 + 0.6 * fbm(c.0 / NF * 12.0, c.1 / NF * 12.0, 3, 41));
            let wet = cv.at(c.0, c.1) < 0.01 || cv.river[c.1 as usize * N + c.0 as usize];
            if rd > lim || wet || hash(i, j, 31) < (rd / lim).powi(2) * 0.6 {
                continue;
            }
            ground.push(c);
            edges.push((pt(fi, fj), pt(fi + 1.0, fj)));
            edges.push((pt(fi, fj), pt(fi, fj + 1.0)));
            for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (hi, hj) = (i * 2 + a, j * 2 + b);
                if hash(hi, hj, 32) > 0.25 + 0.4 * rd / lim {
                    let half = (5.0 - hash(hi, hj, 34) * 1.4, 5.0 - hash(hi, hj, 35) * 1.4);
                    let col = mix([176.0, 166.0, 146.0], [214.0, 200.0, 172.0], hash(hi, hj, 33));
                    blocks.push((pt(fi + 0.25 + 0.5 * a as f32, fj + 0.25 + 0.5 * b as f32), half, col));
                }
            }
        }
    }
    for &c in &ground {
        cv.rect(c, (CELL / 2.0, CELL / 2.0), (cs, sn), [128.0, 120.0, 104.0], 0.6);
    }
    for (r, col) in [(1.9, [60.0, 58.0, 52.0]), (1.1, [228.0, 222.0, 204.0])] {
        for &(a, b) in &edges {
            cv.line(a, b, r, col, true);
        }
    }
    for &(c, half, _) in &blocks {
        cv.rect((c.0 + 2.5, c.1 + 2.5), half, (cs, sn), [28.0, 30.0, 30.0], 0.5);
    }
    for &(c, half, col) in &blocks {
        cv.rect(c, half, (cs, sn), col, 1.0);
    }
}

fn half(src: &[u8], n: usize) -> Vec<u8> {
    let m = n / 2;
    let mut out = vec![0; m * m * 3];
    for y in 0..m {
        for x in 0..m {
            for k in 0..3 {
                let s = |dx: usize, dy: usize| src[((y * 2 + dy) * n + x * 2 + dx) * 3 + k] as u32;
                out[(y * m + x) * 3 + k] = ((s(0, 0) + s(1, 0) + s(0, 1) + s(1, 1) + 2) / 4) as u8;
            }
        }
    }
    out
}

fn save(path: &Path, px: &[u8], size: usize) -> Result<(), Box<dyn Error>> {
    let mut out = BufWriter::new(File::create(path)?);
    JpegEncoder::new_with_quality(&mut out, QUALITY).encode(px, size as u32, size as u32, ExtendedColorType::Rgb8)?;
    Ok(out.flush()?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = std::env::args_os().nth(1).ok_or("usage: map-terrain <output-dir>")?;
    let dir = Path::new(&dir);
    fs::create_dir_all(dir)?;

    let mut h = vec![0.0_f32; N * N];
    par_rows(&mut h, N, |y, row| {
        for (x, h) in row.iter_mut().enumerate() {
            *h = height(x as f32 / NF, y as f32 / NF);
        }
    });
    let mut px = vec![0_u8; N * N * 3];
    par_rows(&mut px, N * 3, |y, row| shade(&h, y, row));
    let mut cv = Canvas { px, h, river: vec![false; N * N] };
    river(&mut cv);
    roads(&mut cv);
    town(&mut cv);

    let mut src = cv.px;
    save(&dir.join(Tile::Whole.filename()), &src, N)?;
    let mut tiles = 0;
    for z in (0..=MAX_LEVEL).rev() {
        let (size, count) = (TILE << z, 1 << z);
        for ty in 0..count {
            for tx in 0..count {
                let mut tile = Vec::with_capacity(TILE * TILE * 3);
                for r in 0..TILE {
                    let from = ((ty * TILE + r) * size + tx * TILE) * 3;
                    tile.extend_from_slice(&src[from..from + TILE * 3]);
                }
                save(&dir.join(Tile::Part(z, tx as u32, ty as u32).filename()), &tile, TILE)?;
                tiles += 1;
            }
        }
        if z > 0 {
            src = half(&src, size);
        }
    }
    writeln!(io::stdout(), "wrote whole.jpg ({N}x{N}) and {tiles} tiles to {}", dir.display())?;
    Ok(())
}
