"""Sculpt the five residents of the rainforest and key their performances.

Run forest.py [target folder] to write the models and anim/<name>.txt files.
The front of every figure faces +Z. Boss grids use a coarser working scale,
restored by the root of every clip. Strides are in final, world-space cubes.
"""

from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from voxels import ASSETS, Model, Palette, Part, number, save_model

PALETTE = Palette()
ORIGIN = np.array([28, 6, 28])
X, Y, Z = np.ogrid[-28:28, -6:60, -28:28]
X, Y, Z = X + .5, Y + .5, Z + .5
A = abs(X)
SIDES = ((-1, "l"), (1, "r"))


def ball(x, y, z, w, h, d, power=2):
    return (abs((X-x)/w)**power + abs((Y-y)/h)**power + abs((Z-z)/d)**power) <= 1


def cord(*points):
    """Variable-radius capsule chain. Each knot is x, y, z, radius."""
    result = False
    for (x, y, z, r), (u, v, w, s) in zip(points, points[1:]):
        i, j, k = u-x, v-y, w-z
        t = np.clip(((X-x)*i + (Y-y)*j + (Z-z)*k) / (i*i+j*j+k*k), 0, 1)
        result = result | (((X-x-i*t)**2 + (Y-y-j*t)**2 + (Z-z-k*t)**2) <= (r+(s-r)*t)**2)
    return result


class Figure:
    def __init__(self, name, description, scale=1):
        self.model = Model(name, note=description)
        self.scale = scale
        self.pivots = {None: np.zeros(3)}
        self.clips = []

    def part(self, name, pivot, parent=None, hidden=False):
        d = np.array(pivot)
        self.pivots[name] = d
        p = Part(name, np.zeros((56, 66, 56), np.uint8), d, parent, d-self.pivots[parent], hidden)
        self.model.parts[name] = p
        return Sculpt(p)

    def clip(self, name, ticks, loop=False, stride=None, release=None):
        c = Motion(name, ticks, loop, stride, release)
        self.clips.append(c)
        return c

    def save(self, folder):
        for part in self.model.parts.values():
            pts = np.argwhere(part.grid)
            lo, hi = pts.min(0), pts.max(0)+1
            part.pivot = tuple(np.asarray(part.pivot) + ORIGIN - lo)
            part.grid = part.grid[tuple(map(slice, lo, hi))].copy()
        save_model(self.model, PALETTE, folder / (self.model.name + ".txt"))
        lines = []
        for c in self.clips:
            lines.extend(c.encode(self))
            lines.append("")
        (folder / "anim" / (self.model.name + ".txt")).write_text("\n".join(lines), encoding="utf-8", newline="\n")


class Sculpt:
    def __init__(self, part):
        self.g = part.grid

    def add(self, color, mask):
        self.g[np.broadcast_to(mask, self.g.shape)] = PALETTE.index[color]

    def paint(self, color, mask):
        self.add(color, (self.g != 0) & mask)

    def orb(self, color, *args):
        self.add(color, ball(*args))

    def tube(self, color, *knots):
        self.add(color, cord(*knots))


def pose(r=None, p=None, s=None):
    return dict((k, v) for k, v in (("pos", p), ("rot", r), ("scale", s)) if v is not None)


def bend(pitch=0, yaw=0, roll=0):
    return pose((pitch, yaw, roll))


def rise(y=0, z=0, x=0):
    return pose(p=(x, y, z))


def size(s):
    return pose(s=s)


class Motion:
    """Store sparse tracks and add neutral bookends to avoid snapping between shots."""
    def __init__(self, name, ticks, loop, stride, release):
        self.name, self.end, self.loop = name, ticks, loop
        self.stride, self.release = stride, release
        self.keys = {}

    def key(self, tick, ease="smooth", **parts):
        for name, params in parts.items():
            for channel, val in params.items():
                self.keys.setdefault((name, channel), {})[tick] = (ease, val)

    def encode(self, figure):
        def values(v):
            return " ".join(map(number, v)) if isinstance(v, (tuple, list)) else number(v)
        yield "clip " + self.name
        yield "length " + str(self.end)
        if self.loop:
            yield "loop"
        if self.stride:
            yield "stride " + number(self.stride * figure.scale)
        if self.release is not None:
            yield "event release " + str(self.release)
        if figure.scale != 1:
            self.keys.setdefault(("root", "scale"), {}).setdefault(0, ("smooth", 1))
        group = {}
        for (name, channel), data in self.keys.items():
            if name == "root":
                hidden = False
            else:
                hidden = figure.model.parts[name].hidden
            default = (0 if hidden else 1) if channel == "scale" else (0, 0, 0)
            data.setdefault(0, ("smooth", default))
            if self.name != "down":
                data.setdefault(self.end, ("smooth", data[0][1] if self.loop else default))
            for tick, (ease, val) in data.items():
                if name == "root" and channel == "scale":
                    val = tuple(x*figure.scale for x in val) if isinstance(val, tuple) else val*figure.scale
                group.setdefault((tick, ease), {}).setdefault(name, []).append(channel + " " + values(val))
        for (tick, ease), parts in sorted(group.items()):
            yield "key %d %s" % (tick, ease)
            for name, params in parts.items():
                yield "  " + name + " " + " ".join(params)


def gait(clip, feet, stride, lift):
    """Tripod or paired gait. Planted joints move exactly opposite to travel."""
    assert clip.end % 4 == 0
    # Art is presented at +52 degrees with a horizontal reflection for left.
    # Counter-rotate the distance vector to plant each foot on the world X axis.
    cosine, sine = np.cos(np.deg2rad(52)), np.sin(np.deg2rad(52))
    half, span = clip.end // 2, stride / 4
    for n, (s, limb) in enumerate(feet):
        offset = half * ((n//2 + (s < 0)) % 2)
        for t in range(clip.end + 1):
            phase = (t + offset) % clip.end
            if 0 < phase < half:
                continue
            u = (phase - half)/half
            travel = span if phase == 0 else -span * np.cos(np.pi*u)
            lift_y = 0 if phase == 0 else lift * np.sin(np.pi*u)
            step = rise(lift_y, travel*sine, travel*cosine)
            clip.key(t, "linear", **{limb: step})


def crawler():
    f = Figure("crawler", "A leaf grub. Its two hooked mandibles snap shut together.")
    body = f.part("body", (0, 7, -2))
    body.orb("h", 0, 8, -4, 8.2, 6.5, 8.5)
    body.paint("g", Y < 7)
    body.paint("C", (Y > 9) & (Z < -4))
    body.paint("B", (Z < -6) & (Z > -9))
    body.paint("G", (Z > -6) & (Z < -4) & (Y > 7))
    body.orb("y", 0, 9, -11, 3.3, 3.2, 2.6)
    for s, a in SIDES:
        body.orb("y", s*6.7, 8, -6.8, 1.75, 1.7, 1.9)
    head = f.part("head", (0, 9, 2), "body")
    head.orb("C", 0, 10, 5, 9.8, 7.6, 6.9, 2.3)
    head.paint("B", Y < 8)
    head.paint("Q", (A < 2) & (Y > 14))
    head.orb("D", 0, 7.5, 10.5, 5.7, 3.2, 2)
    head.orb("r", 0, 6.2, 11.6, 3.7, 1.5, 1.3)
    feet = []
    for s, a in SIDES:
        eye = f.part("eye_" + a, (s*6, 11, 10), "head")
        eye.orb("w", s*5.9, 11.6, 9.5, 3.5, 3.85, 2.55)
        pupil = f.part("pupil_" + a, (s*6, 11, 11), "eye_" + a)
        pupil.orb("k", s*5.9, 11.3, 10.8, 2.55, 2.8, 2.1)
        pupil.orb("w", s*6.3-.5, 12.9, 12.4, 1.05, 1, 1.1)
        antenna = f.part("feel_" + a, (s*4, 15, 5), "head")
        antenna.tube("g", (s*4, 15, 5, 1.35), (s*6, 19, 5, 1.15), (s*9, 20, 6, 1.1))
        antenna.orb("y", s*9, 20, 6, 2.05, 1.85, 1.9)
        jaw = f.part("jaw_" + a, (s*6, 7, 9), "head")
        jaw.tube("E", (s*6, 7, 9, 2.2), (s*6, 5, 13, 2), (s*3, 6, 15, 1.55), (s*2, 7, 15, 1.15))
        jaw.paint("v", Z > 12)
        jaw.paint("G", (Y < 5) & (Z > 12))
    for j, z in enumerate((-7, -1, 5)):
        for s, a in SIDES:
            limb = "foot_%s%d" % (a, j)
            feet.append((s, limb))
            foot = f.part(limb, (s*6, 5, z))
            foot.tube("g", (s*5, 6, z, 1.9), (s*9, 4, z, 1.75), (s*10, 2, z, 1.6))
            foot.orb("z", s*10, 1.7, z+.4, 2.5, 1.7, 2.35)
            foot.paint("y", Y > 1.5)

    c = f.clip("idle", 100, True)
    c.key(16, body=rise(.45), head=bend(-5, -7, 3), feel_l=bend(-20,0,17))
    c.key(28, feel_l=bend(23), feel_r=bend(-16))
    c.key(35, head=bend(2,-12,-3), jaw_l=bend(0,-21), jaw_r=bend(0,21), feel_l=bend(), feel_r=bend(26))
    c.key(41, jaw_l=bend(), jaw_r=bend())
    c.key(45, eye_l=size(1), eye_r=size(1))
    c.key(48, eye_l=size((1,.14,1)), eye_r=size((1,.14,1)))
    c.key(51, eye_l=size(1), eye_r=size(1))
    c.key(56, body=rise(-.3), head=bend(3,12,-3), feel_r=bend(-14))
    c.key(75, body=rise(.5), head=bend(-6, 7))
    c = f.clip("walk", 16, True, 10)
    gait(c, feet, 10, 1.8)
    for t, sign in ((4,1), (12,-1)):
        c.key(t, body=pose((3, -4*sign, 5*sign), (.4*sign, .65, 0)), head=bend(-5,6*sign),
              feel_l=bend(12*sign), feel_r=bend(-12*sign))
    c.key(8, body=bend(), head=bend())
    c.key(8, body=rise())
    c = f.clip("bite", 33, release=15)
    c.key(10, body=rise(.5,-2), head=bend(-18), jaw_l=bend(8,-54), jaw_r=bend(8,54),
          feel_l=bend(-42), feel_r=bend(-42))
    c.key(14, "in", body=rise(.5,2), head=pose((7,0,0), (0,0,1)), jaw_l=bend(0,-25), jaw_r=bend(0,25))
    c.key(16, "out", jaw_l=bend(0,10), jaw_r=bend(0,-10), feel_l=bend(38), feel_r=bend(38))
    c.key(21, body=rise(-.4,.5), head=bend(5), jaw_l=bend(), jaw_r=bend())
    c = f.clip("hurt", 20)
    c.key(4, "out", body=rise(.6,-1.3), head=bend(9,-28,24), feel_l=bend(48), feel_r=bend(36))
    c.key(11, body=rise(-.5), head=bend(8,-5,-4))
    c = f.clip("down", 38)
    c.key(10, "out", root=pose((0,0,48), (7,9,0)), feel_l=bend(60), feel_r=bend(60))
    c.key(14, "linear", root=pose((0,0,102), (9,17,0)))
    c.key(17, "linear", root=pose((0,0,140), (4,22.3,0)))
    c.key(19, "linear", root=pose((0,0,165), (0,23.2,0)), head=bend(-12))
    c.key(23, "out", root=pose((0,0,187), (0,24,0)))
    c.key(29, root=pose((0,0,180), (0,22,0), 1))
    c.key(38, "in", root=pose((0,0,180), (0,0,0), 0))
    return f


def pitcher():
    f = Figure("pitcher", "An amber trumpet with a springy stalk, folded leaves and a pip in the bell.")
    stem = f.part("stem", (0, 3, 0))
    stem.tube("B", (0, 2, 0, 3.2), (0, 10, -3, 2.7), (0, 16, -3, 2.25), (0, 21, 0, 2.45))
    stem.paint("C", X < -1)
    stem.orb("g", 0, 7, 0, 5.5, 4, 5.3)
    stem.paint("B", (Y < 7) & (Z > 0))
    stem.add(".", Y < 1)
    feet = []
    for s, a in SIDES:
        feet.append((s, "pad_" + a))
        pad = f.part("pad_" + a, (s*4, 4, 0))
        pad.orb("B", s*4.6, 3, 1, 5.45, 3.1, 8.65)
        pad.paint("g", Y < 2)
        pad.paint("C", (A > 4) & (Z > 3) & (Y > 2))
        pad.orb("C", s*8, 3, -4, 3.8, 2.8, 4.9)
        leaf = f.part("leaf_" + a, (s*1, 11, -3), "stem")
        leaf.tube("g", (s*1, 11, -3, 1.8), (s*6, 12, -2, 2.6),
                  (s*10, 15, -1, 2.35), (s*12, 17, -2, 1.4))
        leaf.orb("B", s*8.5, 13, -1, 4.6, 2.6, 5.8)
        leaf.paint("C", Y > 13)
        leaf.paint("R", (Y > 13) & (abs(Z+1) < 1.4))
    head = f.part("head", (0, 20, 0), "stem")
    head.orb("g", 0, 24, -2, 8, 8.35, 8)
    head.paint("B", Y > 22)
    for i in range(9):
        a = 2*np.pi*i/9
        x, y = 9*np.sin(a), 25+9*np.cos(a)
        head.orb("p", x, y, -.5, 4, 4, 3.45)
    head.paint("c", Z > 0)
    head.paint("d", (Z > 1) & (np.hypot(X, Y-25) < 10))
    head.paint("y", (Z > -4) & (np.hypot(X, Y-25) > 11))
    head.orb("C", 0, 25.5, 4, 8.85, 8, 5.5, 2.2)
    for s, a in SIDES:
        eye = f.part("eye_" + a, (s*4.6, 29, 7), "head")
        eye.orb("w", s*4.6, 29, 7.5, 2.8, 3.4, 2.2)
        pupil = f.part("pupil_" + a, (s*4.1, 29, 9), "eye_" + a)
        pupil.orb("k", s*4.1, 28.8, 8.7, 1.95, 2.65, 1.8)
        pupil.orb("w", s*4.2-.6, 30, 10, 1, 1.2, 1.2)
        head.orb("t", s*7, 25, 7, 1.7, 1.2, 1.75)
    bell = f.part("bell", (0, 23, 6), "head")
    bell.tube("F", (0, 23, 6, 3.6), (0, 23.5, 10, 4.15), (0, 24, 11, 4.25))
    bell.orb("y", 0, 24, 13, 6.55, 5.9, 2.55, 2.4)
    bell.paint("d", (Y < 22) & (Z > 12))
    bell.paint("G", (Y > 27) & (Z > 14))
    bell.add(".", (Z > 11) & (X**2+(Y-24)**2 < 3.9**2))
    bell.paint("D", (np.hypot(X, Y-24) < 4.1) & (Z < 13))
    pip = f.part("pip", (0, 24, 12), "bell", True)
    pip.orb("E", 0, 24, 12, 3.25, 3.35, 3.45)
    pip.paint("G", (A < 1) | (Y > 26))
    pip.orb("Q", 0, 26, 13, 1.5, 1.55, 1.55)

    c = f.clip("idle", 120, True)
    c.key(20, stem=bend(-4,4,-4), head=bend(-7,-15,4), leaf_l=bend(0,0,-23),
          leaf_r=bend(0,0,12), bell=size((1.05,1.05,.93)))
    c.key(37, stem=bend(5), head=bend(4,-10), leaf_l=bend(), leaf_r=bend())
    c.key(42, bell=size((.85,.85,1.09)))
    c.key(48, bell=size((1.17,1.17,.85)))
    c.key(57, bell=size(1))
    c.key(68, stem=bend(-3,-6,3), head=bend(-7,19,-8), leaf_r=bend(0,0,22))
    c.key(89, stem=bend(2), head=bend(1,13,5), leaf_r=bend())
    c = f.clip("walk", 28, True, 12)
    gait(c, feet, 12, 2)
    for t, s in ((7,1), (21,-1)):
        c.key(t, stem=pose((7,0,7*s), (0,1,0)), head=bend(-12,8*s,-11*s),
              leaf_l=bend(0,0,18*s), leaf_r=bend(0,0,18*s))
    c.key(14, stem=pose((0,0,0),(0,0,0)), head=bend())
    c = f.clip("seed", 48, release=24)
    c.key(9, stem=bend(8), head=bend(13), leaf_l=bend(0,0,25), leaf_r=bend(0,0,-25))
    c.key(19, stem=bend(-11), head=pose((-23,0,0),s=(1.14,1.14,1.04)),
          bell=size((1.2,1.2,.85)), leaf_l=bend(0,0,-35), leaf_r=bend(0,0,35),
          pip=pose(p=(0,0,1),s=.95))
    c.key(23, "in", stem=bend(4), head=pose((-32,0,0),s=.94), bell=size((.95,.95,1.28)),
          pip=pose(p=(0,0,5),s=1))
    c.key(24, "step", pip=size(0))
    c.key(29, "out", stem=bend(-15), head=bend(-28,0,9), bell=size((1.12,1.12,.76)))
    c.key(38, stem=bend(4), head=bend(5))
    c = f.clip("hurt", 25)
    c.key(5, "out", stem=bend(4,-16,16), head=bend(19,-18,27), leaf_l=bend(0,0,-46), leaf_r=bend(0,0,38))
    c.key(15, stem=bend(7,0,-3), head=bend(8,-9,-5))
    c = f.clip("down", 45)
    c.key(11, stem=bend(-6), head=bend(-10,14,8), bell=size((.8,.8,1.23)))
    c.key(25, "in", stem=pose((17,0,-14), s=(1,.65,1)), head=bend(45,0,-30),
          leaf_l=bend(0,0,55), leaf_r=bend(0,0,-55))
    c.key(31, stem=pose((14,0,-11),s=(1,.78,1)), head=bend(40,0,-26), root=size(1))
    c.key(45, "in", root=size(0))
    return f


def spark():
    f = Figure("spark", "An ember beetle. Its striped abdomen glows and a curled fuse burns to the shell.")
    body = f.part("body", (0, 8, -1))
    body.orb("n", 0, 8.6, -2.3, 7.95, 7.55, 7.55)
    body.paint("N", (Z < -3) & (Y > 9))
    body.paint("Y", (Z < -4) & (Z > -7))
    body.paint("X", (Z < -7))
    body.paint("y", (Z > -1) & (Z < 1))
    head = f.part("head", (0, 8, 3), "body")
    head.orb("n", 0, 8, 4.5, 7.7, 6, 4.9)
    for s, a in SIDES:
        eye = f.part("eye_" + a, (s*4, 9, 8), "head")
        eye.orb("X", s*3.7, 9, 8.5, 2.9, 3.15, 2.15)
        pupil = f.part("pupil_" + a, (s*3.5, 9, 9), "eye_" + a)
        pupil.orb("j", s*3.5, 9, 9.65, 2, 2.55, 1.95)
        pupil.orb("w", s*3.3-.5, 10.15, 10.9, 1, 1, 1)
        head.tube("n", (s*.95, 10.9, 9, 1.15), (s*6, 13, 8, 1.25))
        head.orb("G", s*1.6, 5, 8, 1.3, 1.8, 1.5)
        wing = f.part("fin_"+a, (s*5, 11, -1), "body")
        wing.tube("c", (s*5, 11, -1, 1.8), (s*9, 14, -3, 2.05), (s*10, 15, -6, 1.65))
        wing.paint("y", Y > 13)
    fuse = f.part("fuse", (0, 14, -3), "body")
    fuse.orb("z", 0, 15, -3, 3.25, 2.15, 3.1)
    fuse.tube("G", (0, 16, -3, 1.4), (0, 19, -4, 1.2), (0, 20, -8, 1.2))
    flame = f.part("flame", (0, 20, -8), "fuse")
    flame.orb("Y", 0, 20, -8, 2.4, 2.5, 2.55)
    flame.paint("X", Y < 21)
    flame.tube("W", (0, 20, -8, 1.3), (0, 23, -9, .95))
    feet = []
    for j, z in enumerate((-4, 3)):
        for s, a in SIDES:
            limb = "foot_%s%d" % (a, j)
            feet.append((s, limb))
            p = f.part(limb, (s*5, 5, z))
            p.tube("n", (s*4, 5, z, 1.8), (s*7, 2, z, 1.75))
            p.orb("c", s*7, 1.7, z, 2.6, 1.7, 2.7)
    hot = f.part("flash", (0, 8, -2), "body", True)
    hot.orb("Z", 0, 8, -2, 8.5, 8, 8.5)
    hot.paint("X", (Z < -3) & (Z > -7))
    hot.paint("W", (Z < -7))
    c = f.clip("idle", 56, True)
    c.key(13, body=rise(.5), head=bend(-5,13), fin_l=bend(0,0,-32), fin_r=bend(0,0,32))
    c.key(20, fin_l=bend(), fin_r=bend())
    c.key(26, body=rise(), head=bend(5), fin_l=bend(0,0,-29), fin_r=bend(0,0,29))
    c.key(39, body=rise(.55), head=bend(-5,-15))
    for t in range(7,56,7):
        c.key(t, flame=size(1.15 if t % 14 else .82), fuse=bend(-10 if t % 14 else 6))
    c = f.clip("walk", 12, True, 12)
    gait(c, feet, 12, 2.15)
    for t, s in ((3,1), (9,-1)):
        c.key(t, body=pose((9,0,7*s), (0,.8,0)), head=bend(-9,4*s),
              fin_l=bend(-35,0,-30), fin_r=bend(-35,0,30), flame=size(1.35))
    c.key(6, body=pose((4,0,0), (0,0,0)), fin_l=bend(), fin_r=bend(), flame=size(.9))
    c = f.clip("explode", 34, release=24)
    c.key(7, body=size((1.2,.8,1.22)), head=bend(-10), flame=size(1.55), flash=size(.9))
    c.key(7, root=rise())
    c.key(13, root=rise(2), body=size((1.05,1.16,1.04)), flash=size(1.06), flame=pose(p=(0,-2,3),s=1.15),
          fin_l=bend(0,0,-40), fin_r=bend(0,0,40))
    c.key(18, root=rise(.7), body=size((1.16,.86,1.14)), flash=size(.86), fuse=size(.62))
    c.key(23, "in", root=pose(p=(0,6.5,0),s=1), body=size(1.27), flash=size(1.4), fuse=size(.05))
    c.key(25, "out", root=pose(p=(0,10,0),s=.001))
    c.key(34, root=pose(p=(0,10,0),s=0))
    c = f.clip("hurt", 16)
    c.key(4, "out", body=bend(-20,-15,8), head=bend(-20), fuse=bend(45))
    c.key(9, body=bend(6,4), head=bend(6))
    c = f.clip("down", 26)
    c.key(7, "out", body=bend(-18), fuse=bend(-40), flame=size(.1))
    c.key(16, "in", body=pose((13,0,20),(0,-1.75,0),(1,.65,1)), fin_l=bend(0,0,55), fin_r=bend(0,0,-55))
    c.key(16, root=size(1))
    c.key(26, root=size(0))
    return f


def captain():
    f = Figure("captain", "A stag-armoured officer. The split shell leaves an amber target on the back.", 1.64)
    body = f.part("body", (0, 9, -2))
    body.orb("f", 0, 13, -4, 13, 10.9, 13)
    body.paint("n", Y < 9)
    body.paint("z", (Y > 8) & (Y < 10))
    body.paint("g", (Y > 11) & (Z < -6))
    body.paint("y", (Y > 16) & (Z < -9))
    for s, a in SIDES:
        shell = f.part("wing_" + a, (s*4, 19, 1), "body")
        shell.add("q", ball(s*1.5, 15, -4, 13, 11.65, 12.4, 2.4) &
                  (s*X > 0) & (Y > 12) & (Z > -12))
        shell.paint("u", (Y > 18) & (Z < -4))
        shell.paint("g", (Y < 15) | (A < 2))
        shell.paint("y", (Y < 14) | (Z < -10))
        shell.paint("z", (Y > 24) & (A < 2))
        shell.orb("G", s*12.9, 16, -6, 1.55, 1.6, 1.7)
        shell.tube("y", (s*14, 16, -4.5, 1.05), (s*13, 18, -8.5, 1.15), (s*12, 20.5, -4.5, 1.05))
    mark = f.part("mark", (0, 13, -14), "body")
    mark.orb("M", 0, 13, -13.25, 10.55, 9.65, 5.4)
    mark.paint("p", Z < -15)
    # The rolled target lip stands clear of the elytra in profile.
    mark.add("y", (abs(np.hypot(X,(Y-13)*1.13)-7.1) < 1.25) & (Z < -16) & (Z > -19))
    mark.orb("Y", 0, 13, -17, 5.45, 4.75, 3)
    mark.orb("W", 0, 13, -19, 2.55, 2.5, 1.35)
    for s, a in SIDES:
        mark.orb("p", s*9, 13, -13.4, 2.7, 5.55, 3.95)
        mark.orb("Y", s*10.5, 13, -13.4, 1.9, 3.95, 3)
        mark.orb("X", s*11.5, 13, -13.55, 1.4, 2.25, 1.6)
    head = f.part("head", (0, 16, 4), "body")
    head.orb("n", 0, 15, 7, 11.65, 10.75, 9.5, 2.3)
    head.paint("f", Y < 12)
    head.paint("z", Y < 9)
    head.add("g", ball(0, 17, 6, 13.4, 11.2, 10.65, 2.4) & (Y > 19-.39*A))
    head.paint("h", Y > 23)
    head.paint("y", (Y < 20.8-.39*A) & (Y > 19-.39*A))
    head.paint("z", (A < 2.5) & (Y > 21))
    head.paint("y", (A < 1.4) & (Y > 21))
    head.orb("G", 0, 22, 16, 3.1, 3.1, 1.75)
    head.orb("K", 0, 22, 17.25, 1.9, 1.9, 1.45)
    crest = f.part("crest", (0, 24, 12), "head")
    crest.tube("g", (0, 24, 12, 3.35), (0, 28, 15, 2.75), (0, 30, 15, 2.1))
    feet = []
    for s, a in SIDES:
        crest.tube("g", (0, 29, 15, 2.45), (s*4, 31, 14.5, 2.1), (s*5, 34, 14, 1.5))
        crest.paint("y", Y > 32)
        eye = f.part("eye_" + a, (s*5, 15, 14), "head")
        eye.orb("v", s*5.6, 15, 13, 4.6, 4.35, 3.5)
        pupil = f.part("pupil_" + a, (s*5, 15, 16), "eye_" + a)
        pupil.orb("j", s*5, 14.8, 15.25, 2.8, 3.5, 2.35)
        pupil.orb("w", s*4.85-.55, 15.75, 17.1, 1.05, 1.15, 1)
        brow = f.part("brow_" + a, (s*5, 18, 14), "head")
        brow.tube("g", (s*1.5, 16.5, 16.3, 1.7), (s*9, 20, 13, 2.15), (s*11, 20.5, 11, 1.7))
        brow.paint("y", Y > 18+.25*A)
        jaw = f.part("jaw_" + a, (s*7, 10, 11), "head")
        jaw.tube("e", (s*7, 10, 11, 3.1), (s*6, 8, 16, 2.45),
                 (s*4, 9, 18, 1.9), (s*2.5, 11, 18, 1.25))
        jaw.paint("G", Z > 15)
        jaw.paint("v", (Z > 15) & (Y > 8))
        arm = f.part("guard_" + a, (s*11, 13, 2), "body")
        arm.tube("e", (s*10, 12, 1, 2.85), (s*14, 10, 5, 3), (s*14, 7, 10, 3.45))
        arm.orb("g", s*14, 9, 7, 4.35, 5.6, 6.35, 2.3)
        arm.paint("h", (Y > 9) & (Z > 5))
        arm.paint("y", (Z < 5) & (Z > 3))
        arm.tube("z", (s*14, 7, 10, 3.1), (s*15, 10, 13, 2.1), (s*16, 14, 14, 1.15))
        arm.paint("G", Z > 11)
        arm.paint("v", (Z > 11) & (Y > 10))
    for j, z in enumerate((-10,-2,6)):
        for s, a in SIDES:
            part = "foot_%s%d" % (a, j)
            feet.append((s, part))
            foot = f.part(part, (s*8, 6, z))
            foot.tube("n", (s*7, 7, z, 2.65), (s*11.5, 5, z, 2.75), (s*12, 3, z, 2.1))
            foot.orb("f", s*12, 2.2, z, 3.5, 2.35, 3.55)
            foot.paint("z", Y < 2)
            foot.paint("y", (Z > z+1) & (Y < 4))
    rock = f.part("boulder", (0, 13, 11), "body", True)
    rock.orb("7", 0, 13, 11, 5.6, 5.4, 5.25, 2.8)
    rock.paint("8", Y > 12)
    rock.paint("9", Y > 16)
    rock.paint("3", (Z < 11) & (Y > 14))
    c = f.clip("idle", 126, True)
    c.key(24, body=rise(.6), head=bend(-3,-6), guard_l=bend(-12), guard_r=bend(6),
          jaw_l=bend(0,-10), jaw_r=bend(0,10), mark=size(1.055))
    c.key(39, head=bend(2,-9), jaw_l=bend(), jaw_r=bend())
    c.key(52, body=rise(), wing_l=bend(-9,-8,-12), wing_r=bend(-9,8,12), mark=size(.97))
    c.key(61, wing_l=bend(), wing_r=bend(), eye_l=size(1), eye_r=size(1))
    c.key(65, eye_l=size((1,.14,1)), eye_r=size((1,.14,1)))
    c.key(69, eye_l=size(1), eye_r=size(1))
    c.key(81, body=rise(.7), head=bend(-5,11,4), guard_r=bend(-15), guard_l=bend(4), mark=size(1.055))
    c.key(104, head=bend(3,9))
    c = f.clip("walk", 24, True, 12)
    gait(c, feet, 12, 2.8)
    for t, s in ((6,1), (18,-1)):
        c.key(t, body=pose((2,3*s,3*s),(.45*s,.9,0)), head=bend(-3,-3*s,-5*s),
              guard_l=bend(s*20), guard_r=bend(-s*20), crest=bend(-5))
    c.key(12, body=pose((0,0,0),(0,0,0)), head=bend(), crest=bend())
    c = f.clip("ram", 46, release=22)
    c.key(10, body=rise(-.85,-1), head=bend(13), crest=bend(24),
          guard_l=bend(-20,13), guard_r=bend(-20,-13))
    c.key(17, body=rise(-.9,-2), head=bend(18), crest=bend(31),
          wing_l=bend(-8,-12,-24), wing_r=bend(-8,12,24), mark=size(1.07))
    c.key(22, "in", body=rise(.5,5.5), head=bend(13), crest=bend(36),
          guard_l=bend(-28,22), guard_r=bend(-28,-22))
    c.key(26, "out", body=rise(1.5,2.6), head=bend(-19), crest=bend(-6),
          wing_l=bend(), wing_r=bend())
    c.key(35, body=rise(-.6), head=bend(4))
    c = f.clip("rock", 60, release=32)
    c.key(9, body=rise(-.85), head=bend(7), guard_l=bend(8,16), guard_r=bend(8,-16),
          boulder=pose(p=(-12,-10,-1),s=.05))
    c.key(17, body=rise(.5), head=bend(-3,11), guard_l=bend(-50,8),
          boulder=pose((-20,15,0),(-13,1,3),1))
    c.key(25, body=rise(1), head=bend(-9,8), guard_l=bend(-114,0,-12),
          guard_r=bend(7,-18), boulder=pose((-60,35,0),(-13,14,-6),1))
    c.key(31, "in", body=rise(.6,1), head=bend(6), guard_l=bend(-52,10),
          boulder=pose((-95,45,0),(-11,11,7),1))
    c.key(32, "step", boulder=size(0))
    c.key(37, "out", body=rise(-.8,1.75), head=bend(11), guard_l=bend(15,9))
    c.key(48, body=rise(.25), head=bend(-4))
    c = f.clip("leap", 58, release=20)
    c.key(13, root=size((1.09,.77,1.06)), head=bend(-13), wing_l=bend(-25,-15,-52),
          wing_r=bend(-25,15,52), guard_l=bend(10), guard_r=bend(10))
    c.key(20, "in", root=pose(p=(0,2,0), s=(.95,1.11,.97)), head=bend(-10),
          wing_l=bend(-16,-22,-69), wing_r=bend(-16,22,69))
    c.key(31, "out", root=pose(p=(0,13,0),s=1), head=bend(5), guard_l=bend(-19), guard_r=bend(-19))
    c.key(43, "in", root=pose(p=(0,0,0),s=1), wing_l=bend(), wing_r=bend())
    c.key(47, "out", root=size((1.12,.76,1.08)), head=bend(14))
    c.key(53, root=size((.97,1.04,.99)))
    c = f.clip("hurt", 26)
    c.key(5, "out", body=rise(.6,-1), head=bend(-21,7), mark=size(1.17),
          wing_l=bend(-7,-12,-21), wing_r=bend(-7,12,21), guard_l=bend(-24), guard_r=bend(-24))
    c.key(14, body=rise(-.6,.4), head=bend(6,-5), mark=size(.93))
    c = f.clip("down", 65)
    c.key(12, "out", body=rise(1.4), head=bend(-23), wing_l=bend(-10,-20,-60),
          wing_r=bend(-10,20,60), mark=size(1.15))
    c.key(27, "in", body=rise(-1.75), root=size((1.06,.78,1.02)), head=bend(20), mark=size(.85),
          guard_l=bend(0,-28), guard_r=bend(0,28))
    c.key(35, "out", body=rise(-1.5), head=bend(14), wing_l=bend(-10,-10,-34), wing_r=bend(-10,10,34))
    c.key(50, root=size((1.07,.72,1.03)), mark=size(.8))
    c.key(65, "in", root=size(0))
    c = f.clip("spawn", 72)
    c.key(0, root=pose(p=(0,48,0),s=.08), wing_l=bend(-16,-18,-58), wing_r=bend(-16,18,58))
    c.key(14, "out", root=pose(p=(0,28,0),s=1), head=bend(-9))
    c.key(28, "in", root=pose(p=(0,0,0),s=1))
    c.key(32, "out", root=size((1.12,.72,1.05)), head=bend(10))
    c.key(40, root=size((.95,1.05,.98)), wing_l=bend(), wing_r=bend())
    c.key(52, root=size(1), head=bend(-13), jaw_l=bend(0,-28), jaw_r=bend(0,28))
    c.key(58, "in", head=bend(3), jaw_l=bend(), jaw_r=bend())
    c = f.clip("rage", 55, True)
    c.key(0, head=bend(5), wing_l=bend(-6,-7,-20), wing_r=bend(-6,7,20),
          guard_l=bend(-13,12), guard_r=bend(-13,-12), mark=size(1.06))
    c.key(15, body=rise(.7), head=bend(0,5), mark=size(1.13), crest=bend(10),
          jaw_l=bend(0,-15), jaw_r=bend(0,15), wing_l=bend(-9,-10,-28), wing_r=bend(-9,10,28))
    c.key(25, body=rise(), head=bend(7), jaw_l=bend(), jaw_r=bend(), mark=size(1.02))
    c.key(42, body=rise(.65), head=bend(0,-6), mark=size(1.12))
    # Raised gold eyebrow blades accent the frenzy without obscuring the target.
    c.key(0, brow_l=bend(0,0,-13), brow_r=bend(0,0,13), pupil_l=size(1.1), pupil_r=size(1.1))
    c.key(28, brow_l=bend(0,0,-21), brow_r=bend(0,0,21), pupil_l=size(.76), pupil_r=size(.76))
    return f


def old_tree():
    f = Figure("old_tree", "The elder idol. Sap runs from the roots through the breast seal and up the antlers.", 2)
    feet = []
    for s, a in SIDES:
        foot = f.part("root_" + a, (s*5, 6, 0))
        feet.append((s, "root_" + a))
        foot.orb("E", s*6, 4, 0, 5.65, 4.45, 7, 2.55)
        for x, z in ((2,8), (7,11), (12,6), (12,-5), (5,-9)):
            foot.tube("E", (s*5,7,0,2.9), (s*x,2,z,2.3), (s*(x+1),1,z+1,1.25))
        foot.paint("D", Y < 2)
        foot.paint("F", (Y > 4) & (abs(X-.3*Z) % 5 < 2))
        foot.paint("B", (Y > 3) & (A > 9))
        foot.paint("C", (Y > 4) & (A > 11))
        foot.add(".", Y < 0)
    trunk = f.part("trunk", (0, 5, 0))
    trunk.tube("E", (0, 9, 0, 8.7), (0, 16, -.5, 8.2), (0, 25, 0, 9.5))
    trunk.add(".", Y < 5)
    for s, a in SIDES:
        trunk.tube("F", (s*8, 4, 5, 2.4), (s*6, 11, 4, 2.25),
                   (s*7, 18, 4, 2), (s*9, 23, 3, 2.5))
        trunk.tube("D", (s*8, 7, -4, 2.8), (s*6, 14, -5, 2.85), (s*8, 23, -4, 2))
        trunk.tube("F", (s*3, 5, -6, 2.25), (s*4, 11, -6, 1.95), (s*3, 20, -7, 1.9))
    trunk.paint("D", (Z < 0) & (np.hypot(X,Y-16) < 3.8))
    trunk.paint("z", (Z < -6) & (np.hypot(X,Y-16) < 2.2))
    trunk.paint("B", (Y > 22) & (Z < -3))
    trunk.paint("C", (Y > 24) & (Z < -4))
    # A carved heartwood ring. The live heart and grooves are separate pieces.
    seal = f.part("seal", (0, 14, 7), "trunk")
    seal.orb("D", 0, 14, 7, 6.85, 6.85, 2.7, 2.25)
    seal.paint("F", Z > 8)
    radius = np.hypot(X,Y-14)
    seal.paint("G", (radius > 4.5) & (radius < 6.3) & (Z > 7))
    seal.paint("g", (radius < 4.3) & (Z > 7))
    seal.add("R", ((A+abs(Y-14)) < 3.3) & (Z > 8) & (Z < 11))
    core = f.part("heart", (0, 14, 9), "seal", True)
    core.orb("X", 0, 14, 9, 3.55, 3.55, 2.15)
    core.paint("W", (A+abs(Y-14)) < 2.4)
    for s, a in SIDES:
        vein = f.part("sap_" + a, (s*4, 6, 5), "trunk", True)
        vein.tube("X", (s*7, 4, 7, 1.3), (s*6, 8, 6, 1.25),
                  (s*3, 10, 8.6, 1.2), (s*1.25, 13, 9.5, 1))
        vein.paint("W", Y < 6)
        side = f.part("branch_" + a, (s*3, 16, 7.5), "trunk", True)
        side.tube("X", (s*2, 15, 9, 1.2), (s*6, 18, 7, 1.2),
                  (s*8, 19, 5, 1.25), (s*10, 22, 3, 1.3))
        arm = f.part("arm_" + a, (s*9, 21, 0), "trunk")
        arm.tube("E", (s*8, 21, -1, 3.9), (s*13, 18, -2, 3.65), (s*14, 13, 0, 3.6))
        arm.paint("F", (Z > 0) & (A < 14))
        arm.orb("A", s*12, 21, -1.5, 5.1, 4.65, 5.65)
        arm.paint("B", (Y > 21) | ((A > 15) & (Y > 19)))
        arm.paint("C", Y > 23)
        arm.orb("D", s*13, 17, 1, 2, 2.3, 1.35)
        arm.orb("G", s*13, 17, 2, 1.1, 1.4, 1.1)
        fist = f.part("fist_" + a, (s*14, 14, 0), "arm_" + a)
        fist.orb("E", s*14, 10, 3, 4.7, 5.45, 5.5, 2.4)
        fist.orb("7", s*14, 14, 1.5, 5.2, 2.85, 5.45, 3.4)
        fist.paint("8", (Y > 14) & (Y < 16))
        fist.paint("z", (Y > 12) & (Y < 14))
        for j in range(3):
            fist.orb("F", s*(11.5+j*2.75), 9, 7, 1.75, 3.2, 2.25)
        fist.orb("E", s*10, 10, 4.5, 2.15, 2.55, 2.6)
        fist.paint("D", Y < 7)
        cuff = f.part("band_" + a, (s*14, 14, 1.5), "fist_" + a, True)
        cuff.orb("X", s*14, 14, 1.5, 5.45, 1.45, 5.8, 3.4)
        cuff.paint("W", Z > 5)
    head = f.part("head", (0, 23, 0), "trunk")
    head.orb("E", 0, 29, 0, 11.05, 9.6, 9.65, 3.25)
    head.paint("F", (A < 8) & (Z > 4))
    head.paint("D", (Y < 25) | ((A < 2) & (Z < 0)))
    head.paint("E", (Y < 30) & (A > 4) & (Z > 2))
    for s, a in SIDES:
        head.tube("D", (s*9.4, 24, -4, 1.6), (s*10.25, 28, -2, 1.65), (s*10, 34, -2.5, 1.9))
        head.tube("F", (s*9.4, 24, 3, 1.85), (s*10.5, 29, 2, 1.6), (s*10, 34, 3.5, 1.8))
        head.orb("z", s*10.5, 28, 3.5, 1.8, 1.95, 2.1)
        head.orb("G", s*11.5, 28, 3.5, 1.35, 1.35, 1.4)
        head.tube("B", (s*11, 36, 2, 1.75), (s*11, 32, 4, 1.4), (s*10, 30, 6, 1.3))
    head.orb("D", 0, 25, 8.7, 4.6, 1.55, 1.75)
    head.orb("F", 0, 28, 10, 2.4, 2.95, 2.8)
    head.paint("G", (Y > 28) & (Z > 11))
    head.orb("A", 0, 36, -.5, 12, 5, 10.8)
    head.paint("B", Y > 36)
    head.paint("C", Y > 39)
    head.orb("F", -11, 29, -3.5, 3.65, 1.55, 3.2)
    head.orb("G", -11, 30, -3.5, 3.5, 1.2, 3.15)
    head.orb("F", -10, 26, -5.5, 2.8, 1.5, 2.7)
    head.orb("G", -10, 27, -5.5, 2.5, 1.1, 2.4)
    for s, a in SIDES:
        eye = f.part("eye_" + a, (s*5.5, 30, 9), "head")
        eye.orb("D", s*5, 30, 8.4, 4.5, 4.45, 2.1)
        eye.orb("n", s*5, 30, 9, 3.9, 3.55, 2.15)
        iris = f.part("iris_" + a, (s*5, 30, 10), "eye_" + a)
        iris.orb("R", s*5, 30, 10.5, 2.45, 2.5, 1.5)
        iris.orb("Q", s*5-.45, 30.5, 11.2, 1.15, 1.7, 1.1)
        brow = f.part("brow_" + a, (s*4, 33, 9), "head")
        brow.tube("A", (s*1.5, 32, 10.25, 2.15), (s*7, 34, 9.25, 2.45),
                  (s*11, 35, 7, 1.45))
        brow.paint("B", Y > 33)
        brow.paint("C", Y > 34)
        beard = f.part("whisker_" + a, (s*1.5, 27, 10), "head")
        beard.tube("G", (s*1.5, 26, 10.3, 1.6), (s*5.3, 24.5, 10, 2.25),
                  (s*8.4, 24, 8, 1.8), (s*10, 26, 7.5, 1.1))
        beard.paint("v", Y > 24)
        beard.tube("G", (s*3, 24, 9, 1.6), (s*2, 21, 9.3, 1.75), (s*1, 19, 9.5, 1))
        beard.paint("v", (Y < 23) & (A > 2))
        branch = f.part("horn_" + a, (s*6, 35, -2), "head")
        branch.tube("E", (s*6, 35, -2, 3.7), (s*11, 40, -2, 2.6),
                    (s*12, 45, -3, 1.85), (s*10.5, 48, -2, 1.45))
        branch.tube("F", (s*10, 39, -2, 2.35), (s*15, 40, -1, 1.95), (s*17, 43, 0, 1.45))
        branch.paint("G", Y > 47)
        branch.paint("B", (Y < 38) & (Z < 0))
        leaf = f.part("canopy_" + a, (s*14, 43, 0), "horn_" + a)
        leaf.orb("A", s*15.5, 43.5, -.5, 4.85, 3.4, 5.5)
        leaf.orb("B", s*11, 46, -2, 5.7, 3.9, 5.4)
        leaf.orb("B", s*15, 45, 1, 3.5, 3.25, 4.5)
        leaf.paint("C", Y > 46)
        leaf.orb("t", s*16, 45, 4.7, 1.85, 1.8, 1.55)
        leaf.orb("y", s*16, 45, 5.75, 1.1, 1.15, 1.2)
        rune = f.part("rune_" + a, (s*7, 34, 0), "horn_" + a, True)
        rune.tube("X", (s*4.5, 30, 11.5, 1.4), (s*8, 32, 9, 1.2),
                  (s*10, 35, 6, 1.15), (s*10, 38, 2, 1.3), (s*12, 42, 0, 1.3))
        rune.paint("W", Y < 33)
    crown = f.part("crown", (0, 36, 0), "head")
    crown.orb("B", 0, 40, -3, 8.8, 6.35, 7.15)
    crown.orb("B", -2, 42, 1, 6.3, 5.75, 6.5)
    crown.orb("B", 5, 40, 2, 5.4, 4.7, 5.6)
    crown.paint("C", Y > 43)
    crown.orb("t", -3, 43, 6.8, 2.25, 2.1, 1.55)
    crown.orb("y", -3, 43, 7.85, 1.3, 1.35, 1.15)
    crown.tube("B", (0, 45, 0, 1.7), (1, 50, 0, 1.25))
    crown.tube("C", (1, 49, 0, 1.35), (5, 51, 0, 1.7))
    crown.tube("C", (1, 49, 0, 1.35), (-3, 50, 0, 1.55))
    # A lashing vine and seed buds appear only while the corresponding attack plays.
    vine = f.part("vine", (-14, 10, 6), "fist_l", True)
    vine.tube("B", (-14,10,6,1.9), (-18,13,10,1.75), (-18,18,11,1.5), (-14,21,11,1.3),
              (-11,18,11,1.05), (-13,16,11,1.05))
    vine.paint("C", Z > 9)
    vine.orb("R", -19, 18, 11, 3.4, 2.1, 1.65)
    vine.orb("R", -13, 21, 11, 1.9, 1.65, 1.48)
    for i in range(3):
        bud = f.part("bud_" + str(i), (0, 14, 9), "seal", True)
        bud.orb("n", 0, 14, 10, 2.5, 2.35, 2.45)
        bud.paint("Y", Z > 10)
        bud.orb("X", 0, 16, 10, 1.2, 1.35, 1.3)
    elder_moves(f, feet)
    return f


def elder_moves(f, feet):
    c = f.clip("idle", 156, True)
    c.key(26, trunk=rise(.45), head=bend(-2,-9,2), arm_l=bend(7), arm_r=bend(-6),
          whisker_l=bend(-9), whisker_r=bend(-7), crown=bend(3,0,-4))
    c.key(49, trunk=rise(), head=bend(4,-12), iris_l=rise(0,0,-.7), iris_r=rise(0,0,-.7),
          canopy_l=bend(8,0,7), canopy_r=bend(7,0,4))
    c.key(66, eye_l=size(1), eye_r=size(1), arm_l=bend(), arm_r=bend())
    c.key(72, eye_l=size((1,.14,1)), eye_r=size((1,.14,1)), head=bend(5))
    c.key(79, eye_l=size(1), eye_r=size(1))
    c.key(101, trunk=rise(.65), head=bend(-5,13,-2), arm_l=bend(-6), arm_r=bend(6),
          iris_l=rise(0,0,.65), iris_r=rise(0,0,.65), crown=bend(-4,0,5),
          canopy_l=bend(-6,0,-5), canopy_r=bend(-7,0,-6))
    c.key(116, whisker_l=bend(12), whisker_r=bend(12))
    c.key(132, head=bend(2,7), whisker_l=bend(-7), whisker_r=bend(-7))


    c = f.clip("walk", 48, True, 15)
    gait(c, feet, 15, 3.25)
    for t, s in ((12,1), (36,-1)):
        c.key(t, trunk=pose((2,5*s,3*s),(.8*s,1,0)), head=bend(-4,-7*s,-5*s),
              arm_l=bend(s*19), arm_r=bend(-s*19), crown=bend(0,0,-7*s))
        c.key(t+5, canopy_l=bend(5,0,-8*s), canopy_r=bend(5,0,-8*s))
    c.key(24, trunk=pose((0,0,0),(0,0,0)), head=bend(), crown=bend())
    c = f.clip("quake", 72, release=35)
    c.key(10, trunk=rise(-.5), arm_l=bend(2,0,-18), arm_r=bend(2,0,18), head=bend(6))
    c.key(24, trunk=rise(.65), arm_l=bend(-112,0,-17), arm_r=bend(-112,0,17),
          head=bend(-8), fist_l=bend(25), fist_r=bend(25), band_l=size(1), band_r=size(1))
    c.key(28, arm_l=bend(-123,0,-14), arm_r=bend(-123,0,14), head=bend(-12))
    c.key(28, fist_l=rise(), fist_r=rise())
    c.key(35, "in", trunk=pose((8,0,0), (0,-1.4,0), (1.03,.84,1.03)),
          arm_l=bend(-12), arm_r=bend(-12), fist_l=pose((0,0,0), (0,-4,0)),
          fist_r=pose((0,0,0), (0,-4,0)), head=bend(7))
    c.key(39, "out", trunk=pose((6,0,0),(0,-1.3,0),(1.04,.89,1.04)),
          head=bend(15), crown=bend(15), canopy_l=bend(12), canopy_r=bend(12))
    c.key(46, arm_l=bend(-9), arm_r=bend(-9), band_l=size(.05), band_r=size(.05),
          fist_l=rise(), fist_r=rise(),
          head=bend(3), crown=bend(-8), canopy_l=bend(-7), canopy_r=bend(-7))
    c.key(58, trunk=pose((-2,0,0),(0,.25,0),1), head=bend(-4))
    c = f.clip("swarm", 71, release=39)
    c.key(14, arm_l=bend(-25,28), arm_r=bend(-25,-28), head=bend(8),
          trunk=bend(4), heart=size(.98))
    c.key(29, arm_l=bend(-35,45), arm_r=bend(-35,-45), head=bend(11),
          eye_l=size((1,.4,1)), eye_r=size((1,.4,1)), heart=size(1.3))
    c.key(39, "out", trunk=bend(-6), head=bend(-9), arm_l=bend(-73,-19,-5),
          arm_r=bend(-73,19,5), heart=size(.82), eye_l=size(1), eye_r=size(1))
    for i in range(3):
        x = i-1
        bud = "bud_" + str(i)
        c.key(20+i, **{bud:size(0)})
        c.key(31+i, **{bud:pose(p=(x*6,2,5),s=1.15)})
        c.key(38+i, "out", **{bud:pose(p=(x*9,6 if x else 13,10),s=1.42)})
        c.key(46+i, "out", **{bud:pose(p=(x*12,10 if x else 16,17),s=0)})
    c.key(53, trunk=bend(3), head=bend(4), heart=size(.05))
    c = f.clip("cage", 68, release=37)
    c.key(13, trunk=bend(-2,-7), head=bend(2,-12,-6), arm_l=bend(-28,-23), arm_r=bend(7))
    c.key(25, arm_l=bend(-55,-11), fist_l=bend(37), vine=pose((16,0,0),(0,0,1),1.18), band_l=size(1))
    c.key(32, arm_l=bend(-72), fist_l=bend(50), vine=pose((26,0,0), (0,0,3),1.75), trunk=bend(-4,-7))
    c.key(37, "in", arm_l=bend(-55,21), fist_l=bend(22), vine=pose((32,0,0), (0,0,9), 1.7),
          head=bend(7,13), trunk=bend(7,9), arm_r=bend(10,-14))
    c.key(44, "out", arm_l=bend(-42,15), fist_l=bend(5),
          vine=pose((72,0,0), (0,0,21), 0), band_l=size(.1))
    c.key(56, trunk=bend(-1), head=bend(-2))


    c = f.clip("charge", 104, release=78)
    c.key(18, head=bend(9), trunk=rise(-.8), arm_l=bend(-12,11), arm_r=bend(-12,-11),
          eye_l=size((1,.22,1)), eye_r=size((1,.22,1)))
    c.key(45, trunk=rise(.45), head=bend(-4), arm_l=bend(-32,-8), arm_r=bend(-32,8),
          eye_l=size(1), eye_r=size(1))
    c.key(66, trunk=rise(.8), head=bend(-8), arm_l=bend(-68,-19,-7), arm_r=bend(-68,19,7))
    c.key(78, trunk=rise(.95), head=bend(-13), arm_l=bend(-87,-27,-8), arm_r=bend(-87,27,8),
          crown=bend(-7), whisker_l=bend(-27), whisker_r=bend(-27))
    # From root tips to brow, growth follows the local anchor of each stroke.
    for i, part in enumerate(("sap_l","sap_r","heart","branch_l","branch_r",
                              "band_l","band_r","rune_l","rune_r")):
        start = 6+i*7
        c.key(start, **{part:size(0)})
        c.key(start+10, "out", **{part:size(1.03)})
        c.key(78, **{part:size(1.13 if part == "heart" else 1)})
        c.key(85, **{part:size(1)})
        c.key(98, **{part:size(0)})
    c.key(86, trunk=rise(-.5), head=bend(5), arm_l=bend(-33), arm_r=bend(-33))
    c = f.clip("exhaust", 100, release=23)
    c.key(8, trunk=bend(-6), head=bend(-8), arm_l=bend(-51), arm_r=bend(-51), heart=size(.78))
    c.key(23, "in", trunk=pose((13,0,0), (0,-1.25,0),(1.08,.63,1.07)), head=bend(22,7,-6),
          eye_l=size((1,.1,1)), eye_r=size((1,.1,1)), arm_l=bend(-13), arm_r=bend(-13), heart=size(.04))
    c.key(29, "out", trunk=pose((10,0,0), (0,-1,0),(1.03,.72,1.03)), head=bend(10,6,-6),
          crown=bend(14), canopy_l=bend(22), canopy_r=bend(23))
    c.key(42, trunk=pose((12,0,0), (0,-1,0),(1.06,.68,1.05)), head=bend(17,2,-4),
          crown=bend(-4), canopy_l=bend(-6), canopy_r=bend(-5))
    c.key(60, trunk=pose((11,0,0), (0,-1,0),(1.06,.7,1.05)), head=bend(14,2,-4))
    c.key(77, trunk=pose((12,0,0), (0,-1,0),(1.06,.68,1.05)), head=bend(17,2,-4),
          eye_l=size((1,.1,1)), eye_r=size((1,.1,1)), arm_l=bend(-11), arm_r=bend(-11))
    c.key(92, trunk=pose((-2,0,0), (0,.35,0),1), head=bend(-6), eye_l=size(1), eye_r=size(1))
    c = f.clip("hurt", 31)
    c.key(5, "out", trunk=bend(-7,4), head=bend(-13,6,5), arm_l=bend(-16), arm_r=bend(-16),
          iris_l=size(1.19), iris_r=size(1.19))
    c.key(10, canopy_l=bend(22), canopy_r=bend(23), crown=bend(21))
    c.key(16, trunk=bend(3,-2), head=bend(6,-2,-2), canopy_l=bend(-12), canopy_r=bend(-11), crown=bend(-9))
    c = f.clip("down", 82)
    c.key(13, "out", trunk=bend(-7), head=bend(-11), arm_l=bend(-51), arm_r=bend(-51), heart=size(1.23))
    c.key(31, "in", trunk=pose((12,0,0),(0,-1,0),(1.06,.68,1.04)),
          head=bend(18), arm_l=bend(-9), arm_r=bend(-9), heart=size(.05),
          eye_l=size((1,.1,1)), eye_r=size((1,.1,1)))
    c.key(37, "out", head=bend(12), canopy_l=bend(12), canopy_r=bend(11))
    c.key(46, root=size(1), crown=rise(2), canopy_l=rise(3,-1,-2), canopy_r=rise(3,1,2))
    c.key(65, trunk=pose((16,0,0),(0,-1.45,0),(1.09,.48,1.04)), canopy_l=rise(-12,0,-8),
          canopy_r=rise(-14,1,8), crown=rise(-9))
    c.key(82, "in", root=size(0))
    c = f.clip("spawn", 92)
    c.key(0, root=size((.65,.02,.7)), head=bend(17), eye_l=size((1,.14,1)), eye_r=size((1,.14,1)),
          canopy_l=size(.2), canopy_r=size(.2), crown=size(.25))
    c.key(25, "out", root=size((1.02,.65,1.04)), head=bend(10))
    c.key(46, root=size((.96,1.05,.97)), head=bend(-11), arm_l=bend(-27), arm_r=bend(-27),
          eye_l=size(1), eye_r=size(1), heart=size(1.05), crown=size(1.2))
    c.key(57, root=size((1.03,.97,1.03)), canopy_l=size(1.12), canopy_r=size(1.15),
          crown=size(.96), head=bend(4))
    c.key(70, root=size(1), head=bend(-3), heart=size(.05))
    c = f.clip("rage", 74, True)
    c.key(0, heart=size(.82), sap_l=size(1), sap_r=size(1), arm_l=bend(-18),
          arm_r=bend(-18), head=bend(4), iris_l=size(1.14), iris_r=size(1.14))
    c.key(22, heart=size(1.14), trunk=rise(.7), head=bend(-3,-6), branch_l=size(1),
          branch_r=size(1), arm_l=bend(-33), arm_r=bend(-33))
    c.key(38, trunk=rise(-.3), heart=size(.78), head=bend(5), arm_l=bend(-13), arm_r=bend(-13))
    c.key(55, trunk=rise(.55), heart=size(1.11), head=bend(-2,6), band_l=size(.95), band_r=size(.95))


if __name__ == "__main__":
    destination = Path(sys.argv[1] if len(sys.argv) > 1 else ASSETS)
    (destination / "anim").mkdir(parents=True, exist_ok=True)
    for make in (crawler, pitcher, spark, captain, old_tree):
        make().save(destination)
