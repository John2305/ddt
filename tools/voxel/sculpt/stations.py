"""Render the eight transparent expedition map markers from smooth voxel reliefs."""

import argparse
from pathlib import Path

from emblems import Form, OUT, X, Y, Z, radial, render_icon, rotate


def battle():
    """A little biting imp with leaf ears and curled orange horns."""
    f = Form()
    for sign in (-1, 1):
        # Keep the points of the ears well clear of the horns in silhouette.
        ear = [(sign*x, y) for x, y in [(17, 4), (29, 10), (27, -2), (15, -12)]]
        f.plate(ear, -2, 5, "C", 1.8)
        f.plate([(sign*x, y) for x, y in [(18, 2), (26, 6), (24, -1), (17, -7)]],
                2, 2, "A")
        f.pipe([(sign*12, 11, 1), (sign*16, 16, 2), (sign*15, 24, 4)],
               [6, 5, 1.5], "L")
    f.ball((0, -2, 0), (21, 20, 14), "C", 2.4)
    f.tint(Y < -11, "B")
    f.ball((0, -10, 11), (13, 7, 4), "A", 2.8)
    f.ball((0, -10, 13), (12, 6, 4), "j", 2.6)
    f.ball((0, -13, 15), (6, 2.5, 2), "M")
    for sign in (-1, 1):
        x = 9*sign
        f.ball((x, 2, 12), (6, 7.5, 4), "w")
        f.ball((x-sign, 2, 15), (3.6, 5, 3), "n")
        f.ball((x-sign-1, 4, 17), 1.4, "W")
        f.pipe([(sign*3, 6, 16), (sign*14, 11, 11)], [2.5, 2], "A")
        f.pipe([(sign*8, -6, 16), (sign*7, -12, 18)], [3, 1.1], "w")
    return [f.part(turn=(-5, -7, 4))]


def elite():
    """A winged tournament helm with a split gold visor and a high plume."""
    f = Form()
    f.plate([(-4, 12), (-7, 20), (-15, 26), (-9, 29), (2, 28),
             (8, 23), (5, 12)], -1, 7, "M", 1.8)
    f.line([(-1, 16), (0, 22), (-5, 26), (-11, 27)], 3, [2, 2, 1.6, 1], "t")
    f.ball((0, -1, 0), (21, 19, 15), "J", 2.8)
    f.pipe([(0, 2, 15), (0, 12, 13), (0, 17, 9), (0, 18, 1)], [3, 3.3, 3, 3], "y")
    f.plate([(-18, 5), (18, 5), (17, -13), (0, -25), (-17, -13)],
            10, 7, "n", 2)
    for sign in (-1, 1):
        def side(poly):
            return [(sign*x, y) for x, y in poly]
        f.plate(side([(14, 3), (29, 20), (28, 9), (21, 3), (29, 5),
                      (26, -3), (16, -11)]), 7, 6, "y", 1.6)
        f.line(side([(18, 2), (27, 12)]), 11, [2.4, 1], "W")
        f.plate(side([(1, -1), (18, 6), (18, -9), (3, -14)]), 15, 4, "j")
        f.line(side([(6, -6), (14, -2)]), 18, [2.14, 2.65], "X")
        f.ball((sign*10,-4,20), (1.45,2.04,1.41), "j")
        f.plate(side([(4, -13), (19, -8), (19, -15), (3, -24)]), 15, 3, "J")
        f.line(side([(4, -22), (18, -14)]), 17, 2, "I")
        f.plate(side([(8,-13),(14,-11),(10,-23)]),20,3,"v",.96)
        f.line(side([(1, 0), (20, 7)]), 17, [3.2, 2.4], "y")
    f.plate([(0, 6), (4, 0), (2, -21), (0, -25), (-2, -21), (-4, 0)], 19, 4, "y")
    f.plate(radial(0, 2, 4, 4), 22, 2, "M")
    return [f.part(turn=(-6, -6, 0))]


def camp():
    """A warm hearth with crossed logs and a curling flame."""
    f = Form()
    for sign in (-1, 1):
        # The cut ends angle towards the camera.
        f.pipe([(-sign*20, -11, -7), (sign*19, -21, 8)], 5.8, "E")
        f.pipe([(-sign*19, -8, -6), (sign*17, -18, 9)], 2, "H")
        f.ball((sign*19, -21, 12), (5, 5, 2.5), "G")
        f.ball((sign*19, -21, 14), (2.4, 2.4, 1), "x")
    f.plate([(-10, -14), (-17, -8), (-21, 1), (-19, 13), (-12, 4),
             (-8, 10), (-6, 19), (-9, 28), (3, 21), (10, 12),
             (12, 5), (17, 10), (19, -1), (16, -9), (8, -15)],
            1, 8, "b", 2)
    f.plate([(-6, -14), (-14, -9), (-17, 0), (-16, 5), (-11, -1),
             (-4, 9), (-2, 20), (4, 13), (8, 3), (8, -2), (15, 4),
             (13, -8), (7, -13)], 7, 4, "Y", 1.7)
    f.plate([(0, -15), (-8, -11), (-10, -6), (-6, -7), (1, 8),
             (4, -1), (4, -5), (8, -3), (8, -10)], 11, 3, "X", 1.7)
    f.ball((0, -11, 14), (4, 4.6, 2), "W")
    for x, y in ((-16, 21), (14, 18)):
        f.pipe([(x, y, 0), (x+2, y+4, 0)], [2.3, 1.2], "X")
    return [f.part(turn=(-4, -6, 0))]


def event():
    """An unexpected letter scattering starlight."""
    f = Form()
    f.plate([(-24, -22), (-24, 2), (0, 17), (24, 2), (24, -22)], -4, 4, "N", 2)
    f.plate([(-23, 2), (0, 17), (23, 2), (0, -11)], 0, 3, "M")
    f.plate(radial(0, 12, 17, 5, 83, 8.4), 5, 7, "y", 2)
    f.plate(radial(0, 12, 14, 5, 83, 6.5), 10, 3, "X")
    f.plate(radial(0, 12, 8, 4, 90, 3), 13, 2, "W")
    for sign in (-1, 1):
        f.plate([(sign*24, 2), (0, -10), (sign*24, -22)], 9, 5, "S")
        f.plate(radial(sign*22, 18 if sign < 0 else 14, 5, 4, 90, 2),
                5, 3, "K")
    f.plate([(-24, -22), (0, -7), (24, -22)], 13, 4, "I")
    f.ball((0, -10, 16), (6, 6, 3), "M", 2.5)
    f.plate(radial(0, -10, 3, 4), 19, 1, "y")
    return [f.part(turn=(-6, -7, -8))]


def boss():
    """A crowned skull with broad horns and burning eyes."""
    f = Form()
    for sign in (-1, 1):
        f.pipe([(sign*12, -4, 0), (sign*22, -1, -1), (sign*27, 6, 0),
                (sign*28, 16, 4)], [7.8, 6.4, 4.5, 1.5], "N")
    f.tint(Y > 5, "O")
    f.ball((0, -3, 2), (20, 17, 13), "v", 2.4)
    f.ball((0, -9, 5), (18, 8, 10), "w", 3.2)
    f.ball((0, -17, 5), (12, 7, 8), "D", 4)
    for x in (-8, 0, 8):
        f.ball((x, -18, 10), (3.4, 6.5, 5), "v", 4)
    for sign in (-1, 1):
        f.plate([(sign*x, y) for x, y in [(3, -4), (16, 2), (15, -8), (11, -11),
                                           (6, -10)]], 14, 4, "j", 1.7)
        f.line([(sign*7, -6), (sign*13, -3)], 17, [2.1, 2.7], "Y")
    f.plate([(0, -9), (2, -13), (-2, -13)], 15, 2, "D")
    f.plate([(-15, 8), (-19, 24), (-8, 17), (0, 29), (8, 17),
             (19, 24), (15, 8)], 5, 8, "y", 1.8)
    f.line([(-15, 9), (0, 8), (15, 9)], 11, 2.8, "L")
    f.plate(radial(0, 15, 5.5, 4), 11, 4, "M")
    f.ball((-1, 17, 14), 1.6, "w")
    return [f.part(turn=(-6, -5, 0))]


def hidden():
    """A cool, muted question mark for the unexplored route."""
    f = Form()
    hook = [(-14, 10), (-11, 17), (-5, 21), (5, 21), (12, 17), (15, 10),
            (14, 5), (11, 1), (3, -3), (0, -6), (0, -9)]
    f.line(hook, 0, 6.4, "f")
    f.line(hook, 4, 5.2, "i")
    f.line(hook, 7, 3.7, "T")
    f.ball((0, -23, 1), (6.7, 6.7, 6), "i")
    f.ball((0, -23, 5), (5, 5, 3.6), "T")
    return [f.part(turn=(-3, -10, 0))]


def cleared():
    """A double-bevel jade check with two glints."""
    f = Form()
    outline = [(-28, -1), (-20, 8), (-8, -5), (19, 23), (28, 15), (-8, -23)]
    f.plate(outline, -3, 6, "q", 2.2)
    f.plate(outline, 2, 4, "u", 1.8)
    f.plate(rotate(outline, 0, scale=.92), 6, 3, "R")
    f.line([(-22, 2), (-8, -12), (20, 18)], 9, [1.4, 2.7, 1.2], "Q")
    for x, y, r in [(-12, 18, 6), (14, -15, 4)]:
        f.plate(radial(x, y, r, 4, 90, .4*r), 4, 2, "W")
    return [f.part(turn=(-5, -7, 0))]


def current():
    """A folded paper pointer banking towards the next stop."""
    f = Form()
    nose = (28, 25)
    f.plate([(-29, 1), nose, (-10, -6)], 1, 4, "w", 1.6)
    f.plate([(-10, -6), nose, (-8, -22)], 0, 4, "P")
    f.plate([(-8, -22), nose, (0, -12)], 2, 4, "P")
    f.line([(-10, -6), (21, 19)], 4, [1.8, 1], "J")
    f.plate([(-3, -9), nose, (8, -25)], 5, 4, "S", 1.6)
    # The two inlaid bands suggest the striped edges of an airmail letter.
    stripe = X + .72*Y
    f.tint((Z > 5) & (stripe > -5) & (stripe < 0), "M")
    f.tint((Z > 5) & (stripe > 3) & (stripe < 7), "J")
    for x, y, length in [(-27, -14, 7), (-24, -24, 9)]:
        f.line([(x, y), (x+length, y+length)], -2, [1.6, 2.4], "K")
    return [f.part(turn=(-4, -6, 0))]


STATIONS = {make.__name__: make for make in (
    battle, elite, camp, event, boss, hidden, cleared, current,
)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("-o", type=Path, default=OUT / "route")
    args = parser.parse_args()
    args.o.mkdir(parents=True, exist_ok=True)
    for key, make in STATIONS.items():
        icon = render_icon(make())
        icon.save(args.o / f"{key}.png")
        print(key, icon.getbbox(), flush=True)


if __name__ == "__main__":
    main()
