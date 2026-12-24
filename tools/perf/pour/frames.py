"""The pour's frames, as `entrance/pour.rs` paces them: frames.py <out.bin>. Per frame 32 floats, as `Params`."""
import math, struct, sys
smooth = lambda x: (lambda v: v * v * (3 - 2 * v))(min(max(x, 0.), 1.))
def spring(at):
    at = min(max(at, 0.), 1.)
    left = math.exp(-6.6 * at) * (math.cos(7.4 * at) + 0.6 * math.sin(7.4 * at))
    return 1 - left * (1 - at ** 3)
mix = lambda a, b, t: a + (b - a) * t
def kept(low, high, least):
    short = max(least * .8 - (high - low), 0) / 2
    return low - short, high + short
beside = lambda f, t: t[0] >= f[0] + f[2] or t[0] + t[2] <= f[0]
def sinking(f, t, gone):
    x, y, w, h = f
    if beside(f, t):
        return [x + (w * gone if t[0] >= x + w else 0), y + h * gone * .42, w * (1 - gone), h - 2 * h * gone * .42]
    return [x + w * gone * .42, y + (h * gone if t[1] + t[3] / 2 > y + h / 2 else 0), w - 2 * w * gone * .42, h * (1 - gone)]
def way(f, t, radii, at):
    lead, lag = spring(at / .84), spring((at - .12) / .74)
    low = lambda a, b: mix(a, b, lead if b < a else lag)
    high = lambda a, b: mix(a, b, lead if b > a else lag)
    ax = kept(low(f[0], t[0]), high(f[0] + f[2], t[0] + t[2]), min(f[2], t[2]))
    dn = kept(low(f[1], t[1]), high(f[1] + f[3], t[1] + t[3]), min(f[3], t[3]))
    drop = [ax[0], dn[0], ax[1] - ax[0], dn[1] - dn[0]]
    bulge = smooth(at / .14) * (1 - smooth((at - .14) / .46))
    return dict(root=sinking(f, t, smooth(at / .42)), drop=drop, dr=mix(mix(*radii, smooth(at / .6)), min(min(drop[2:]) / 2, 44), bulge),
                blend=40 * smooth(at / .08) * (1 - smooth((at - .34) / .16)), fill=smooth((at - .02) / .15), reveal=min(max((at - .04) / .54, 0), 1),
                heat=smooth(at / .1) * (1 - smooth((at - .34) / .46)))
def flight(f, t, radii, at):
    gone, spread = smooth((at - .06) / .56), spring((at - .3) / .62)
    pull = .88 * gone * (1 - gone) * min(max(1 - spread, 0), 1)
    bead = min(max(min(f[2], f[3]), 44), 68)
    rnd = smooth(at / .24)
    w = [t[i] + t[i + 2] / 2 - f[i] - f[i + 2] / 2 for i in (0, 1)]
    size = [mix(mix(f[i + 2], bead, rnd), t[i + 2], spread) + abs(w[i]) * pull for i in (0, 1)]
    c = [f[i] + f[i + 2] / 2 + w[i] * (gone - pull / 2) for i in (0, 1)]
    bulge = smooth(at / .16) * (1 - smooth((at - .4) / .42))
    return dict(root=sinking(f, t, smooth(at / .36)), drop=[c[0] - size[0] / 2, c[1] - size[1] / 2, *size], dr=mix(mix(*radii, smooth(at / .6)), min(min(size) / 2, 90), bulge),
                blend=40 * smooth(at / .08) * (1 - smooth((at - .3) / .12)), fill=.45 * smooth((at - .02) / .15) + .55 * smooth((at - .26) / .26),
                reveal=min(max((at - .3) / .5, 0), 1), heat=smooth(at / .1) * (1 - smooth((at - .44) / .4)))
W, H = 1280., 800.
# A menu under a button; one over it; a branch beside its row; the settings dialog out of the title bar's button.
cases = [((1218, 68, 38, 38), (1076, 108, 180, 260), way), ((600, 700, 120, 30), (560, 440, 240, 250), way),
         ((400, 300, 30, 30), (440, 295, 180, 200), way), ((1100, 10, 32, 32), (124, 41, 1032, 718), flight)]
out = open(sys.argv[1], 'wb')
for f, t, moves in cases:
    for step in range(1, 24):
        at = step / 24
        m = moves(f, t, (6, 10), at)
        xs = [m['root'], t, m['drop']]
        reach = [min(b[0] for b in xs) - 128, min(b[1] for b in xs) - 128, max(b[0] + b[2] for b in xs) + 128, max(b[1] + b[3] for b in xs) + 128]
        reach = [math.floor(max(reach[0], 0)), math.floor(max(reach[1], 0)), math.ceil(min(reach[2], W)), math.ceil(min(reach[3], H))]
        reach = [reach[0], reach[1], reach[2] - reach[0], reach[3] - reach[1]]
        v = [*reach, *m['root'], *t, *m['drop'], 6, 10, m['dr'], m['blend'], .7, 1., .2, 1., m['fill'], m['reveal'], m['heat'], smooth((at - .86) / .14), 1., 0, 0, 0]
        assert len(v) == 32
        out.write(struct.pack('<32f', *v))
