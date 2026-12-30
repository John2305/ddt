"""An airborne lantern, winged pendant, escape stair and modular ceiling rail."""
import math

import numpy as np

from forms import COORD, Form, save
from forest import bend, pose, rise, size
from timepieces import Rig, SIDES


def write(rig, note):
    tracks = ["\n".join(c.encode(rig)) for c in rig.actions]
    save(rig.name, list(rig.parts.values()), note, tracks)


def sparkle(f, at, r, ink):
    x, y, z = at
    f.line(ink, (x-r, y, z), (x+r, y, z), 1.3)
    f.line(ink, (x, y-r, z), (x, y+r, z), 1.3)
    f.orb("W", (x, y, z+.65), 1.72)


def shot_flare():
    a = Rig("shot_flare", .5)
    cage = a.form("cage", 0, 0, 0)
    # Two open, star-shaped plates joined at their tips. The core is visible
    # from the side as well as through the front of the lamp.
    tips = []
    for j in range(10):
        t = math.pi*j/5 + math.pi/2
        r = 10.94 if j%2 == 0 else 5.45
        tips.append((r*math.cos(t), r*math.sin(t)-.63-(.68 if j in (4, 6) else 0)))
    for z, ink in ((-4, "z"), (4, "y")):
        cage.path(ink, [(x, y, z) for x, y in tips+[tips[0]]], 1.53)
    for x, y in tips[::2]:
        cage.line("H", (x, y, -4), (x, y, 4), 1.3)
        cage.orb("0", (x, y, 4.6), 1.61)
    cage.line("e", (-7.6, 0, 0), (-11, 0, 0), 3.56)
    cage.ring("L", (-10, 0, 0), 3.57, 1.38, axis=0)
    tail = a.form("tail", -10, 0, 0, "cage")
    tail.path("Y", [(-10, 0, 0), (-15, .4, 0), (-21, -.3, 0)], [3.6, 3.19, 1.32])
    tail.line("X", (-11, 0, 2.2), (-18.8, .27, 2.2), 2.19, 1.07)
    tail.line("W", (-11, -.3, 3.6), (-15, -.32, 3.2), 1.42, 1.1)
    flame = a.form("flame", 0, 0, 0)
    flame.orb("X", (0, -.66, 0), 3.22)
    flame.path("W", [(0, -2.65, 2), (1, -.32, 2.65), (-.42, 2.27, 2.3)], [1.4, 2.16, 1.12])
    rim = a.form("rim", 0, 0, 0, None, True)
    rim.ring("X", (0, 0, 0), 13, 1.57)
    for j in range(8):
        ray = a.form("ray_"+str(j), 0, 0, 0, None, True)
        length = 17 if j%2 == 0 else 12
        ray.line("W" if j%2 == 0 else "0", (1, 0, 0), (length, 0, 0), 2.67, 1.24)
        ray.orb("X", (length+3.22, 0, 0), 1.7)

    c = a.clip("idle", 32, True)
    for t, spin, pulse, stream in ((6, -5, 1.1, .88), (12, 3, .96, 1.04),
                                  (21, -4, 1.06, .93), (27, 4, .94, 1.02)):
        c.key(t, cage=bend(spin), tail=pose((0, 0, -spin), s=(stream, 1/stream, 1)),
              flame=pose((0, 0, -2*spin), s=pulse))
    c = a.clip("burst", 34, release=6)
    c.key(3, cage=size(.83), tail=size(.41), flame=size(1.26))
    c.key(6, "out", cage=size(.7), tail=size(0), flame=size(2.75), rim=size(.56))
    c.key(10, "out", cage=size(0), flame=size(1.88), rim=size(1.44))
    c.key(16, rim=size(1.92), flame=size(1.11))
    c.key(21, rim=size(0), flame=size(.73))
    c.key(34, cage=size(0), tail=size(0), flame=size(0))
    for j in range(8):
        key = "ray_"+str(j)
        angle = 45*j
        for t, d, k in ((4, 0, 0), (8, 5, 1.26), (16, 18, .88), (28, 31, 0)):
            r = math.radians(angle)
            c.key(t+j%2*2, **{key: pose((0, 0, angle), (d*math.cos(r), d*math.sin(r), 0), k)})
    write(a, "Anchor at the flight point. Local +x is the tangent. Light peaks at burst tick 6.")


def amulet():
    a = Rig("amulet", .5)
    x, y, z = COORD
    frame = a.form("frame", 0, 0, 0)
    frame.ring("y", (0, 14.6, 0), 3.41, 1.82)
    frame.path("H", [(0, 12, 0), (9, 3, 0), (7.4, -5, 0), (0, -13, 0),
                     (-7.4, -5, 0), (-9, 3, 0), (0, 12, 0)], 2.31)
    frame.path("y", [(0, 12, 1.53), (9, 3, 1.53), (7.4, -5, 1.53), (0, -13, 1.53),
                     (-7.4, -5, 1.53), (-9, 3, 1.53), (0, 12, 1.53)], 1.96)
    frame.orb("e", (0, 0, .83), (8, 10.43, 2.22))
    frame.orb("y", (0, 11.64, 2), (3.27, 2.51, 2.47), 3)
    drop = a.form("drop", 0, -12, 0, "frame")
    drop.line("z", (0, -12, 0), (0, -16, 0), 1.62)
    drop.orb("y", (0, -16, 0), (3.18, 3.99, 2.58))
    drop.orb("K", (0, -16, 1.89), (1.91, 2.56, 1.38))
    for s, side in SIDES:
        # Three feathers attached at the shoulder, each on its own arc.
        wing = a.form("wing_"+side, 7*s, 2, -1, "frame")
        wing.path("y", [(6*s, 2, -1), (12*s, 5, -1), (16*s, 10, -2), (18.7*s, 14, -3)],
                  [3.32, 3.32, 2.7, 1.42])
        wing.path("v", [(9*s, 1, -1), (14*s, 2, -1), (18*s, 5, -2)], [3, 2.79, 1.42])
        wing.path("0", [(6*s, -5, -1.5), (11*s, -4, -2), (15*s, -2, -2)],
                  [3.05, 2.66, 1.33])
        wing.line("w", (12*s, 6, 1), (17*s, 12, .17), 1.29)
        frame.orb("0", (s*8.72, 2.48, 2.42), (2.11, 2.24, 1.51))
    # Deliberately faceted rather than round. A separate highlight breathes
    # over the jewel, leaving the silhouette and its gold setting at rest.
    jewel = a.form("jewel", 0, 0, 2, "frame")
    cut = (abs(x)/7.55 + abs(y-1)/10.72 + .25*abs(z-2)/5 < 1.19) & (abs(z-2) < 4.14)
    jewel.mark("J", cut)
    jewel.mark("K", cut & (z > 2) & (y > -6+.71*x))
    jewel.mark("@", cut & (x > 0) & (y > 1.33*x-3.1) & (z > 4))
    jewel.mark("I", cut & (x > 3.65) & (y < 3.5) & (z > 2.84))
    star = a.form("shine", -1.8, 2.88, 6, "jewel")
    sparkle(star, (-1.8, 2.88, 6.18), 2.53, "S")
    for s, side in SIDES:
        flick = a.form("glint_"+side, 0, 0, 0, None, True)
        sparkle(flick, (0, 0, 0), 3, "K")

    def sweep(c, t, k):
        c.key(t, wing_l=bend(0, -k*.41, -k), wing_r=bend(0, k*.41, k))

    c = a.clip("idle", 84, True)
    for t, k in ((19, 1), (42, .2), (63, -.82)):
        c.key(t, frame=pose((0, -5*k, 2*k), (0, .79*k, 0)),
              shine=size(1+.26*k), jewel=size(1+.045*k), drop=bend(0, 0, -8*k))
        sweep(c, t, k*6.2)
    c = a.clip("drop", 44, release=24)
    c.key(0, frame=pose((0, -27, 18), (0, 48, 0)))
    sweep(c, 0, -18)
    c.key(9, frame=pose((-2, -17, 12), (0, 43, 0)), drop=bend(0, 0, 14))
    c.key(24, "in", frame=pose((0, 0, -3), (0, 0, 0), (1.07, .94, 1)), shine=size(1.49))
    sweep(c, 23, 13)
    c.key(29, "out", frame=pose((0, 4, 2), (0, 5.36, 0)), drop=bend(0, 0, -9))
    sweep(c, 32, -7)
    c.key(36, "in", frame=rise(0), drop=bend(0, 0, 5))
    c = a.clip("lift", 42, release=19)
    c.key(7, frame=pose((0, 0, -4), (0, -1.65, 0)), shine=size(.72))
    sweep(c, 7, 18)
    c.key(19, frame=pose((0, 8, 3), (0, 18, 0)), shine=size(1.37), drop=bend(0, 0, -13))
    sweep(c, 18, -16)
    c.key(31, "out", frame=pose((0, 4, 0), (0, 38, 0)), drop=bend(0, 0, 4))
    sweep(c, 30, 8)
    c.key(42, frame=rise(36))
    for s, side in SIDES:
        for t, u, h, k in ((11, 11, 1, 0), (20, 18, 10, .82), (28, 21, 18, .61), (39, 18, 27, 0)):
            c.key(t, **{"glint_"+side: pose((0, 0, t*2*s), (u*s, h, 2), k)})
    write(a, "Origin at the jewel. Drop from 24 voxels above it. Lift finishes 18 voxels up.")


def exit_stair():
    a = Rig("exit_stair", 1.25)
    x, y, z = COORD
    pier = a.form("pier", 0, 0, 0)
    radius = np.hypot(x, z)
    # A solid masonry spine supports the treads as they wind around the
    # near side of the newel. Each riser has a projecting cap and dark joint.
    pier.mark("e", (radius < 7) & (y >= 0) & (y < 32))
    pier.mark("7", (y % 7 > .95), paint=True)
    pier.mark("8", (y % 7 > 5), paint=True)
    pier.mark("7", (radius < 9.4) & (y >= 0) & (y < 4))
    pier.mark("8", (radius < 9.12) & (y >= 2) & (y < 4.1))
    steps = a.form("steps", 0, 0, 0)
    markers = []
    for j in range(8):
        t = math.pi*(1-j/7)
        h = 4*j
        co, si = math.cos(t), math.sin(t)
        u, v = x*co+z*si, -x*si+z*co
        wedge = (u > 4) & (abs(v) < 1.88+.179*u)
        riser = wedge & (radius < 22.6) & (y >= h) & (y < h+3)
        steps.mark("7" if j%2 else "8", riser)
        steps.mark("e", riser & (y < h+1))
        steps.mark("9", wedge & (radius <= 24) & (y >= h+2.45) & (y < h+4))
        steps.line("f", (5*co, max(1.9, h-5), 5*si), (18*co, h+1.4, 18*si), 1.73)
        at = (21.2*co, h+4.12, 21.2*si)
        key = "guide_"+str(j)
        markers.append(key)
        steps.orb("z", at, (1.92, 1.23, 1.95))
        guide = a.form(key, *at, None, True)
        guide.orb("Q", at, (2.18, 1.65, 2.18))

    # A landing turns back to the luminous stair mark. Its inner arch
    # stays open to the scene rather than filling in with a false doorway.
    arch = a.form("arch", 10, 32, -7)
    arch.orb("7", (10, 30, -7), (13.42, 2.16, 7.94), 7)
    arch.orb("9", (10, 31, -7), (13.84, 1.41, 8.28), 7)
    for s, side in SIDES:
        u = 10+10*s
        arch.orb("f", (u, 37.5, -10), (2.25, 5.65, 2.83), 5)
        arch.orb("7", (u, 34.2, -10), (3.62, 2, 3.52), 4)
        arch.orb("8", (u, 42, -10), (3.26, 1.86, 3.35), 4)
        arch.orb("L", (u, 42, -7), 1.51)
    for j in range(9):
        t = math.pi*j/8
        arch.orb("879887978"[j], (10+10*math.cos(t), 42+9*math.sin(t), -10),
                 (2.66, 2.77, 3.16), 3.85)
    arch.orb("z", (10, 51.5, -6), (2.85, 2.51, 1.29), 4)
    arch.orb("R", (10, 51.5, -4.9), (1.87, 1.69, 1.23))
    mark = a.form("mark", 10, 42, -2)
    mark.path("g", [(5, 48, -3), (15, 42, -3), (5, 36, -3)], 2.52)
    mark.path("R", [(5, 48, -.93), (15, 42, -.93), (5, 36, -.93)], 1.84)
    lit = a.form("lit", 10, 42, -.5, "mark", True)
    lit.path("Q", [(5, 48, .4), (15, 42, .4), (5, 36, .4)], 1.74)

    c = a.clip("idle", 92, True)
    c.key(23, mark=pose(p=(.64, .62, 0), s=1.04))
    c.key(56, mark=rise(-.38, 0, -.45))
    c = a.clip("open", 50, release=30)
    for j, key in enumerate(markers):
        t = 2+3*j
        for tick, k in ((t, 0), (t+5, 1.47), (t+12, 1), (50, 1)):
            c.key(tick, **{key: size(k)})
    c.key(19, mark=pose(p=(-1.93, 0, 0), s=.83), lit=size(.26))
    c.key(30, "out", mark=pose(p=(2.24, .49, 0), s=1.15), lit=size(1))
    c.key(40, mark=rise(0, 0, -.58))
    c.key(50, mark=rise(0), lit=size(1))
    write(a, "Place at ground level. Face +z. Hold open at tick 50 to keep the treads lit.")


def vault_rail():
    x, y, z = COORD
    # Four identical steel sections with a brass locking pin on each. Round
    # each 20-voxel length separately so a junction between tiles is
    # indistinguishable from one within a tile, including after smoothing.
    pieces = []
    for index, at in enumerate((-30, -10, 10, 30)):
        f = Form("track_"+str(index))
        d = abs(x-at)
        shell = (d < 10) & (abs(y) < 3)
        f.mark("e", shell & (abs(z) < 2))
        f.mark("f", shell & (abs(y) >= 1) & (abs(z) < 4))
        f.mark("i", shell & (y < -2) & (abs(z) < 4))
        f.mark("f", shell & (d > 6) & (abs(z) < 5))
        f.mark("i", shell & (d > 6) & (abs(y) < 1) & (abs(z) < 6))
        f.mark("8", shell & (d < 3) & (abs(z) < 4))
        f.mark("z", (d < 2) & (abs(y) < 2) & (abs(z) < 5))
        f.mark("L", (d < 1) & (abs(y) < 1) & (abs(z) >= 4) & (abs(z) < 6))
        pieces.append(f)
    save("vault_rail", pieces, "Static ceiling rail. Centre at the origin. Repeat every 80 voxels on x.")


if __name__ == "__main__":
    shot_flare()
    amulet()
    exit_stair()
    vault_rail()
