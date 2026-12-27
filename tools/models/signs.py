# SPDX-License-Identifier: Apache-2.0
"""A small picture of each piece of a place, for the page of the way: the model itself in a few flat tones, with a rim
of cream as stickers have. One atlas for a place, `generated/signs/NAME.png`: 6 across, 4 down, 144 points a side,
piece 1 at the top left. Not in `generated/models`, where every picture is packed as a light map.

    blender -b --factory-startup -P tools/models/NAME.py -- draft=NAME.npz
    python3 tools/models/signs.py NAME draft=NAME.npz [out=DIR] [tiles=FILE] [only=3,7]

What each picture shows is in `signs_table.py`. `tiles` also draws them as they stand on the page. Needs NumPy and Pillow.
"""
import math
import os
import sys
from multiprocessing import Pool

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from signs_table import COLOURS, SIGNS  # noqa: E402

SIDE, FINER = 144, 4
N = SIDE * FINER
FULL, RIM, EDGE = 0.80, 0.024, 0.03
CREAM = (255, 251, 242)
ACROSS, DOWN = 6, 4


def srgb(x):
    return np.where(x < 0.0031, x * 12.92, 1.055 * np.clip(x, 1e-9, 1) ** (1 / 2.4) - 0.055)


def shape(im, kind, colour, *a):
    """A flat shape. Places run from -1 to 1 across the picture, downwards as on the screen."""
    y, x = (np.mgrid[:N, :N] + 0.5) / N * 2 - 1
    if kind == "oval":
        m = ((x - a[0]) / a[2]) ** 2 + ((y - a[1]) / a[3]) ** 2 <= 1
    elif kind == "block":
        across, down = (np.maximum(np.abs(q - a[i]) - a[i + 2] + a[4], 0) for i, q in enumerate((x, y)))
        m = across**2 + down**2 <= a[4] ** 2
    elif kind == "wave":
        # Middle, half its length, how thick, how high, how many turns.
        m = (np.abs(y - a[1] - a[4] * np.sin((x - a[0]) * a[5])) < a[3] / 2) & (np.abs(x - a[0]) < a[2])
    elif kind == "line":
        m = np.zeros((N, N), bool)
        for (x0, y0), (x1, y1) in zip(a[1], a[1][1:]):
            dx, dy = x1 - x0, y1 - y0
            t = np.clip(((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy), 0, 1)
            m |= np.hypot(x - x0 - dx * t, y - y0 - dy * t) < a[0] / 2
    else:
        raise ValueError(kind)
    im[m] = (*COLOURS.get(colour, colour), 255)


def cut(tri, paint, box):
    """What of the triangles lies in the box, with clean edges."""
    for axis in range(3):
        for end, sign in ((box[0][axis], 1), (box[1][axis], -1)):
            deep = (tri[..., axis] - end) * sign
            whole = (deep >= 0).all(1)
            more, colours = [tri[whole]], [paint[whole]]
            for i in np.flatnonzero((deep >= 0).any(1) & ~whole):
                p, d, out = tri[i], deep[i], []
                for k in range(3):
                    n = (k + 1) % 3
                    if d[k] >= 0:
                        out.append(p[k])
                    if (d[k] >= 0) != (d[n] >= 0):
                        out.append(p[k] + (p[n] - p[k]) * d[k] / (d[k] - d[n]))
                more += [np.array([[out[0], out[k], out[k + 1]]]) for k in range(1, len(out) - 1)]
                colours += [paint[i : i + 1]] * (len(out) - 2)
            tri, paint = np.concatenate(more), np.concatenate(colours)
    return tri, paint


def model(im, data, of, box=None, yaw=0.45, pitch=0.3, size=1.0, at=(0, 0)):
    """Parts by their names, as far as they lie in the box. The eye stands before the place, turned to the right by
    yaw and lifted by pitch, so far away that nothing gets smaller."""
    tri, own, paint = data
    keep = np.isin(own, of.split())
    t, paint = tri[keep], paint[keep]
    if box:
        t, paint = cut(t, paint, box)
    if not len(t):
        raise ValueError(f"nothing of {of} is there")
    right = np.array([math.cos(yaw), math.sin(yaw), 0])
    to = np.array([math.sin(yaw) * math.cos(pitch), -math.cos(yaw) * math.cos(pitch), math.sin(pitch)])
    up = np.cross(to, right)
    q = np.stack([t @ right, t @ up, t @ to], 2)
    n = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    front = n @ to > 0
    n[~front] *= -1
    # Four tones of light, a little more colour than in the world.
    light = 0.70 + 0.34 * np.round(np.clip(n @ (right * -0.45 + up * 0.75 + to * 0.48), 0, 1) * 3) / 3
    colour = srgb(np.clip(paint * light[:, None] ** 1.6 * 1.12, 0, 1)) * 255
    grey = colour.mean(1, keepdims=True)
    colour = np.clip(grey + (colour - grey) * 1.12, 0, 255).astype(int)
    flat = q[..., :2].reshape(-1, 2)
    low, high = flat.min(0), flat.max(0)
    k = FULL * size * N / (high - low).max()
    x = (q[..., 0] - (low[0] + high[0]) / 2) * k + (1 + at[0]) * N / 2
    y = (1 + at[1]) * N / 2 - (q[..., 1] - (low[1] + high[1]) / 2) * k
    near = np.full((N, N), -1e9)
    for i in range(len(t)):
        a, b = x[i], y[i]
        x0, x1 = max(int(a.min()), 0), min(int(a.max()) + 2, N)
        y0, y1 = max(int(b.min()), 0), min(int(b.max()) + 2, N)
        area = (a[1] - a[0]) * (b[2] - b[0]) - (a[2] - a[0]) * (b[1] - b[0])
        if x0 >= x1 or y0 >= y1 or abs(area) < 1e-9:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
        u = ((a[1] - gx) * (b[2] - gy) - (a[2] - gx) * (b[1] - gy)) / area
        v = ((a[2] - gx) * (b[0] - gy) - (a[0] - gx) * (b[2] - gy)) / area
        w = 1 - u - v
        z = u * q[i, 0, 2] + v * q[i, 1, 2] + w * q[i, 2, 2] - (0 if front[i] else 0.02)
        here = near[y0:y1, x0:x1]
        m = (u >= -1e-6) & (v >= -1e-6) & (w >= -1e-6) & (z > here)
        here[m] = z[m]
        im[y0:y1, x0:x1][m] = (*colour[i], 255)


def rim(im):
    """Cream all round, and in gaps too narrow to see through."""
    solid = im[..., 3] > 0
    wide = solid.copy()
    for r in (RIM * 0.5, RIM):
        for i in range(32):
            t = 2 * math.pi * i / 32
            wide |= np.roll(solid, (round(r * N * math.sin(t)), round(r * N * math.cos(t))), (0, 1))
    im[wide & ~solid] = (*CREAM, 255)


def draw(job):
    data, layers = job
    im = np.zeros((N, N, 4), np.uint8)
    for layer in layers:
        if isinstance(layer, dict):
            model(im, data, **layer)
        else:
            shape(im, *layer)
    # Nothing touches the edge, or it would show in the picture beside it.
    e = round(N * (EDGE + RIM))
    inside = np.zeros((N, N), bool)
    inside[e:-e, e:-e] = True
    im[~inside] = 0
    rim(im)
    a = im.astype(float)
    a[..., :3] *= a[..., 3:] / 255
    a = a.reshape(SIDE, FINER, SIDE, FINER, 4).mean((1, 3))
    a[..., :3] /= np.maximum(a[..., 3:] / 255, 1e-6)
    return a.clip(0, 255).round().astype(np.uint8)


def pack(rgba, colours=150):
    """A picture with a palette: the colours that are there most, and few steps at the edges, which are all cream."""
    alpha = (np.round(rgba[..., 3] / 51.0) * 51).astype(int)
    solid = alpha == 255
    dots = rgba[solid][:, :3].astype(float)
    rng = np.random.default_rng(1)
    some = dots[rng.permutation(len(dots))[:24000]]
    middles = some[rng.choice(len(some), colours, replace=False)]
    near = lambda p: np.argmin((p**2).sum(1)[:, None] - 2 * p @ middles.T + (middles**2).sum(1), 1)
    for _ in range(24):
        which = near(some)
        middles = np.array([some[which == i].mean(0) if (which == i).any() else some[rng.integers(len(some))] for i in range(colours)])
    index = np.zeros(alpha.shape, np.uint8)
    for i, a in enumerate((51, 102, 153, 204)):
        index[alpha == a] = i + 1
    index[solid] = near(dots) + 5
    palette = np.vstack([np.tile(CREAM, (5, 1)), middles.round()]).astype(np.uint8)
    out = Image.fromarray(index, "P")
    out.putpalette(palette.tobytes())
    return out, bytes([0, 51, 102, 153, 204] + [255] * colours)


def on_tiles(atlas, path):
    """As on the page at twice its size: done, next, and not yet."""
    all_ = np.array(atlas.convert("RGBA"))
    pale = all_.copy()
    pale[..., :3] = ((all_[..., :3] @ np.array([0.30, 0.59, 0.11])) * 0.55 + 84)[..., None]
    step = 168
    page = Image.new("RGB", (8 * step + 24, 9 * step + 24), (255, 251, 242))
    pen = ImageDraw.Draw(page)
    for b, back in enumerate(((189, 230, 219), (255, 194, 71), (244, 241, 235))):
        for n in range(24):
            r, c = divmod(n, ACROSS)
            one = Image.fromarray((pale if b == 2 else all_)[r * SIDE : (r + 1) * SIDE, c * SIDE : (c + 1) * SIDE], "RGBA").resize((104, 104), Image.LANCZOS)
            x, y = 16 + n % 8 * step, 16 + (b * 3 + n // 8) * step
            pen.rounded_rectangle((x, y, x + 144, y + 144), 44, back)
            page.paste(one, (x + 20, y + 20), one)
    page.save(path)


def main():
    name = sys.argv[1]
    args = dict(a.split("=", 1) for a in sys.argv[2:])
    d = np.load(args["draft"])
    data = d["tri"].astype(float), d["own"], d["paint"].astype(float)
    table = SIGNS[name]
    assert len(table) == ACROSS * DOWN, f"{name} has {len(table)} signs"
    only = [int(n) for n in args.get("only", "").split(",") if n] or range(1, len(table) + 1)
    with Pool(4) as pool:
        all_ = pool.map(draw, [(data, table[n - 1]) for n in only], chunksize=1)
    sheet = np.zeros((DOWN * SIDE, ACROSS * SIDE, 4), np.uint8)
    for n, one in zip(only, all_):
        r, c = divmod(n - 1, ACROSS)
        sheet[r * SIDE : (r + 1) * SIDE, c * SIDE : (c + 1) * SIDE] = one
    out, clear = pack(sheet)
    path = os.path.join(args.get("out", "generated/signs"), f"{name}.png")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    out.save(path, optimize=True, transparency=clear)
    print(f"{path}: {os.path.getsize(path) / 1024:.1f} KB")
    if "tiles" in args:
        on_tiles(Image.open(path), args["tiles"])


if __name__ == "__main__":
    main()
