"""Kiln lamps. Their inset gold seams light up one vessel at a time.

All three are seen from +Z. When a lamp is chosen, merge only the wick_ parts
of its looping wick clip over the current pose. The highlighted seams move
with the glaze and the flame rides above the silhouette.
"""

import math

import numpy as np

from forms import COORD, save
from forest import bend, pose, rise, size
from timepieces import Rig


SIDES = ((-1, "l"), (1, "r"))


def finish(a):
    order = {"idle": 0, "walk": 1, "hurt": 3, "down": 4, "wick": 5}
    a.actions.sort(key=lambda c: order.get(c.name, 2))
    for c in a.actions:
        if ("root", "scale") not in c.keys:
            c.key(0, root=size(1))
    save(a.name, list(a.parts.values()),
         "Face +Z. When lit, overlay only the wick_ parts from the wick loop.",
         ["\n".join(c.encode(a)) for c in a.actions])


def target(a, host, rim, seam, fork, sky, carrier):
    """Set a dark chip in the lip, a forked seam, and a single floating spark."""
    x, y, z = rim
    base = a.parts[host]
    notch = [(x-1.75, y+.61, z-.5), (x, y-1.88, z+.61), (x+1.44, y+.92, z-.17)]
    base.path("P", notch, (1.01, 1.47, 1.16))
    base.line("e", (x, y-1.74, z+1), (x-.13, y+.53, z+.23), 1.15, 1.68)
    mark = a.form("wick_notch", x, y, z+.7, host, True)
    mark.path("0", [(u, v, w+.96) for u, v, w in notch], (1.04, 1.39, 1.16))
    mark.line("X", (x, y-1.72, z+2), (x-.1, y+.56, z+1.51), 1.2, 1.84)
    mark.orb("W", (x, y-.31, z+3.02), 1.12)
    trace = a.form("wick_line", *seam[len(seam)//2], host, True)
    trace.path("y", seam, .97)
    trace.path("X", [(u, v+.17, w+.56) for u, v, w in seam], .86)
    trace.path("X", fork, .89)
    trace.orb("X", fork[-1], 1.06)
    u, v, w = sky
    flame = a.form("wick_spark", u, v, w, carrier, True)
    flame.orb("y", (u, v, w), (2.96, 2.83, 2.29))
    flame.path("0", [(u+.18, v-.7, w), (u-.9, v+1.61, w),
                     (u+1.38, v+5.95, w)], (2.69, 2.11, .68))
    flame.line("X", (u, v-.42, w+.91), (u+.43, v+2.24, w+1), 2.22, .94)
    flame.orb("W", (u, v-1, w+2.23), (1.36, 1.52, .95))
    ember = a.form("wick_ember", u, v, w, carrier, True)
    ember.orb("X", (u-3.35, v+2.6, w), 1.12)
    ember.orb("0", (u+3.77, v+.86, w), 1.06)
    c = a.clip("wick", 52, True)
    for t, k, s in ((0, .13, 1), (11, 1, 1.08), (19, -.42, .97),
                    (30, .71, 1.04), (43, -1, .96)):
        c.key(t, wick_spark=pose((0, 0, -8*k), (.36*k, 1.17*k, 0), (s, 1+.11*k, s)),
              wick_line=size(1), wick_notch=size(1.06+.094*k))
    for t, f, k in ((0, -1, .81), (9, 1.54, .92), (15, 3.49, 0), (16, -2, 0),
                    (23, 0, 1), (36, 3.78, 0), (38, -2, 0), (46, -.73, .82)):
        c.key(t, wick_ember=pose((0, 0, 11*f), (0, f, 0), k))


def blink(c, centre, duration=4, name="eyes"):
    for t, k in ((centre-duration, 1), (centre, .12), (centre+duration+1, 1)):
        c.key(t, **{name: size((1, k, 1))})


def cat():
    a = Rig("wick_cat", 1.58)
    x, y, z = COORD
    p = a.form("jar", 2.5, 7, 0)
    p.orb("P", (2.52, 8.53, 0), (9.24, 6.83, 6.96), 2.31)
    p.mark("e", y < 3, paint=True)
    p.mark("h", (y > 5.4+np.sin(x*.81)*.97) & (y < 11), paint=True)
    p.orb("S", (2.56, 8.15, 3.2), (5.72, 4.63, 4.43))
    p.orb("M", (3, 7.3, 7.23), (1.85, 1.95, .86), 5)
    p.line("w", (2.6, 6.7, 8), (3.18, 8.19, 8), .75)
    p.orb("P", (3, 12, 0), (8.64, 1.85, 7.42))
    p.orb("I", (3, 12.7, .31), (8.93, 1.18, 7.53))
    for s, label in SIDES:
        u = 3+5.21*s
        foot = a.form("foot_"+label, u, 2.6, 0)
        foot.orb("S", (u, 2.5, .64), (4.29, 2.48, 3.96), 2.52)
        foot.mark("P", y < 1.02, paint=True)
        foot.mark("h", (z > 2.1) & (abs(x-u) < .9), paint=True)
        u = 3+s*7.31
        paw = a.form("paw_"+label, u, 10.53, 2.31, "jar")
        paw.line("I", (u, 10.53, 2.31), (u+2.57*s, 7.57, 3.94), 2.75, 2.22)
        paw.orb("S", (u+2.57*s, 7.41, 4.05), (2.92, 3.13, 3.01))
        paw.mark("h", (y > 8.35) & (y <= 9.93), paint=True)
        paw.orb("w", (u+1.52*s, 6.33, 6.17), 1.44)
    skull = a.form("head", 3, 14.01, .2, "jar")
    skull.orb("S", (3.72, 18.63, .67), (10.35, 7, 7.61), 2.31)
    skull.mark("h", y > 22.18+.042*(x-1.56)**2, paint=True)
    skull.mark("P", (y > 21.43) & (x > 5.65), paint=True)
    skull.mark("T", (y < 14.04) | (z < -3.11), paint=True)
    for s, tag in SIDES:
        u = 3.65+s*6.37
        ear = a.form("ear_"+tag, u, 22.1, -.51, "head")
        ear.line("S", (u, 22.5, -.51), (u+s*2.62, 28.38, -.27), 4.04, 1.01)
        ear.mark("P", y > 26.64, paint=True)
        ear.line("M", (u+s*.71, 23, 2.01), (u+s*2.23, 26.66, 1.46), 2.05, .92)
        skull.orb("w", (4.37+s*1.85, 16.71, 7.02), (3.11, 2.54, 2.12))
        skull.orb("M", (4.26+s*6.77, 17, 6.17), (1.62, 1.1, .92))
        skull.line("P", (3.7+s*8.41, 18.41, 5.21), (3.7+s*9.35, 19.36, 3.03), 1.14)
    skull.orb("e", (4.5, 17.81, 9), (1.37, 1.16, 1.19))
    skull.orb("w", (3.54, 18.53, 9.74), .81)
    eyes = a.form("eyes", 4, 19.6, 7.34, "head")
    for u in (.51, 8.52):
        eyes.orb("j", (u, 19.61, 7.54), (1.74, 2.14, 1.54))
        eyes.orb("w", (u, 20.49, 8.48), .74)
    ladle = a.form("ladle", -3.5, 5.26, -2.22, "jar")
    ladle.path("P", [(-3.5, 5.26, -2.22), (-9.69, 5.83, -2.74),
                     (-12.3, 9.43, -2.44), (-11.42, 17, -.46)], (2.11, 2.22, 1.79, 1.49))
    ladle.orb("S", (-11.93, 11.45, -1.95), (1.86, 1.24, 1.91))
    ladle.orb("I", (-11.31, 18.9, 0), (4.89, 5.68, 3.46))
    ladle.orb("S", (-11.31, 19.3, .48), (4.97, 5.58, 3.21))
    hollow = ((x+11.3)/3.94)**2 + ((y-19.6)/4.59)**2 + ((z-3.32)/3.86)**2
    ladle.mark("h", hollow < 1.16, paint=True)
    ladle.mark("P", hollow < .86, paint=True)
    ladle.grid *= hollow > .63
    ladle.orb("K", (-12.52, 19.5, 1), 1.22)
    p = a.form("oil", -11.31, 19.3, 2, "ladle", True)
    p.orb("y", (-11.31, 19.3, 2), (2.59, 2.76, 2.14))
    p.line("0", (-11.6, 19.5, 2), (-13.28, 23, 2), 2.37, .68)
    p.orb("X", (-10.61, 18.65, 3.48), 1.33)
    target(a, "jar", (8.35, 11.69, 5.48),
           [(8.33, 10.3, 7.2), (6.01, 8, 7.51), (7.39, 5.54, 6.6),
            (4.47, 4.82, 7), (1.11, 6, 7.87), (-2.81, 4.86, 6.42)],
           [(6.01, 8, 7.51), (4.39, 10.77, 7.91), (.53, 9.52, 8), (-1.53, 11.72, 7.4)],
           (2.2, 34.36, .2), "head")
    ladle_motion(a)
    finish(a)


def ladle_motion(a):
    c = a.clip("idle", 105, True)
    for t, k in ((0, 0), (25, .91), (46, -.73), (71, .76), (87, -.88)):
        c.key(t, jar=pose((0, -2*k, -1.41*k), (0, .61*k, 0)),
              head=bend(3*k, 5*k, 3*k), ear_l=bend(9*k), ear_r=bend(2*k, 0, -5*k),
              paw_l=bend(0, 0, 6*k), ladle=bend(0, 9*k, 5.11*k))
    for t, angle in ((7, 0), (24, 64), (33, 39), (44, 71), (66, -5)):
        c.key(t, paw_r=bend(7, 0, angle))
    blink(c, 57)
    c = a.clip("walk", 32, True)
    c.stride = 16
    for shift, key in ((0, "foot_l"), (16, "foot_r")):
        for t in range(0, 33, 2):
            phase = (t+shift) % 32
            if phase <= 16:
                p = rise(0, 0, (8-phase)*.5)
            else:
                v = math.pi*(phase-16)/16
                p = rise(2.85*math.sin(v), 0, -4*math.cos(v))
            c.key(t, "linear", **{key: p})
    for t in range(0, 32, 4):
        k = math.cos(t*math.pi/16)
        high = 1-k*k
        c.key(t, jar=pose((0, 5*k, -2), (0, 1.15*high, 0)), head=bend(-2*high, -4*k, 2),
              paw_r=bend(0, 0, 5+27*k), paw_l=bend(0, 0, -5-27*k),
              ladle=bend(4*k, -6*k, 2+6*k))
    c = a.clip("hurt", 23)
    c.key(4, "out", jar=pose((0, -11, 7), (-1, .41, 0)), head=bend(-11, -11, 7),
          ear_l=bend(-51, 0, 22), ear_r=bend(-45, 0, -22), eyes=size((1, .1, 1)),
          paw_r=bend(0, 0, 48), ladle=bend(14, 0, 13))
    c.key(13, jar=bend(0, 7, -6), head=bend(5), eyes=size((1, .88, 1)), ladle=bend(-6))
    c = a.clip("down", 47)
    c.key(12, root=pose((-8, 0, -9), (0, 4.81, 0)), head=bend(-12),
          paw_l=bend(0, 0, -74), paw_r=bend(0, 0, 73), eyes=size((1, .1, 1)),
          ear_l=bend(-33, 0, 19), ear_r=bend(-39, 0, -24), ladle=bend(-11, 0, 39))
    c.key(23, "in", root=pose((-57, 0, 5), (0, .71, 0), (.96, .8, 1)),
          head=bend(5), ladle=bend(0, 0, 51))
    c.key(30, "out", root=pose((-38, 0, 2), (0, 2.8, 0), (.88, .91, .89)))
    c.key(47, root=pose((-84, 0, -6), (0, 0, 0), .03))
    c = a.clip("oil_drop", 62, release=34)
    # Dip the spoon, draw it up and cast the bead over the ears.
    c.key(7, jar=bend(0, -9, 4), head=bend(2, -13), ladle=bend(7, 0, 17),
          paw_l=bend(0, 0, -41))
    c.key(14, jar=pose((0, -11, 7), (-.5, -1.35, 0)), paw_l=bend(0, 0, -71),
          head=bend(5, -16, -3), ladle=bend(14, 4, 29), oil=size(.46))
    c.key(21, jar=bend(0, -5, 1), head=bend(-3, -9, 2),
          paw_r=bend(0, 0, 66), ladle=bend(2, 0, 11), oil=size(.85))
    c.key(27, "in", jar=rise(1.27), head=bend(-7, 1, -5),
          ladle=pose((-11, 0, -12), (-1, 3, 0)), oil=size(.98))
    c.key(30, "linear", ladle=pose((-21, 0, -22), (-1, 4.11, 0)),
          oil=pose((19, 0, 5), (-2.44, 2.7, .34), 1.13))
    c.key(34, "linear", jar=pose((0, 4, -9), (.57, 1.71, 0)),
          head=bend(-11, 7, 2), paw_r=bend(0, 0, 94),
          ladle=pose((-28, 0, -39), (-1, 3.81, 0)),
          oil=pose((28, 0, 25), (-6.6, 4.1, .84)))
    c.key(34, "step", oil=size(0))
    c.key(41, "out", jar=bend(0, 13, -13), ladle=bend(-23, -13, -44),
          paw_l=bend(0, 0, 51), paw_r=bend(0, 0, 42))
    c.key(51, jar=bend(0, 5, -6), ladle=bend(-4, 0, 8), paw_r=bend(0, 0, -11))
    blink(c, 39, 3)


def heron():
    a = Rig("wick_heron", 1.67)
    x, y, z = COORD
    base = a.form("lamp", -.47, 6, 0)
    base.orb("S", (-.36, 8.69, 0), (9.93, 7.25, 7.49), 2.1)
    base.mark("I", y < 7.34+1.44*np.sin(x*.61), paint=True)
    base.mark("P", y < 5, paint=True)
    base.orb("P", (-.49, 1.6, 0), (6.93, 1.59, 5.67), 3.04)
    base.orb("h", (-.49, 2.52, 0), (6.51, 1.38, 5.52))
    base.orb("P", (-.49, 13.38, 0), (10.5, 1.77, 7.73))
    base.orb("I", (-.49, 14.24, 0), (10.67, 1.31, 7.86))
    base.orb("e", (-.49, 14.9, 0), (8.57, 1.14, 6.41))
    base.orb("M", (2.14, 9.18, 7.19), (2.18, 2.32, 1.19), 3.8)
    base.orb("w", (2.24, 9.7, 8.23), (.94, 1.26, .64))
    # A hollow handle, not a neck painted on the flank of a vessel.
    neck = a.form("handle", -6.89, 13, .21, "lamp")
    neck.path("S", [(-6.82, 12.47, .21), (-8.45, 18.23, 0), (-9.38, 24.53, 0),
                    (-8.54, 29.17, .22), (-6.13, 32.92, .42), (-2.21, 34.64, .43),
                    (1.06, 33.92, .61), (3.8, 30.86, 1.37)],
              (4.11, 3.41, 2.54, 2.35, 2.53, 2.64, 2.78, 3.27))
    neck.mark("I", (y < 20.21+1.41*np.sin(x)) | (z < -1.02), paint=True)
    neck.mark("P", (y < 17.81) | ((x < -10) & (y < 22.71)), paint=True)
    neck.mark("h", (x < -10.5) & (y > 21), paint=True)
    neck.mark("P", (y > 26.08+.45*(x+8)) & (y < 27.81+.45*(x+8)), paint=True)
    neck.mark("I", (y > 27.81+.45*(x+8)) & (y < 29.43+.45*(x+8)), paint=True)
    skull = a.form("head", 2.71, 30.8, 1.28, "handle")
    skull.orb("w", (4.39, 29.78, 1.72), (4.97, 4.36, 4.33))
    skull.orb("M", (4.72, 33.03, 2.22), (2.97, 1.94, 2.86))
    skull.path("P", [(7.23, 29.52, 4.42), (3.49, 29.55, 5.34), (.32, 30.88, 4.13),
                     (-3.51, 31.13, 3.74)], (1.37, 1.76, 1.05, .79))
    skull.line("h", (1.1, 29.98, 4.45), (-2.8, 28.76, 4.02), 1.13, .61)
    eyes = a.form("eyes", 5, 30, 5.55, "head")
    eyes.orb("j", (5.39, 29.95, 5.77), (1.96, 1.97, 1.45))
    eyes.orb("w", (5.5, 30.5, 7.5), .69)
    eyes.orb("j", (7.3, 30.28, -.91), (1.08, 1.48, 1.04))
    bill = a.form("bill", 6.04, 28.51, 3.19, "head")
    bill.line("I", (7.17, 28.38, 3.61), (11.57, 21.34, 4.18), 2.16, .73)
    bill.mark("h", x > 8.5, paint=True)
    bill.mark("P", y < 24, paint=True)
    lower = a.form("chin", 6.21, 27.44, 3.07, "head")
    lower.line("e", (6.22, 27.14, 3.31), (10.31, 21.21, 4.04), 1.44, .77)
    wing = a.form("wing", -3.31, 10.62, 4.31, "lamp")
    wing.orb("P", (-5.69, 10.87, 5.21), (5.42, 4.71, 2.57))
    for k in range(3):
        wing.line(("h", "I", "S")[k], (-4.73-k*.43, 8.03+k*2, 5.31+k*.61),
                  (-11.27, 7.41+k*4.18, 5.31+k*.45), 2.58, 1.1)
    wing.orb("w", (-3.68, 11.35, 6.41), (3.38, 3.67, 2.34))
    wing.orb("h", (-4.36, 11.97, 8.34), 1.52)
    wing.orb("K", (-4.45, 12.21, 9.21), 1)
    wing = a.form("pinion", -5, 10.31, -3.61, "lamp")
    wing.line("P", (-5.47, 9.96, -3.61), (-11.19, 16.13, -4.7), 3.06, 1.16)
    wing.line("I", (-5.24, 9.41, -5.16), (-10.64, 12.42, -5.58), 2.89, .89)
    # The cast tile is a curved roof tile with a raised lip and glazed ribs.
    tile = a.form("tile", 10.55, 21.77, 4, "head", True)
    q, r, t = x-10.55, y-21.77, z-4
    arch = r + .097*q*q
    tile.mark("P", (abs(q) < 4.83) & (abs(t) < 3.1) & (abs(arch) < 1.27))
    tile.mark("h", (arch > -.41) & (abs(t) < 2), paint=True)
    tile.mark("I", (arch > .45) | (abs(q) > 4.21), paint=True)
    tile.orb("S", (10.55, 22, 6.81), (1.94, 1.51, 1.03))
    tile.orb("P", (10.55, 22, 7.72), 1.04)
    target(a, "lamp", (6.28, 14.12, 5.67),
           [(6.3, 12.56, 7.53), (5.36, 10.4, 7.38), (6.47, 8.57, 6.72),
            (3.61, 7.57, 7.71), (1.3, 4.94, 7.31), (-2.86, 6.3, 6.94),
            (-4.16, 3.11, 5.46)],
           [(3.61, 7.57, 7.71), (4.5, 5.67, 6.61), (7.26, 5, 5.33)],
           (-.29, 42.33, 1), "handle")
    tile_motion(a)
    finish(a)


def tile_motion(a):
    c = a.clip("idle", 122, True)
    for t, k in ((0, 0), (28, 1), (51, -.77), (89, .81), (104, -.71)):
        c.key(t, handle=bend(0, 4*k, 2.43*k), head=bend(2*k, 4*k, -5.5*k),
              wing=bend(4*k, 0, -11*k), pinion=bend(-8*k, 0, -7*k))
    blink(c, 45)
    c.key(73, chin=bend(0, 0, -2))
    c.key(83, chin=bend(0, 0, -16))
    c.key(97, chin=bend(0, 0, -1))
    c = a.clip("walk", 44, True)
    c.stride = 14
    # A hanging lamp has no footfall. The lower rim skims the floor between lifts.
    for t, k in ((0, 0), (10, .82), (21, 1), (33, .46)):
        c.key(t, lamp=pose((0, 6*k, -4*k), (0, 2.43*k, 0)),
              handle=bend(0, -7*k, 6*k), head=bend(5*k, 7*k, 8*k),
              wing=bend(-31*k, 13*k, -35*k), pinion=bend(24*k, -7*k, -39*k))
    c = a.clip("hurt", 26)
    c.key(5, "out", lamp=pose((0, -12, 12), (-.98, 1.46, 0)),
          handle=bend(-8, 0, -5), head=bend(-3, -6, 19), chin=bend(0, 0, -27),
          eyes=size((1, .1, 1)), wing=bend(3, -9, -47), pinion=bend(-5, -4, -27))
    c.key(13, lamp=bend(0, 6, -5), head=bend(0, 0, -11), eyes=size(1))
    c.key(18, handle=bend(-4, 0, -5), wing=bend(0, 0, 16))
    c = a.clip("down", 54)
    c.key(12, lamp=bend(0, -9, 16), head=bend(-5, 4, -17),
          eyes=size((1, .12, 1)), wing=bend(0, 0, -44), pinion=bend(0, 0, -47))
    c.key(22, "in", root=pose((-33, 0, -11), (0, 2, 0)),
          handle=bend(15, 0, -18), head=bend(0, 0, -23))
    c.key(32, "in", root=pose((-83, 0, -4), (0, .2, 0), (.83, .71, .9)))
    c.key(39, "out", root=pose((-63, 0, -3), (0, 1.91, 0), (.77, .8, .78)))
    c.key(54, root=pose((-87, 0, -2), (0, 0, 0), .03))
    c = a.clip("tile_beak", 65, release=37)
    # Nip one tile from the rim, cock the arched neck and toss it edge first.
    c.key(7, lamp=bend(0, 2, -4), head=bend(-2, 0, -17),
          chin=bend(0, 0, -17), bill=bend(0, 0, 11))
    c.key(15, handle=bend(5, 0, -6), head=bend(1, -3, -11),
          lamp=rise(.42), chin=bend(0, 0, -25), bill=bend(0, 0, 12),
          tile=pose((0, 0, 12), (-.61, -.81, .23), .67))
    c.key(20, handle=bend(0, 0, 2), head=bend(-1, -1, -13),
          chin=bend(0, 0, -17), bill=bend(0, 0, 9),
          tile=pose((0, 0, -4), (-.26, -.03, .42), .92))
    c.key(28, lamp=pose((0, -4, 6), (0, .84, 0)),
          handle=bend(-5, 0, 8), head=bend(0, 0, -18),
          tile=pose((0, 0, -7), (0, 0, .31), 1), wing=bend(0, 0, -41),
          pinion=bend(0, 0, -61))
    c.key(32, "in", lamp=rise(1.5), handle=bend(0, 0, -1), head=bend(0, 0, 1),
          chin=bend(0, 0, -18), bill=bend(0, 0, 11))
    c.key(37, "linear", lamp=pose((0, 4, -5), (0, 2.26, 0)), handle=bend(0, 0, -6),
          head=bend(0, 4, 44), bill=bend(0, 0, 18), chin=bend(0, 0, -26),
          tile=pose((0, 0, 13), (1.73, -.74, .86)),
          wing=bend(9, 5, 19), pinion=bend(-14, 0, 12))
    c.key(37, "step", tile=size(0))
    c.key(44, "out", lamp=bend(0, 6, -7), handle=bend(-7, 0, -1), head=bend(0, 0, 33))
    c.key(52, head=bend(0, 0, -9), handle=bend(0, 0, 3), wing=bend(0, -1, -12))
    blink(c, 40, 3)


def toad():
    a = Rig("wick_toad", 1.74)
    x, y, z = COORD
    p = a.form("body", 0, 6.1, -.6)
    p.orb("P", (0, 7.31, -2.11), (12.28, 6.27, 8.69), 2.23)
    p.mark("h", (y > 5.79) & (z > -6.51), paint=True)
    p.orb("I", (0, 4.82, 2.62), (8.46, 4.01, 5.53))
    p.orb("S", (0, 4.52, 4.86), (6.14, 3.33, 4.43))
    p.orb("M", (0, 4.34, 8.72), (2.09, 1.84, .91), 4)
    p.orb("w", (.39, 4.46, 9.43), 1.05)
    skull = a.form("head", 0, 8.52, 1.74, "body")
    skull.orb("S", (0, 9.54, 3.33), (11.64, 5.53, 7.11), 2.21)
    skull.mark("h", y > 11.34+.89*np.cos(.52*x), paint=True)
    skull.mark("I", (y > 9) & (abs(x) > 7.52), paint=True)
    skull.orb("w", (0, 8.33, 7.33), (7.12, 3.03, 3.41))
    skull.path("e", [(-4.97, 8.99, 9.43), (-2.46, 8, 10.38), (0, 7.7, 10.47),
                     (2.46, 8, 10.38), (4.97, 8.99, 9.43)], (.84, .98, 1.02, .98, .84))
    eyes = a.form("eyes", 0, 13.14, 8.28, "head")
    for sign, tag in SIDES:
        u = sign*6.56
        skull.orb("P", (u, 13.11, 4.53), (4.23, 3.96, 4.2))
        skull.orb("S", (u, 13.65, 5.91), (3.58, 3.28, 3.47))
        skull.orb("P", (sign*1.4, 10.18, 10.14), (.69, .69, .76))
        eyes.orb("e", (u, 13.51, 8.77), (2.62, 1.91, 1.47))
        eyes.orb("j", (u, 13.53, 9.45), (1.79, 1.08, .91))
        eyes.orb("w", (u-.98, 14.53, 9.59), .75)
        cheek = a.form("cheek_"+tag, u, 8.54, 5.14, "head")
        cheek.orb("I", (u+2.46*sign, 8.37, 6.33), (3.48, 3.34, 3.58))
        cheek.orb("w", (u+2.25*sign, 8.26, 7.82), (2.96, 2.86, 2.57))
        cheek.orb("M", (u+2.41*sign, 8.8, 9.82), (1.46, .99, .81))
        foot = a.form("foot_"+tag, sign*6.3, 3.19, 3.57)
        foot.line("S", (sign*6, 4.8, 4.41), (sign*6.61, 2.21, 6.91), 2.77, 2.21)
        for j in (-1, 0, 1):
            foot.line("h", (sign*6.44+j*.61, 2, 7),
                      (sign*6.64+j*2.21, 1.18, 10-abs(j)), 1.57, 1.21)
        thigh = a.form("thigh_"+tag, sign*10, 4, -2, "body")
        thigh.orb("h", (sign*12.09, 4.83, -1.62), (4.18, 4.83, 5.11), 2.19)
        thigh.mark("P", y < 3.28, paint=True)
        thigh.orb("I", (sign*13.17, 6.66, .34), (2.56, 2.37, 2.4))
        thigh.orb("K", (sign*14, 7.18, 1.21), 1.16)
    bowl = a.form("lotus", 0, 12, -4.33, "body")
    bowl.orb("P", (0, 12.42, -4.33), (9.33, 2.34, 6.41))
    bowl.orb("h", (0, 13.94, -4.33), (8.87, 2.18, 6.11))
    bowl.orb("P", (0, 15.61, -4.09), (8.53, 1.38, 5.44))
    for s, tag in SIDES:
        petal = a.form("petal_"+tag, s*2, 14.34, -4.33, "lotus")
        petal.line("I", (s*5.11, 15.21, -4.33), (s*10.64, 18.92, -4.33), 3.36, 1.11)
        petal.line("S", (s*3.56, 17.14, -4.33), (s*6.12, 21.14, -4.66), 3.03, 1.09)
        petal.mark("h", (y < 15.94) | ((y < 19.14) & (abs(x) > 8.71)), paint=True)
        petal.mark("P", (y < 16.1+.32*abs(x)) & (z > -4.6), paint=True)
    bowl.line("M", (0, 17.65, -4.44), (0, 20.87, -3.24), 3.66, 1.59)
    bowl.orb("w", (0, 16.82, -2.33), (4.03, 3.22, 3.14))
    bowl.orb("I", (0, 16.83, -.13), (1.46, 2.16, 1.04))
    # A blossom pressed through the spout, with five separate points of light.
    lamp = a.form("bloom", 0, 8, 11, "head", True)
    for j in range(5):
        theta = j*math.tau/5
        lamp.line("0", (0, 8, 11), (3.32*math.sin(theta), 8+3.32*math.cos(theta), 11), 1.2, 1.61)
    lamp.orb("X", (0, 8, 11), (2.73, 2.66, 2.34))
    lamp.orb("W", (0, 8, 13.2), 1.6)
    target(a, "lotus", (4.03, 17.11, .17),
           [(4.03, 15.68, 1.22), (1.83, 15.08, 1.71), (.19, 17.44, 1.73),
            (-2.31, 16.52, 1.41), (-4.17, 18.47, -.22), (-6.54, 17.26, -1.11),
            (-9.47, 19, -2.54)],
           [(-2.31, 16.52, 1.41), (-4.1, 14.87, 1.51), (-6.14, 15.11, .53)],
           (0, 27.11, -.76), "lotus")
    bloom_motion(a)
    finish(a)


def bloom_motion(a):
    c = a.clip("idle", 93, True)
    for t, s in ((0, 0), (18, 1), (29, -.53), (59, .72), (84, -.61)):
        c.key(t, head=pose((2*s, 4*s, 0), (0, .42*s, 0)),
              cheek_l=size(1+.09*s), cheek_r=size(1+.09*s), lotus=rise(.6*s),
              petal_l=bend(0, 0, 6*s), petal_r=bend(0, 0, -6*s))
    blink(c, 25)
    c = a.clip("walk", 32, True)
    c.stride = 16
    # A brief squat on each bank, with a parabolic hop in between. Root
    # positions are world units. Cancel travel over the eight grounded ticks.
    for t in range(33):
        if 4 < t < 28:
            f = (t-4)/24
            v = 4*f*(1-f)
            p = ((f-.5)*4*a.scale, 5.8*v*a.scale, 0)
        else:
            p = ((32-t if t >= 28 else -t)*a.scale*.5, 0, 0)
        c.key(t, "linear", root=pose(p=p))
    for t, s, roll in ((0, 0, 0), (4, -.64, 0), (11, .97, 7), (19, .81, -3),
                       (25, .63, -8), (28, -.71, 0)):
        c.key(t, head=rise(s*.82), lotus=bend(0, 0, roll),
              foot_l=bend(0, 0, -max(0, s)*29), foot_r=bend(0, 0, max(0, s)*19),
              petal_l=bend(0, 0, s*16), petal_r=bend(0, 0, -s*16))
    c = a.clip("hurt", 24)
    c.key(4, "out", body=pose((0, -19, 6), (-.88, .55, 0)),
          head=bend(-14, 7, 5), eyes=size((1, .12, 1)), lotus=rise(1.24),
          petal_l=bend(0, 0, 37), petal_r=bend(0, 0, -29),
          cheek_l=size(.87), cheek_r=size(1.23))
    c.key(12, head=bend(7, 2, -6), body=bend(0, 8, -3), eyes=size(1), lotus=rise(-.4))
    c = a.clip("down", 49)
    c.key(8, root=pose((0, -5, 0), (0, 1.4, 0), (1.1, .8, 1.03)),
          cheek_l=size(1.14), cheek_r=size(1.14), eyes=size((1, .1, 1)))
    c.key(17, "out", root=pose((-22, 0, 5), (0, 6.33, 0), (.92, 1.12, .96)),
          lotus=rise(3.14), petal_l=bend(0, 0, 53), petal_r=bend(0, 0, -53))
    c.key(29, "in", root=pose((-46, 0, 3), (0, .9, 0), (1.09, .52, 1)), lotus=rise(-1.02))
    c.key(35, "out", root=pose((-32, 0, 0), (0, 2.52, 0), (.86, .73, .91)))
    c.key(49, root=pose((-63, 0, 0), (0, 0, 0), .03))
    c = a.clip("wick_pop", 60, release=36)
    c.key(10, head=bend(-4, -3), lotus=rise(1.09), cheek_l=size(1.14), cheek_r=size(1.16))
    c.key(21, head=rise(1), lotus=rise(1.36), petal_l=bend(0, 0, 27), petal_r=bend(0, 0, -27),
          cheek_l=size(1.73), cheek_r=size(1.72), eyes=size((1, .54, 1)))
    c.key(24, bloom=size(0))
    c.key(28, head=bend(-6, 3), body=bend(0, -3, 4), lotus=rise(.71),
          cheek_l=size(1.81), cheek_r=size(1.81), bloom=size(.43))
    c.key(33, body=rise(.6, 0, 1), head=bend(-5, 14), cheek_l=size(1.18), cheek_r=size(1.15),
          petal_l=bend(0, 0, -14), petal_r=bend(0, 0, 14),
          bloom=pose((0, 0, 16), (1.64, .21, 2.14), 1.08))
    c.key(36, "in", head=pose((-5, 29, 0), (1.27, 0, 0)), eyes=size((1, .11, 1)),
          body=pose((0, 7, -2), (1, .17, 0)), cheek_l=size(.68), cheek_r=size(.68),
          bloom=pose((0, 0, 48), (5.21, 1.14, 3.24)))
    c.key(36, "step", bloom=size(0))
    c.key(41, "out", body=rise(.61, 0, -1), head=bend(8, 21), lotus=rise(1.6),
          petal_l=bend(0, 0, 17), petal_r=bend(0, 0, -17))
    c.key(47, body=bend(0, -3), eyes=size(1), cheek_l=size(1.12), cheek_r=size(1.1))


if __name__ == "__main__":
    cat()
    heron()
    toad()
