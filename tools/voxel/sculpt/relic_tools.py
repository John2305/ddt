"""Workshop tools and toybox relics for the expedition inventory.

The models share the action bar's palette and lighting. No labels or
backgrounds are baked in. Each silhouette is designed to fit a small slot.
"""
import math

import numpy as np

from emblems import Form, OUT, X, Y, Z, radial, render_icon, rotate


def coil():
    # An open helix. The back turns darken as they pass behind the front wire.
    f = Form()
    path = [(13*math.sin(t), 2.35*t, 13*math.cos(t))
            for t in np.linspace(-3*math.pi, 3*math.pi, 73)]
    f.pipe(path, 3.36, "H")
    f.tint(Z < -4, "x")
    f.tint(Z > 7, "L")
    for x, y, z in (path[0], path[-1]):
        f.ball((x, y, z), (4, 4, 4), "y")
    return [f.part(turn=(-5, -32, -25))]


def shard_hammer():
    f = Form()
    f.line([(0, -24), (0, 14)], 0, [4.9, 3.5], "F")
    f.ball((0, -17, 0), (5.4, 11, 5.4), "u", 4)
    f.tint((Y < -23) | (abs(Y+8) < 2), "y")
    f.ball((0, 12, 0), (17.8, 8.4, 8.2), "i", 5)
    f.tint(Y > 15, "T")
    for s in (-1, 1):
        f.ball((s*17, 12, 0), (4.65, 10, 9.7), "P", 5)
        f.tint((s*X > 17.5) & (Y > 0), "S")
    # A dark groove under a broken gold vein keeps the crack legible.
    fault = [(-6, 20), (-2, 20), (4, 11), (0, 11), (4, 4), (-1, 4), (-6, 13), (-2, 13)]
    f.plate(fault, 8, 1, "e", 1.48)
    f.plate(fault, 10, 1, "y", .42)
    return [f.part(turn=(3, -16, -33))]


def bellows():
    f = Form()
    # The leather folds run out to a single brass nozzle.
    f.plate([(-14, -14), (10, -3), (10, 3), (-14, 14)], -1, 11, "r", 1.7)
    for j in (-1, 0, 1):
        f.line([(-15, j*7.2), (7, j*1.83)], 5.92, [2.77, 1.7], "M")
    for s in (-1, 1):
        f.pipe([(-23, s*18.8, 0), (-15, s*15.1, 0), (9, s*3.5, 0)],
               [2.7, 3.6, 2.9], "H")
        f.line([(-15, s*15.1), (9, s*3.5)], 6.5, 2.4, "L")
        f.ball((-13.8, s*14.25, 8.4), 2.41, "y")
        f.ball((-24, s*19.2, 0), (4, 3.1, 3.32), "G")
    f.pipe([(10, 0, 0), (20, 0, 0)], [5.62, 2.82], "y")
    f.ball((10, 0, 0), (3.26, 7.32, 6.79), "z", 4)
    f.tint((X > 9) & (X < 12.75), "y")
    for side in (-1, 1):
        f.line([(25, 2.46*side), (28, 5*side), (28.8, 10*side)], 0, [1.6, 1.75, 1.3], "K")
    return [f.part(turn=(-1, -8, 41))]


def winch():
    f = Form()
    f.pipe([(-21, 10, 0), (20, 10, 0)], 3.2, "e")
    f.pipe([(-12, 10, 0), (10, 10, 0)], 8.44, "z")
    for j in range(-2, 3):
        f.fill((np.hypot(Y-10, Z)-8.5)**2 + (X-j*4.4+1)**2 < 2.48**2, "G")
    for u in (-15, 13):
        f.fill((abs(X-u) < 3) & (np.hypot(Y-10, Z) < 13), "J")
        f.fill((abs(X-u) < 2.1) & (np.hypot(Y-10, Z) < 10), "P")
    f.line([(20, 10), (21, -2)], 0, 2.75, "H")
    f.pipe([(20, -2, 0), (27, -2, 0)], 3.6, "y")
    f.ball((20, 10, 0), 4, "L")
    f.line([(-1, 9), (-1, -10)], 8.6, 2.38, "G")
    f.line([(-1, -10), (-1, -18), (1, -22), (7, -23), (12, -19), (13, -13)], 9,
           [3.5, 3.2, 3.1, 3.5, 2.75, 1.24], "y")
    f.ball((-1, -8.5, 9), (4.5, 3.59, 4.5), "J", 4)
    return [f.part(turn=(8, -26, 9))]


def chisel():
    f = Form()
    f.ball((0, 14, 0), (7.45, 13.64, 7.37), "M", 3.8)
    f.tint((Y > 15) & (X < -3), "t")
    f.tint((Y < 8) | (Y > 23), "r")
    f.ball((0, 26, 0), (7.67, 3.42, 7.5), "T", 4)
    f.plate([(-5, 5), (5, 5), (5, -10), (9, -24), (9, -28), (-9, -28), (-9, -24),
             (-5, -10)], 0, 7, "i", 1.6)
    f.tint((X < 0) & (Y < 1) & (Z > 0), "T")
    f.tint(Y < -22, "S")
    for u in (-3.5, 3.5):
        f.fill((abs(X-u) < 1.67) & (Y < -23), ".")
    f.ball((0, 3, 0), (7.46, 3.24, 7.21), "y", 4)
    f.line([(-3, 10), (-3, 20)], 6.2, 1.42, "L")
    return [f.part(turn=(-8, -19, 34))]


def tongs():
    f = Form()
    for s in (-1, 1):
        f.line([(-s*13, -25), (-s*7, -12), (0, 0), (s*12, 11),
                (s*12.8, 18), (s*9.1, 22)], s*1.2, [2.73, 2.8, 3.16, 3.38, 3.2, 2.79], "i")
        f.line([(-s*13, -25), (-s*8, -14)], s*1.23, 3.75, "H")
    f.tint((Y < -12) & (Y > -17), "y")
    f.tint(Y > 12, "T")
    f.ball((0, 0, 3), (5.2, 5.2, 3), "y")
    f.ball((0, 0, 6), 2.1, "E")
    # The hot billet is bright against the water-cooled jaws.
    f.plate([(-8, 18), (-4.3, 12), (3.6, 12), (8.5, 18), (5, 27), (-4, 26)],
            0, 6.5, "Y", 1.47)
    f.tint((Y > 12) & (Z > 2) & (abs(X) < 3.57), "X")
    f.tint((Y > 21) & (Z > 3) & (abs(X) < 1.57), "W")
    return [f.part(turn=(-6, 8, -19))]


def anvil():
    f = Form()
    f.plate([(-26, 12), (-11, 12), (-11, 17), (23, 17), (23, 5), (16, 5),
             (9, -3), (9, -9), (18, -14), (18, -18), (-14, -18), (-14, -14),
             (-6, -8), (-6, -3), (-12, 2), (-21, 6)], 0, 15, "f", 1.8)
    f.tint(Y >= 10, "i")
    f.tint(((Y >= 14) | (X < -13)) & (Y > 1), "T")
    f.tint((Y < -12) & (Y > -16), "i")
    f.plate(radial(2, 1, 5.8, 4), 9, 2, "y")
    f.plate(radial(2, 1, 2.6, 4), 11, 1.6, "H")
    f.ball((7, 16, 0), (18, 2.45, 10.26), "S", 7)
    return [f.part(turn=(7, -22, 0))]


def ladle():
    f = Form()
    f.pipe([(3, -7, -4), (17, 19, -4)], [2.76, 3.6], "y")
    f.line([(12, 10), (17.43, 19)], -4, 4.56, "x")
    f.ring((20, 23.5, -4), 4.85, 2.38, "L")
    # A dipped lip and two unequal drops of violet lacquer.
    r = np.hypot(X+8, Z*.99)
    f.fill((r*r+(Y+4)**2 < 16.7**2) & (Y < -3), "H")
    f.fill((r-15.83)**2+(Y+4)**2 < 2.13**2, "y")
    f.ball((-8, -4, 0), (15, 2.72, 15), "N")
    f.pipe([(-14, -4, 11), (-14, -5, 16), (-14, -20, 16)], [4.6, 4.1, 2.71], "N")
    f.ball((-14, -21, 16), (3.3, 4.64, 3.67), "N")
    f.pipe([(-5, -4, 12), (-5, -5, 16), (-5, -12, 16)], [3.5, 3.1, 2.27], "N")
    f.pipe([(-16, -2, 10), (-16, -5, 18), (-16, -12, 18)], 1.4, "O")
    f.pipe([(-19, -2, 2), (-17, -2, -5), (-12, -2, -9)], 1.54, "t")
    return [f.part(turn=(16, -5, 4))]


def tin_drum():
    f = Form()
    r = np.hypot(X, Z)
    f.fill((r <= 19.5) & (abs(Y+6) < 14.5), "M")
    f.tint(Y < -13, "r")
    for h in (-19, 7):
        f.fill((r < 21.5) & (abs(Y-h) <= 2), "i")
        f.tint((r > 20) & (abs(Y-h) <= 1), "S")
    f.fill((r < 18.76) & (abs(Y-9) <= 1), "v")
    # Tension cords wrap around the cylindrical metal shell.
    for k in range(12):
        u = math.tau*k/12
        m = math.tau*(k+.5)/12
        v = math.tau*(k+1)/12
        h = 4 if not k%2 else -16
        f.pipe([(20*math.sin(u), h, 20*math.cos(u)),
                (20*math.sin(m), -6, 20*math.cos(m)),
                (20*math.sin(v), -12-h, 20*math.cos(v))], 1.5, "y")
    for s in (-1, 1):
        f.pipe([(s*3.8, 14+s*2, 4), (s*21.9, 24+s, -6)], [1.87, 2.31], "H")
        f.ball((s*3.8, 14+s*2, 4), 3.91, "y")
    return [f.part(turn=(7, -7, -9))]


def peg():
    f = Form()
    r = np.hypot(X, Z)
    # One turned pawn, from its broad skirt through the narrow neck.
    profile = 6.8 + np.clip((-Y+2)/23, 0, 1)**1.6 * 11
    f.fill((Y > -23) & (Y < 8) & (r <= profile), "u")
    f.tint(Y < -18, "q")
    f.fill(((r-15.6)**2+(Y+21)**2 < 3.24**2), "u")
    f.fill(((r-8.79)**2+(Y-2.1)**2 < 2.33**2), "y")
    f.ball((0, 15, 0), 12.7, "u")
    f.tint((Y > 14) & (Z > -7), "h")
    f.ball((-4.3, 20.8, 9.78), (3.69, 3.16, 1.52), "S")
    f.ball((1.55, 22.88, 9.6), 1.43, "Q")
    f.pipe([(-8.87, -16, 9), (-5.6, -9.33, 7), (-4.7, -4.8, 6)],
           [1.73, 1.4, 1.2], "h")
    return [f.part(turn=(2, 2, 10))]


def spool():
    f = Form()
    r = np.hypot(X+3, Z)
    f.fill((r < 12.45) & (abs(Y) <= 19), "r")
    for h in (-17, 17):
        f.fill((r < 16.7) & (abs(Y-h) <= 3), "G")
        f.tint((abs(Y-h) <= 1.9) & (r > 15), "L")
    f.fill((abs(Y) > 13) & (r < 4.3), ".")
    phase = (Y + 2 + np.arctan2(Z, X+3)*.62) % 3.9 - 1.95
    f.fill(((r-12.4)**2+phase*phase < 2.14**2) & (abs(Y) < 13.86), "M")
    f.tint((X < -7) & (abs(Y) < 13) & (Z > 0), "t")
    f.pipe([(-11, 9, 12), (1.5, 2, 13.8), (11, -1, 7), (18, -3, 3),
            (23, -1, 5), (25, 4, 5.2), (24.5, 8, 5)], 1.85, "M")
    f.pipe([(3.5, -7, 14), (14, 17, 14)], [1.3, 1.75], "S")
    f.ring((15.55, 20, 14), 3, 1.48, "S", 1.18)
    return [f.part(turn=(9, -11, 21))]


def fan():
    f = Form()
    f.line([(0, -15), (2.45, -21), (6, -26)], -1, [1.94, 2.1, 3.86], "h")
    f.ball((2.45, -21, -1), 2.59, "y")

    def point(k, extent):
        t = math.radians(13+19.25*k)
        return (math.cos(t)*extent, -15+math.sin(t)*extent)

    for k in range(8):
        q = [point(k, 10), point(k, 28), point(k+.5, 29.8), point(k+1, 28), point(k+1, 10)]
        f.plate(q, 0, 3.8, "M" if k%2 else "t", 1.12)
        f.line([point(k, 28), point(k+.5, 29.8), point(k+1, 28)], .73, 1.36, "y")
    for k in range(9):
        f.line([(0, -15), point(k, 25.9)], 2.49, [1.5, 1.04], "H" if k%2 else "y")
    f.ball((0, -15, 2.4), 3.45, "H")
    f.ball((0, -15, 5), 2.14, "y")
    for t in range(0, 360, 72):
        (x, y), = rotate([(0, 5.04)], t, (-1, 4.1))
        f.ball((x, y, 5.79), (2.92, 2.97, 2.26), "w")
    f.ball((-1, 4.1, 7.32), 2.56, "y")
    return [f.part(turn=(-3, -11, -13))]


def clock_duck():
    f = Form()
    f.ball((-2, -9, 0), (19.5, 13, 12.37), "y")
    f.pipe([(-14, -9, 0), (-19, -4, 0), (-24, 1, 0)], [6.4, 4.85, 1.85], "y")
    f.ball((8, 7.7, .67), (11.64, 12.5, 11), "y")
    f.ball((20, 4.26, 2), (8.92, 3.2, 6.25), "c", 2.48)
    f.ball((11, 9.7, 10.1), (2.97, 3.54, 2.41), "j")
    f.ball((10.1, 11, 12), 1.12, "S")
    f.ball((6.6, 4.07, 10), (2.61, 1.85, 1.45), "t")
    f.ball((-4.66, -8.86, 10.91), (10.85, 6.69, 3.23), "J")
    f.ball((-3.35, -8, 12.34), (9.07, 5.54, 3.4), "I")
    f.ball((-6, -8.7, 15.3), 2.51, "y")
    # The winding key peeks over the back, clear of the head.
    f.line([(-11, -.57), (-15, 12.44)], 0, 2.45, "z")
    f.line([(-11, -.57), (-15, 12.44)], 1.42, 1.32, "L")
    for x, y in [(-21.4, 14.23), (-11.5, 17.36)]:
        f.ring((x, y, .53), 5.1, 2.04, "H")
    return [f.part(turn=(-3, -8, 4))]


def marbles():
    f = Form()
    f.ball((-5, -7, 0), (19, 15.55, 13.4), "N", 2.46)
    f.plate([(-21, 12), (-9, 5), (-20, -4), (9, -5), (2, 5), (9, 13)], 0, 17, "N", 2.34)
    f.ball((-6, 14, 0), (18.35, 4.1, 11.7), "M", 2.33)
    f.ball((-6, 15, 0), (15.55, 4.34, 9.29), "n")
    f.ball((-5, 4, .1), (13.2, 3.35, 12), "y", 3)
    f.pipe([(-1, 4, 10), (9, 5, 12), (15, 2, 11), (17, -4, 9)], [2.2, 2.69, 2.15, 1.72], "L")
    f.ball((9.63, 3.2, 11.5), 3.51, "y")
    for x, y, z, r, ink, ribbon in [
            (-15, 17, -1, 7.37, "J", "K"), (1, 17, -3, 7.81, "u", "Q"),
            (-6.1, 15, 6, 6.85, "y", "c"), (19, -13, 3.57, 8.6, "J", "K"),
            (5.2, -17, 15, 8.49, "h", "K"), (-10, -17.4, 16, 6.55, "c", "X")]:
        ball = (X-x)**2+(Y-y)**2+(Z-z)**2 < r*r
        f.fill(ball, ink)
        # A lower caustic opposite the paired upper highlights.
        f.tint(ball & (Y-y < -.5*r) & (Z > z) & (X-x > -.36*r), ribbon)
        f.ball((x-r*.41, y+r*.4, z+r*.74), r*.265, "S")
        f.ball((x+r*.083, y+r*.59, z+r*.76), r*.128, "w")
    return [f.part(turn=(2, -7, -6))]


def kite():
    f = Form()
    f.pipe([(0, -11, 0), (1, -16, 0), (6, -21, 0), (13, -22, 0),
            (18, -20, 0), (23, -21, 0), (27, -26, 0)], 1.63, "y")
    for x, y, t in [(1.9, -16, -36), (15, -21, 73)]:
        for s in (-1, 1):
            f.plate(rotate([(0, 0), (s*5.7, 3.3), (s*5.7, -3.3)], t, (x, y)), 1, 2, "M")
    for s, top, lower in [(-1, "y", "h"), (1, "J", "M")]:
        f.plate([(0, 28), (s*18.5, 11), (0, 11)], 1, 4, top, 1.53)
        f.plate([(0, 11), (s*18.5, 11), (0, -12)], 1, 4, lower, 1.53)
        f.line([(s*16, 11), (0, 11)], 4, 1.36, "v")
    f.line([(0, 27.5), (0, -11.46)], 4.4, 1.51, "v")
    f.plate(radial(0, 11, 5.65, 4), 5.3, 2.16, "y")
    return [f.part(turn=(-4, 9, -21))]


def snow_globe():
    f = Form()
    # A ridge and snow line sit inside the blue rim, below a raised crystal.
    f.ball((0, 0, -3), (23.36, 23.36, 18.2), "J")
    f.tint((Y < -10) | (Z < -8), "P")
    f.ring((0, 0, 0), 22, 2.2, "I")
    f.plate([(-19, -9), (-15, -7), (-9, -6), (1, -10), (13, -7),
             (18, -9), (15, -14), (9, -18), (1, -20), (-11, -17)], 12.48, 3, "S", 1.34)
    for x, y, w in [(-14.33, -8.15, 4.2), (13.24, -8.65, 5.17)]:
        f.plate([(x-w, y), (x-w*.5, y+5), (x-w*.69, y+5), (x, y+w*2.49),
                 (x+w*.69, y+5), (x+w*.5, y+5), (x+w, y)], 13, 2, "q")
    crystal = Form()
    for angle in range(0, 360, 60):
        crystal.line(rotate([(0, 0), (0, 12.48)], angle, (0, 5.6)), 17.4, 1.33, "S")
        for s in (-1, 1):
            crystal.line(rotate([(0, 6), (s*2.94, 9.61)], angle, (0, 5.6)), 17.4, 1.2, "S")
    crystal.ball((0, 5.6, 18.51), 2.43, "K")
    f.pipe([(-19, 3, 8.5), (-17, 9, 9), (-13, 14, 9), (-10, 16, 9)],
           [1.3, 2.29, 2, 1.26], "w")
    for x, y, z in [(-5, -4, 15), (14, 9, 12), (9, 14, 11), (4, -6, 15)]:
        f.ball((x, y, z), 1.6, "w")
    return [p.part(turn=(-7, -4, 1)) for p in (f, crystal)]


RELICS = {fn.__name__: fn for fn in (
    coil, shard_hammer, bellows, winch, chisel, tongs, anvil, ladle,
    tin_drum, peg, spool, fan, clock_duck, marbles, kite, snow_globe,
)}


def build(folder=OUT / "relic"):
    folder.mkdir(parents=True, exist_ok=True)
    for name, sculpt in RELICS.items():
        render_icon(sculpt()).save(folder / (name+".png"))


if __name__ == "__main__":
    build()
