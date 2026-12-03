"""Bakes the picture the game's clouds are drawn from, `src/sky/clouds.png`.

    python src/sky/clouds_bake.py                 (the whole picture, about ten minutes)
    python src/sky/clouds_bake.py --look DIR      (and, for looking at, each card shaded as the game shades it)
    python src/sky/clouds_bake.py --cache DIR     (keeping each card as it is baked, to go on from if stopped)

Needs numpy, scipy and Pillow. Nothing of the game runs this: the picture is
in the repository, and compiled into the game as it is (`src/sky/clouds.rs`,
which has what each of its numbers means to the shader). Bake it again only
to change what a cloud looks like, and then look at the clouds in the game.

A cloud is drawn as ONE flat card facing the eye, a picture of a whole cloud
(since 2026-12-04; the way of an open replica of Genshin Impact's clouds,
votizlov/2d_clouds, MIT: a picture of a cloud with a soft edge, which way
its surface faces at every dot, and a few flat tones chosen by the light).
This makes the pictures. None is drawn by hand or taken from anywhere: each
cloud is a heap of round puffs as the first sky's clouds were (2026-12-02,
`heaped`), smaller puffs budding out of them, all run into one another, the
whole pushed about and its edge frayed by noise, held as a small volume of
mist and looked through once from the side, or for the ones high overhead
from underneath.

Each dot of a card is four numbers, 0 to 255:
    red, green   which way the cloud's surface faces there, across the card
                 and up it (128 is square to the eye, 1 and 255 flat to it)
    blue         how much light reaches it from above through the cloud
    alpha        how solid the cloud is

The picture is SLOTS_X by SLOTS_Y slots of CARD_W by CARD_H dots. The first
HEAPS slots hold a heap each, seen from the side, standing on a flat foot
FOOT of a cloud's width up from the slot's lower edge; each slot after them
holds two puffs side by side, seen from underneath.
"""
import math
import os
import sys
import time

import numpy as np
from PIL import Image
from scipy import ndimage

# The picture. (`clouds.rs` has the same numbers, and a test of its own that
# the picture is this size.)
CARD_W, CARD_H = 512, 256
SLOTS_X, SLOTS_Y = 4, 4
HEAPS = 12
PUFFS = 8
# A cloud is one unit wide; its card shows a little more than that across.
SPAN = 1.16
# How far up its card a heap's flat foot is, in units.
FOOT = 0.085
# How deep the volume is, in units, and in slices.
DEPTH = 0.56
SLICES = 96
# How quickly the eye's ray is stopped by the mist, and the light's.
SIGMA_VIEW = 46.0
SIGMA_LIGHT = 7.5
# A puff lets more of the light through, by so much: it is looked at from
# under, against the light, and as thick to it as a heap it is a grey blot.
PUFF_LIGHT = 0.3

# How far a heap's puffs may reach from the middle of its card, and how
# high over its foot, in units; and a puff's from the middle of its own,
# either way. The card's edge is a good way further (0.58): the lumps and
# the fraying carry a cloud's outline out past its puffs, and a cloud that
# comes to its card's edge is cut off straight there.
HEAP_HALF = 0.49
HEAP_TOP = 0.435
PUFF_HALF = 0.42

# Which heaps and puffs, by the number each is thrown from. Chosen by
# looking at them: a heap whose outline came out odd is left out.
HEAP_SEEDS = (1, 2, 3, 4, 5, 6, 7, 8, 10, 14, 16, 21)
PUFF_SEEDS = (101, 102, 103, 104, 105, 106, 107, 108)

# The smaller puffs budding out of each puff of a heap: how many, how far
# up their way out has to point, how far out they sit and how big they are.
BUDS = (3, 5)
BUD_UP = 0.05
BUD_OUT = (0.72, 0.92)
BUD_SIZE = (0.42, 0.62)

KNOBS = dict(
    warp=0.016, warp_cells=3.2,       # the whole shape pushed about, and how broadly
    lump=0.022, lump_cells=8.0,       # round lumps on its surface
    fray=0.022, fray_cells=17.0,      # its edge frayed
    blend=0.20,                       # how far two puffs run into one, of the smaller's size
    soft_top=0.014, soft_foot=0.060,  # how wide the soft edge is, at a heap's top and at its foot
    soft_puff=0.070,                  # and all round a puff seen from underneath
    puff_broad=0.88,                  # a puff's facing is nearly all its broad shape's
    foot_fade=0.070,                  # how far up a heap's flat foot fades in
    blur=1.6, spread=7.0,             # dots: the card smoothed, and carried out past the cloud's edge
    tilt=0.85,                        # how strongly the surface's slope turns its facing
    broad=0.7, broad_blur=7.0,        # how much of the facing is the broad shape's and not the lumps'
)


def lerp(a, b, t):
    return a + (b - a) * t


def smoothstep(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


# ------------------------------------------------------------------ shapes

def heap(rng):
    """A heaped cloud one unit wide, as the first sky's were: a row of puffs
    along its foot, the ones toward its peak bigger, more heaped on those
    and a crown on the biggest; then smaller puffs budding out of every one
    of them. Rows of (x, y, z, rx, ry, rz): x along it, y up, z to the eye."""
    r = rng.random
    along = int(rng.integers(4, 7))
    peak = lerp(0.36, 0.64, r())
    tall = lerp(0.92, 1.22, r())
    base = []
    for i in range(along):
        share = (i + 0.5) / along
        off = (share - peak) / max(peak, 1.0 - peak)
        swell = 1.0 - off * off * 0.72
        reach = 1.0 / along * lerp(0.66, 0.86, r()) * (0.72 + 0.5 * swell)
        x = (share - 0.5) * 0.86 + (r() - 0.5) * reach * 0.3
        z = (r() - 0.5) * reach * 0.5
        foot = (x, reach * 0.4, z, reach, reach * 0.8, reach * 0.9)
        base.append(foot)
        if swell > 0.45:
            upper = reach * lerp(0.6, 0.8, r())
            over = (
                x + (r() - 0.5) * reach * 0.7,
                foot[1] + reach * lerp(0.62, 0.8, r()) * tall,
                z + (r() - 0.5) * reach * 0.4,
                upper, upper * 0.88, upper * 0.9,
            )
            base.append(over)
            if swell > 0.8 and r() > 0.35:
                crown = upper * lerp(0.6, 0.75, r())
                base.append((
                    over[0] + (r() - 0.5) * upper * 0.5,
                    over[1] + upper * 0.7 * tall,
                    over[2],
                    crown, crown * 0.9, crown * 0.9,
                ))
    puffs = list(base)
    for (x, y, z, rx, ry, rz) in base:
        for _ in range(int(rng.integers(BUDS[0], BUDS[1] + 1))):
            # A way out of the puff: up and to the sides, and toward the eye
            # rather than away.
            while True:
                way = rng.normal(size=3)
                way /= np.linalg.norm(way)
                if way[1] > BUD_UP and way[2] > -0.45:
                    break
            out = lerp(BUD_OUT[0], BUD_OUT[1], r())
            size = lerp(BUD_SIZE[0], BUD_SIZE[1], r())
            puffs.append((
                x + way[0] * rx * out, y + way[1] * ry * out, z + way[2] * rz * out,
                rx * size, ry * size * 0.95, rz * size,
            ))
    return fitted_in(np.array(puffs, np.float32), HEAP_HALF, HEAP_TOP)


def fitted_in(puffs, half, top):
    """`puffs` put in the middle of their card and, if they reach further
    than `half` a unit either way from it or higher than `top`, drawn in
    until they do not: the card has only so much room, and a cloud cut off
    square by its card's edge is no cloud."""
    left = float((puffs[:, 0] - puffs[:, 3]).min())
    right = float((puffs[:, 0] + puffs[:, 3]).max())
    puffs[:, 0] -= (left + right) * 0.5
    reach = (right - left) * 0.5
    if reach > half:
        puffs[:, 0] *= half / reach
        puffs[:, 3] *= half / reach
    if top is None:
        low = float((puffs[:, 1] - puffs[:, 4]).min())
        high = float((puffs[:, 1] + puffs[:, 4]).max())
        puffs[:, 1] -= (low + high) * 0.5
        up = (high - low) * 0.5
        if up > half:
            puffs[:, 1] *= half / up
            puffs[:, 4] *= half / up
    else:
        high = float((puffs[:, 1] + puffs[:, 4]).max())
        if high > top:
            puffs[:, 1] *= top / high
            puffs[:, 4] *= top / high
    return puffs


def puff(rng):
    """A cloud to be seen from underneath, one unit across at its widest: a
    flat scatter of round puffs, the bigger toward its middle, and smaller
    ones budding out round its rim. Here x and y lie level, across the card
    and up it, and z is DOWN, toward the eye under it."""
    r = rng.random
    count = int(rng.integers(5, 9))
    wide = lerp(0.36, 0.42, r())
    long = lerp(0.26, 0.36, r())
    turn = r() * math.tau
    base = []
    for i in range(count):
        out = math.sqrt(i / count)
        a = r() * math.tau
        reach = lerp(0.2, 0.28, r()) * (1.0 - 0.5 * out)
        x, y = math.cos(a) * out * wide, math.sin(a) * out * long
        x, y = x * math.cos(turn) - y * math.sin(turn), x * math.sin(turn) + y * math.cos(turn)
        base.append((x, y, (r() - 0.5) * reach * 0.3, reach, reach, reach * 0.5))
    puffs = list(base)
    for (x, y, z, rx, ry, rz) in base:
        for _ in range(int(rng.integers(2, 5))):
            a = r() * math.tau
            out = lerp(0.7, 0.95, r())
            size = lerp(0.4, 0.6, r())
            puffs.append((x + math.cos(a) * rx * out, y + math.sin(a) * ry * out, z + (r() - 0.3) * rz * 0.6, rx * size, ry * size, rz * size))
    return fitted_in(np.array(puffs, np.float32), PUFF_HALF, None)


# ------------------------------------------------------------------- noise

def fitted(grid, shape, order):
    out = ndimage.zoom(grid, [n / l for n, l in zip(shape, grid.shape)], order=order, mode="nearest")
    if out.shape != tuple(shape):
        fixed = np.zeros(shape, np.float32)
        s = tuple(slice(0, min(a, b)) for a, b in zip(shape, out.shape))
        fixed[s] = out[s]
        out = fixed
    return out.astype(np.float32, copy=False)


def value_noise(shape, rng, cells, voxel):
    """Smooth noise over a (z, y, x) grid whose dots are `voxel` units apart
    each way, about `cells` lumps to a unit; about -1 to 1."""
    low = [max(2, int(math.ceil(n * v * cells)) + 2) for n, v in zip(shape, voxel)]
    return fitted(rng.random(low, dtype=np.float32) * 2.0 - 1.0, shape, 3)


def fbm(shape, rng, cells, voxel, octaves, gain=0.5):
    out = np.zeros(shape, np.float32)
    amp, total = 1.0, 0.0
    for _ in range(octaves):
        out += value_noise(shape, rng, cells, voxel) * amp
        total += amp
        amp *= gain
        cells *= 2.0
    return out / total


def billows(shape, rng, cells, voxel):
    """Round lumps, one about every 1/`cells` of a unit: 1 at the middle of
    a lump, falling to 0 between them (the far side of Worley's noise).
    Worked out on a grid half as fine each way and stretched: they are
    smooth, and the full grid's distances take a great deal of memory."""
    small = tuple(max(2, n // 2) for n in shape)
    wide = tuple(v * n / s for v, n, s in zip(voxel, shape, small))
    cell = 1.0 / cells
    seeds = rng.random(small, dtype=np.float32) < (wide[0] * wide[1] * wide[2]) / cell ** 3
    if not seeds.any():
        return np.zeros(shape, np.float32)
    far = ndimage.distance_transform_edt(~seeds, sampling=wide).astype(np.float32)
    return fitted(np.clip(1.0 - far / (cell * 0.75), 0.0, 1.0), shape, 1)


# ------------------------------------------------------------------ volume

def volume(puffs, rng, kind, size, k):
    """How thick the mist is at every dot of a (z, y, x) grid, 0 to 1: z
    from the back to the eye, y from the card's top row down, x across."""
    nx, ny = size
    nz = max(8, round(SLICES * nx / CARD_W)) if kind == "heap" else max(8, round(SLICES * nx / CARD_W * 2))
    dx = SPAN / nx if kind == "heap" else SPAN / nx
    dz = DEPTH / nz
    shape = (nz, ny, nx)
    voxel = (dz, dx, dx)
    xs = (np.arange(nx, dtype=np.float32) + 0.5) * dx - nx * dx * 0.5
    if kind == "heap":
        ys = (ny - 0.5 - np.arange(ny, dtype=np.float32)) * dx - FOOT
    else:
        ys = (ny - 0.5 - np.arange(ny, dtype=np.float32)) * dx - ny * dx * 0.5
    zs = (np.arange(nz, dtype=np.float32) + 0.5) * dz - DEPTH * 0.5
    X = np.broadcast_to(xs[None, None, :], shape)
    Y = np.broadcast_to(ys[None, :, None], shape)
    Z = np.broadcast_to(zs[:, None, None], shape)

    # Pushed about, so that no outline is an arc of a circle.
    Xw = X + fbm(shape, rng, k["warp_cells"], voxel, 2) * k["warp"]
    Yw = Y + fbm(shape, rng, k["warp_cells"], voxel, 2) * k["warp"]
    Zw = Z + fbm(shape, rng, k["warp_cells"], voxel, 2) * k["warp"]

    dist = np.full(shape, 1.0, np.float32)
    reach = k["warp"] * 1.2 + 0.09
    for (cx, cy, cz, rx, ry, rz) in puffs:
        small = min(rx, ry, rz)
        blend = max(small * k["blend"], 0.004)
        x0, x1 = int(np.searchsorted(xs, cx - rx - reach)), int(np.searchsorted(xs, cx + rx + reach))
        y0, y1 = int(np.searchsorted(-ys, -(cy + ry + reach))), int(np.searchsorted(-ys, -(cy - ry - reach)))
        z0, z1 = int(np.searchsorted(zs, cz - rz - reach)), int(np.searchsorted(zs, cz + rz + reach))
        if x0 >= x1 or y0 >= y1 or z0 >= z1:
            continue
        block = (slice(z0, z1), slice(y0, y1), slice(x0, x1))
        qx = (Xw[block] - cx) / rx
        qy = (Yw[block] - cy) / ry
        qz = (Zw[block] - cz) / rz
        other = (np.sqrt(qx * qx + qy * qy + qz * qz) - 1.0) * small
        # Run into what is there already, smoothly.
        a = dist[block]
        h = np.maximum(blend - np.abs(a - other), 0.0) / blend
        dist[block] = np.minimum(a, other) - h * h * blend * 0.25
    del Xw, Zw

    # Lumps on it and a frayed edge.
    dist -= billows(shape, rng, k["lump_cells"], voxel) * k["lump"]
    fray = fbm(shape, rng, k["fray_cells"], voxel, 3, 0.55)
    if kind == "heap":
        # Softer and more frayed toward the foot, firm at the top.
        height = np.clip(Y / 0.42, 0.0, 1.0)
        soft = lerp(k["soft_foot"], k["soft_top"], smoothstep(0.0, 0.55, height)).astype(np.float32)
        dist += fray * k["fray"] * lerp(1.5, 0.8, height)
    else:
        soft = np.float32(k["soft_puff"])
        dist += fray * k["fray"]
    thick = np.clip(0.5 - dist / soft, 0.0, 1.0)
    thick = thick * thick * (3.0 - 2.0 * thick)
    if kind == "heap":
        # The flat foot, fading in raggedly.
        thick *= smoothstep(0.0, k["foot_fade"], Yw + fray * 0.035)
    return thick.astype(np.float32), dx, dz


# ------------------------------------------------------------------ render

def render(thick, dx, dz, kind, k):
    """The card, (ny, nx, 4) of numbers 0 to 1 but the first two, -1 to 1:
    the facing across and up, the light from above, how solid."""
    nz, ny, nx = thick.shape
    # How much mist is between each dot and the light: over it for a heap,
    # seen from the side; behind it for a puff, seen from underneath.
    if kind == "heap":
        over = np.cumsum(thick, axis=1, dtype=np.float32) * (dx * SIGMA_LIGHT)
    else:
        over = np.cumsum(thick, axis=0, dtype=np.float32) * (dz * SIGMA_LIGHT * PUFF_LIGHT)
    lit = 0.7 * np.exp(-over) + 0.3 * np.exp(-over * 0.22)
    del over
    # Looked through from the front: slice nz-1 is nearest the eye.
    seen = np.ones((ny, nx), np.float32)
    depth = np.zeros((ny, nx), np.float32)
    light = np.zeros((ny, nx), np.float32)
    weight = np.zeros((ny, nx), np.float32)
    for z in range(nz - 1, -1, -1):
        stop = 1.0 - np.exp(-thick[z] * (dz * SIGMA_VIEW))
        w = seen * stop
        depth += w * (z * dz)
        light += w * lit[z]
        weight += w
        seen *= 1.0 - stop
    solid = 1.0 - seen
    # Nothing at the very edge of the card, whatever the noise did there.
    edge = np.minimum.outer(
        np.minimum(np.arange(ny), ny - 1 - np.arange(ny)),
        np.minimum(np.arange(nx), nx - 1 - np.arange(nx)),
    ).astype(np.float32)
    solid *= smoothstep(1.0, max(2.0, nx / 512.0 * 7.0), edge)
    # Where there is no cloud, what is beside it: what there is carried
    # outward, so that a soft edge has the cloud's own numbers under it.
    blur = max(1.0, nx / 512.0 * k["blur"])
    spread = max(2.0, nx / 512.0 * k["spread"])
    near_w = np.maximum(ndimage.gaussian_filter(weight, blur), 1e-6)
    wide_w = np.maximum(ndimage.gaussian_filter(weight, spread), 1e-6)
    mix = smoothstep(0.02, 0.35, near_w)

    def filled(value):
        near = ndimage.gaussian_filter(value, blur) / near_w
        wide = ndimage.gaussian_filter(value, spread) / wide_w
        return wide + (near - wide) * mix

    front = filled(depth)
    top = filled(light)
    # Its broad shape for the most part, and only a little of its lumps.
    broad = k["broad"] if kind == "heap" else k["puff_broad"]
    wide = ndimage.gaussian_filter(front, nx / 512.0 * k["broad_blur"])
    front = wide * broad + front * (1.0 - broad)
    # The way the surface faces, from how its depth changes across the card
    # (row 0 is the top, so up is toward smaller rows).
    gy, gx = np.gradient(front, dx)
    fx = -gx * k["tilt"]
    fy = gy * k["tilt"]
    length = np.sqrt(fx * fx + fy * fy + 1.0)
    out = np.stack([fx / length, fy / length, top, solid], axis=-1).astype(np.float32)
    # Far from any cloud, nothing: square to the eye and dark (it is never
    # read, and the picture is the smaller for it).
    away = ndimage.maximum_filter(solid, size=2 * int(round(spread * 2.0)) + 1) <= 0.0
    out[away, 0:3] = 0.0
    return out


def card(kind, seed, size=None, knobs=None):
    k = dict(KNOBS)
    if knobs:
        k.update(knobs)
    rng = np.random.default_rng(seed)
    puffs = heap(rng) if kind == "heap" else puff(rng)
    if size is None:
        size = (CARD_W, CARD_H) if kind == "heap" else (CARD_W // 2, CARD_H)
    thick, dx, dz = volume(puffs, rng, kind, size, k)
    return render(thick, dx, dz, kind, k)


def to_bytes(out):
    px = np.empty(out.shape, np.float32)
    # The facing: 128 is square to the eye, 1 and 255 flat to it either way.
    px[..., 0] = out[..., 0] * 127.0 + 128.0
    px[..., 1] = out[..., 1] * 127.0 + 128.0
    px[..., 2] = out[..., 2] * 255.0
    px[..., 3] = out[..., 3] * 255.0
    return (np.clip(px, 0.0, 255.0) + 0.5).astype(np.uint8)


# ------------------------------------------------------- as the game shades

def shaded(px, light, lit, shade, rim=(1.0, 0.98, 0.92), shine=1.0):
    """A card's bytes shaded as `clouds.wgsl` shades them, for looking at:
    `light` is the way to the light, across the card, up it and toward the
    eye. Colours as the screen has them; returns (rgb, how solid)."""
    c = px.astype(np.float32) / 255.0
    fx, fy = (c[..., 0] * 255.0 - 128.0) / 127.0, (c[..., 1] * 255.0 - 128.0) / 127.0
    r2 = fx * fx + fy * fy
    fz = np.maximum(1.0 - r2 * (0.5 + 0.125 * r2), 0.0)
    lx, ly, lz = np.array(light, np.float32) / np.linalg.norm(light)
    toward = (fx * lx + fy * ly + fz * lz) * 0.5 + 0.5
    lift = toward * 0.50 + c[..., 2] * 0.62 - 0.10
    level = smoothstep(0.10, 0.92, lift) * 3.0
    whole = np.floor(level)
    tone = np.clip((whole + smoothstep(0.16, 0.84, level - whole)) / 3.0, 0.0, 1.0)
    colour = np.array(shade, np.float32) + (np.array(lit, np.float32) - np.array(shade, np.float32)) * tone[..., None]
    through = max(-lz, 0.0)
    glow = ((1.0 - fz) * 0.6 + (1.0 - smoothstep(0.35, 1.0, c[..., 3]))) * through ** 3 * shine * 0.5
    colour = np.minimum(colour + np.array(rim, np.float32) * glow[..., None], 1.0)
    return colour, c[..., 3]


def look_at(px, light=(0.25, 0.92, 0.30), sky=((0.31, 0.60, 0.95), (0.55, 0.82, 0.97))):
    colour, solid = shaded(px, light, (1.0, 1.0, 1.0), (0.64, 0.72, 0.87))
    rows = np.linspace(0.0, 1.0, px.shape[0], dtype=np.float32)[:, None, None]
    back = np.array(sky[0], np.float32) * (1.0 - rows) + np.array(sky[1], np.float32) * rows
    out = back * (1.0 - solid[..., None]) + colour * solid[..., None]
    return (np.clip(out, 0.0, 1.0) * 255.0 + 0.5).astype(np.uint8)


# -------------------------------------------------------------- the picture

def main():
    args = sys.argv[1:]
    look_dir = None
    if "--look" in args:
        look_dir = args[args.index("--look") + 1]
        os.makedirs(look_dir, exist_ok=True)
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "clouds.png")
    if "--out" in args:
        out = args[args.index("--out") + 1]
    cache = None
    if "--cache" in args:
        cache = args[args.index("--cache") + 1]
        os.makedirs(cache, exist_ok=True)

    def baked(kind, seed):
        kept = os.path.join(cache, "%s_%d.npy" % (kind, seed)) if cache else None
        if kept and os.path.exists(kept):
            return np.load(kept)
        px = to_bytes(card(kind, seed))
        if kept:
            np.save(kept, px)
        return px

    picture = np.zeros((SLOTS_Y * CARD_H, SLOTS_X * CARD_W, 4), np.uint8)
    # No cloud: square to the eye, and nothing there.
    picture[..., 0:2] = 128
    began = time.time()

    def put(px, column, row):
        picture[row:row + px.shape[0], column:column + px.shape[1]] = px

    for at, seed in enumerate(HEAP_SEEDS[:HEAPS]):
        px = baked("heap", seed)
        put(px, (at % SLOTS_X) * CARD_W, (at // SLOTS_X) * CARD_H)
        print("heap %2d of %d (%.0f s)" % (at + 1, HEAPS, time.time() - began), flush=True)
        if look_dir:
            Image.fromarray(look_at(px), "RGB").save(os.path.join(look_dir, "heap_%02d.png" % at))
    for at, seed in enumerate(PUFF_SEEDS[:PUFFS]):
        px = baked("puff", seed)
        slot = HEAPS + at // 2
        put(px, (slot % SLOTS_X) * CARD_W + (at % 2) * (CARD_W // 2), (slot // SLOTS_X) * CARD_H)
        print("puff %2d of %d (%.0f s)" % (at + 1, PUFFS, time.time() - began), flush=True)
        if look_dir:
            Image.fromarray(look_at(px, light=(0.3, 0.2, -0.93)), "RGB").save(os.path.join(look_dir, "puff_%02d.png" % at))
    Image.fromarray(picture, "RGBA").save(out, optimize=True)
    print("%s: %d by %d, %d bytes" % (out, picture.shape[1], picture.shape[0], os.path.getsize(out)))


if __name__ == "__main__":
    main()
