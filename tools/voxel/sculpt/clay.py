"""Helpers for shaping models with formulas and small pictures made of letters.

Everything is written in one shared space per model: x to the right, y up, z towards the viewer, the middle of the
tile on the ground at (0, 0, 0). Cube i fills i to i + 1, so the mirror of cube i is cube -1 - i.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from voxels import ASSETS, Model, Palette, Part, load_model, save_model  # noqa: E402

PAL = Palette()
N, LOW = 72, 10  # cubes per side of the working space; x and z run from -36, y from -10
X, Y, Z = np.meshgrid(np.arange(N) - 36 + 0.5, np.arange(N) - LOW + 0.5, np.arange(N) - 36 + 0.5, indexing="ij")
R = np.hypot(X, Z)
TURN = np.degrees(np.arctan2(X, Z))  # 0 = front, +90 = the character's left


def noise(seed, *axes):
    """The same number between 0 and 1 for the same cube every time."""
    v = np.full(X.shape, seed * 374761393 % 2**31, np.int64)
    for a, k in zip(axes or (X, Y, Z), (668265263, 2147483647, 1274126177)):
        v = (v ^ (np.floor(a).astype(np.int64) * k)) * 1103515245 % 2**31
    v ^= v >> 13
    return ((v * 48271) % 2147483647) / 2147483647


def ball(cx, cy, cz, rx, ry, rz, power=2.0):
    return (abs((X - cx) / rx) ** power + abs((Y - cy) / ry) ** power + abs((Z - cz) / rz) ** power) <= 1


def box(x0, x1, y0, y1, z0, z1):
    """Whole cubes, both ends included."""
    return (X > x0) & (X < x1 + 1) & (Y > y0) & (Y < y1 + 1) & (Z > z0) & (Z < z1 + 1)


def curve(v, *points):
    """Straight lines through (v, value) points."""
    xs, ys = zip(*points)
    return np.interp(v, xs, ys)


def tube(points, radii):
    """A bent rod through points; one radius for each."""
    out = np.zeros(X.shape, bool)
    for (a, b, ra, rb) in zip(points, points[1:], radii, radii[1:]):
        a, b = np.array(a, float), np.array(b, float)
        d = b - a
        t = np.clip(((X - a[0]) * d[0] + (Y - a[1]) * d[1] + (Z - a[2]) * d[2]) / max(d @ d, 1e-9), 0, 1)
        r = ra + (rb - ra) * t
        out |= (X - a[0] - d[0] * t) ** 2 + (Y - a[1] - d[1] * t) ** 2 + (Z - a[2] - d[2] * t) ** 2 <= r * r
    return out


def pick(value, *steps):
    """pick(v, 'a', 0.3, 'b', 0.7, 'c'): a below 0.3, b below 0.7, else c."""
    out = np.full(X.shape, PAL.index[steps[0]], np.uint8)
    for limit, c in zip(steps[1::2], steps[2::2]):
        out[value >= limit] = PAL.index[c]
    return out


class Clay:
    def __init__(self, name, pivot, parent=None, hidden=False):
        self.name, self.pivot, self.parent, self.hidden = name, np.array(pivot, float), parent, hidden
        self.g = np.zeros((N, N, N), np.uint8)

    def add(self, mask, colour):
        self.g = np.where(mask, self._c(colour), self.g)
        return self

    def under(self, mask, colour):
        self.g = np.where(mask & (self.g == 0), self._c(colour), self.g)
        return self

    def paint(self, mask, colour):
        self.g = np.where(mask & (self.g > 0), self._c(colour), self.g)
        return self

    def cut(self, mask):
        self.g[mask] = 0
        return self

    def _c(self, colour):
        return PAL.index[colour] if isinstance(colour, str) else colour

    @property
    def full(self):
        return self.g > 0

    def dots(self, cubes, colour):
        for x, y, z in cubes:
            self.g[x + 36, y + LOW, z + 36] = PAL.index[colour] if colour != "." else 0
        return self

    def picture(self, rows, x0, top, z=None, lift=0, back=False):
        """Paint letters on the front (or back). First row at height `top`, first letter at x0.
        z=None colours the outermost cube there, lift=1 lays a new cube on top of it; z=5 puts cubes at depth 5."""
        for j, row in enumerate(rows):
            for i, c in enumerate(row):
                if c in ". ":
                    continue
                x, y = x0 + i, top - j
                if z is None:
                    line = np.nonzero(self.g[x + 36, y + LOW])[0]
                    if not len(line):
                        continue
                    k = (line[0] - lift) if back else (line[-1] + lift)
                else:
                    k = z + 36
                self.g[x + 36, y + LOW, k] = 0 if c == "x" else PAL.index[c]
        return self

    def picture_side(self, rows, z0, top, x, step=1):
        """Letters on a plane that faces sideways: columns run along z."""
        for j, row in enumerate(rows):
            for i, c in enumerate(row):
                if c not in ". ":
                    self.g[x + 36, top - j + LOW, z0 + i * step + 36] = 0 if c == "x" else PAL.index[c]
        return self

    def picture_top(self, rows, x0, z0, y=None, lift=0):
        """Letters seen from above, the first row farthest away."""
        for j, row in enumerate(rows):
            for i, c in enumerate(row):
                if c in ". ":
                    continue
                x, z = x0 + i, z0 + j
                if y is None:
                    line = np.nonzero(self.g[x + 36, :, z + 36])[0]
                    if not len(line):
                        continue
                    k = line[-1] + lift
                else:
                    k = y + LOW
                self.g[x + 36, k, z + 36] = 0 if c == "x" else PAL.index[c]
        return self

    def skin(self):
        """Cubes with at least one open side."""
        f = np.pad(self.full, 1)
        inside = f[2:, 1:-1, 1:-1] & f[:-2, 1:-1, 1:-1] & f[1:-1, 2:, 1:-1] & f[1:-1, :-2, 1:-1] & f[1:-1, 1:-1, 2:] & f[1:-1, 1:-1, :-2]
        return self.full & ~inside

    def tidy(self, least=1):
        """Drop cubes that touch nothing."""
        f = np.pad(self.full, 1).astype(int)
        n = f[2:, 1:-1, 1:-1] + f[:-2, 1:-1, 1:-1] + f[1:-1, 2:, 1:-1] + f[1:-1, :-2, 1:-1] + f[1:-1, 1:-1, 2:] + f[1:-1, 1:-1, :-2]
        self.g[n < least] = 0
        return self


def build(name, clays, note):
    model = Model(name, note=note)
    where = {c.name: c.pivot for c in clays}
    for c in clays:
        filled = np.argwhere(c.g)
        lo, hi = filled.min(0), filled.max(0) + 1
        corner = lo - np.array([36, LOW, 36])
        base = where[c.parent] if c.parent else np.zeros(3)
        model.parts[c.name] = Part(c.name, c.g[lo[0]:hi[0], lo[1]:hi[1], lo[2]:hi[2]], c.pivot - corner, c.parent, c.pivot - base, c.hidden)
    return model


def write(model, folder=ASSETS):
    save_model(model, PAL, os.path.join(folder, model.name + ".txt"))
    print("%-16s %2d parts %6d cubes" % (model.name, len(model.parts), model.count()))


def soft(seed, size, y=False):
    """Smooth patches about `size` cubes wide, between 0 and 1."""
    rng = np.random.default_rng(seed)
    k = int(np.ceil(N / size)) + 2
    g = rng.random((k, k, k))
    u, v, w = X / size + 36 / size, (Y + LOW) / size * (1 if y else 0.001), Z / size + 36 / size
    i, j, l = (np.floor(a).astype(int) for a in (u, v, w))
    fu, fv, fw = (a - np.floor(a) for a in (u, v, w))
    fu, fv, fw = (t * t * (3 - 2 * t) for t in (fu, fv, fw))
    out = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                out = out + g[i + a, j + b, l + c] * (fu if a else 1 - fu) * (fv if b else 1 - fv) * (fw if c else 1 - fw)
    return out


def single(name, clay, note):
    clay.name = "main"
    write(build(name, [clay], note))
