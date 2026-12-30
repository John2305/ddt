"""Dungeon relics and the eight appearances of each unidentified find.

The appearance index has no connection to a perk or an effect. A matching
stamp on the flask and ribbon identifies the colour even in greyscale.
"""
from pathlib import Path

import numpy as np

from emblems import Form, OUT, X, Y, Z, radial, render_icon, rotate


# Face, shadow, reflection and the contrasting mark. Keep the display order.
SWATCHES = (
    ("V", "r", "!", "w"),
    ("c", "a", "L", "j"),
    ("y", "z", "0", "j"),
    ("u", "q", "~", "w"),
    ("@", "P", "K", "e"),
    ("J", "m", "%", "j"),
    ("N", "l", "^", "S"),
    ("O", "M", "t", "j"),
)


def mark(f, index, y, z):
    """One raised geometric mark per swatch. No text or ability symbols."""
    ink = SWATCHES[index][3]
    if index == 0:
        f.ring((0,y,z), 5.9, 2.11, ink)
    elif index == 1:
        f.plate(radial(0,y,7.5,4), z, 2.5, ink, .93)
    elif index == 2:
        for x in (-4,4):
            f.line([(x-1,y-5),(x+1,y+5)], z, 2.04, ink)
    elif index == 3:
        f.plate([(0,y+7),(-7,y-5),(7,y-5)], z, 2.4, ink, 1.14)
    elif index == 4:
        for x,h in [(0,4),(-5,-4),(5,-4)]:
            f.ball((x,y+h,z), 2.73, ink)
    elif index == 5:
        f.ball((0,y,z), (8.24,6.52,1.95), "S", 6)
        f.ball((0,y,z+1.4), (5.84,3.91,1.85), ink, 6)
        f.line([(-7,y+1),(7,y+1)],z+3.1,1.32,"S")
    elif index == 6:
        f.line([(-6,y+1),(-3,y-3),(3,y+3),(6,y-1)], z, 2.42, ink)
    else:
        for x in (-4,4):
            for h in (-4,4):
                f.ball((x,y+h,z), (2.36,2.36,1.9), ink, 6)


# Horizontal sections through each flask, from the foot up to the neck.
BODIES = (
    [(-25,3),(-23,10),(-17,17),(-8,20),(-1,19),(6,15),(11,7)],
    [(-25,20),(-23,23),(-18,23),(9,7),(13,6)],
    [(-24,15),(-21,19),(5,19),(9,15),(9.5,7)],
    [(-25,5),(-22,11),(-17,16),(-10,16),(3,10),(9,5),(14,5)],
    [(-24,11),(-21,17),(-14,20),(-7,19),(-2,14),(2,10),(6,15),(10,14),(14,7)],
    [(-24,8),(-9,22),(4,18),(11,8)],
    [(-26,3),(-24,8),(-19,12),(10,12),(12,7)],
    [(-22,14),(-18,21),(-10,24),(-1,24),(4,20),(8,10),(11,7)],
)


def potion(index):
    ink, shadow, light, _ = SWATCHES[index]
    f = Form()
    levels, widths = zip(*BODIES[index])
    width = np.interp(Y, levels, widths)
    depth = np.minimum(12.5, width*.93)
    body = ((Y >= levels[0]) & (Y <= levels[-1]) &
            ((abs(X)/width)**3.2 + (abs(Z)/depth)**3.2 < 1))
    f.fill(body, "I")
    rim = (abs(X) >= width-1.1) | (Y <= levels[0]+1)
    f.tint(rim, "T")
    # The coloured liquid has a concave meniscus. Leave a sliver of glass.
    roll = (-1)**index*8
    surface = 3 - X*np.tan(np.deg2rad(roll)) + .0028*X*X
    f.tint((Y <= surface) & ~rim, ink)
    f.tint((Y <= surface-3) & (Y < -16-.19*X) & ~rim, shadow)
    f.tint((Y <= surface) & (Y >= surface-2.5) & ~rim, light)
    f.tint((X < -.59*width) & (X > -.81*width) & (Z > 0) &
           (Y < 7) & (Y >= -5), "S")
    f.tint((X < -.65*width) & (Z > 0) & (Y < -8) & (Y > -12), light)
    neck = [7,6,8,5,7,8,7,9][index]
    f.ball((0,14,0), (neck,6,neck), "I", 5)
    f.ball((0,23,0), (neck+.7,5,neck), "F", 5)
    f.tint(Y >= 25, "G")
    f.ball((0,18,0), (neck+3,3.3,neck+2.7), "T", 5)
    f.tint((Y>18)&(Y<21), "S")
    f.ball((-neck,17,neck*.77), (1.9,2.9,2.06), "w")
    mark(f, index, -9, 12 if index != 6 else 11)
    return [f.part(turn=(-4,-6,roll))]


def scroll(index):
    ink, shadow, light, _ = SWATCHES[index]
    f = Form()
    # Rolled vellum, with a visible spiral at the cut end.
    radius = np.hypot(Y-2,Z)
    f.fill((radius<=12) & (abs(X)<=25), "v")
    f.tint((Y < -3) & (Z < 9), "G")
    f.tint((Y > 7) | (Z >= 11), "w")
    f.tint((abs(X) >= 23) & (abs(X) < 25), "L")
    f.fill((X >= 22) & (radius <= 9), "F")
    f.fill((X >= 25) & (radius <= 9), ".")
    spiral = [(25,2+r*np.cos(t),r*np.sin(t))
              for t,r in zip(np.linspace(0,2.42*np.pi,17),np.linspace(10.2,2,17))]
    f.pipe(spiral, 1.5, "v")
    f.line([(-23,4),(22,4)], 11, 1.24, "G")
    f.fill((abs(X) < 10) & (radius < 13.6), ink)
    f.tint((abs(X) == 9) & (radius >= 12), shadow)
    f.tint((Y >= 9) & (abs(X)<=8), light)
    for s in (-1,1):
        tail = [(s*x,y) for x,y in [(1,0),(10,-2),(14,-18),(8,-15),(4,-20)]]
        f.plate(tail, 9, 3.1, shadow)
        f.plate(tail, 10, 2.3, ink)
    f.ball((0,1,13), (12.45,12.45,3.8), "z")
    f.ring((0,1,15), 11.39, 1.66, "0")
    f.ball((0,1,16), (10.26,10.26,2.74), ink)
    mark(f, index, 1, 19)
    return [f.part(turn=(-4,-22,22))]


def moth():
    f = Form()
    # Furry thorax, two pairs of patterned wings and long, combed feelers.
    for s in (-1,1):
        def wing(points):
            return [(s*x,y) for x,y in points]

        f.plate(wing([(3,1),(16,2),(21,-9),(18,-17),(11,-21),(5,-15)]), -2, 6, "N", 2)
        f.ball((s*13,-11,2), (6.5,6.8,3.6), "^")
        f.line(wing([(8,-8),(12,-13),(17,-10)]), 5, 1.84, "0")
        upper = wing([(2,4),(8,13),(18,18),(27,18),(25,6),(16,-5),(7,-2)])
        f.plate(upper, 1, 6, "m", 2)
        f.plate(wing([(4,4),(9,11),(18,15),(24,16),(22,7),(15,-2)]), 6, 4, "^")
        f.ball((s*15,7,8), (5.84,5.83,2.6), "N")
        f.ball((s*16,8,10), (3.44,3.5,1.84), "X")
        f.line(wing([(1,10),(4,17),(10,23)]), 6, [2.12,1.75,1.6], "L")
        f.ball((s*10,23,6), 2.41, "0")
    f.ball((0,-3,8), (5.4,15,5), "y")
    f.tint((Y < 1) & (abs(X)<5) & (np.abs((Y+2)%7-3)<1.6), "H")
    f.ball((0,3,10), (6.7,7.7,4.91), "v")
    f.ball((0,10,10), (5.7,5.4,4.38), "e")
    for s in (-1,1):
        f.ball((3*s,11,14), (1.7,2.41,1.55), "X")
    return [f.part(turn=(0,-5,4))]


def wick():
    f = Form()
    # A coil of cotton cord with one strand drawn up and lit.
    f.ring((-4,-12,-1), 14, 4.53, "H", .76)
    f.ring((-4,-11,4), 14, 4.43, "G", .76)
    f.ring((-4,-11,9), 14, 3.62, "v", .76)
    f.pipe([(-17,-10,10),(-17,-17,11),(-10,-23,12),(2,-23,12),(9,-17,13),
            (10,-9,13),(7,-4,12),(3,0,12),(3,6,12)], 3.65, "w")
    f.pipe([(-15,-16,11),(-18,-12,12),(-23,-18,11),(-26,-19,11)], 3.12, "G")
    for x,y,theta in [(-13,-21,25),(-5,-23,0),(3,-22,-16),(9,-15,-60),(9,-6,-93)]:
        f.line(rotate([(-1.8,2.7),(1.8,-2.7)],theta,(x,y)), 15, 1.54, "G")
    f.pipe([(3,1,12),(3,12,12)], 2.61, "D")
    f.pipe([(3,9,12),(3,15,12),(9,21,12),(6,28,12)], [5.12,8.12,5.15,1.14], "!")
    f.pipe([(2,9,18),(4,15,19),(8,21,17)], [3.91,5.01,1.23], "X")
    f.pipe([(2,9,22),(3,15,23)], [2.08,1.4], "W")
    f.plate(radial(19,6,4.6,4,90,1.54), 8, 2, "X")
    return [f.part(turn=(0,-17,-5))]


def prism():
    f = Form()
    # The split rays remain outside the crystal even at the smallest size.
    f.line([(-28,2),(-6,2)], -1, 2.63, "W")
    for y, ink in [(14,"!"),(6,"0"),(-2,"~"),(-10,"@"),(-18,"^")]:
        f.line([(3,2),(28,y)], 0, [1.28,2.67], ink)
    f.plate([(-21,-16),(-3,20),(16,-16)], 0, 9, "P", 1.52)
    f.plate([(-18,-14),(-3,17),(-4,-7)], 6, 3, "I")
    f.plate([(-3,17),(13,-14),(-4,-7)], 6, 3, "J")
    f.plate([(-18,-14),(-4,-7),(13,-14)], 6, 3, "K")
    f.line([(-21,-16),(-3,20),(16,-16),(-21,-16)], 9, 1.82, "S")
    f.line([(-4,13),(-4,-6)], 10, [1.1,1.68], "S")
    return [f.part(turn=(-4,-6,6))]


def buckle():
    f = Form()
    for x in (-16,0,16):
        f.line([(x,-22),(x,20)], 0, 3.41, "f")
        f.line([(x-1,-21),(x-1,19)], 2, 1.3, "i")
        f.plate([(x-4,17),(x,25),(x+4,17)], 0, 3, "i")
    f.ball((0,-18,0), (23,3.3,4), "e", 5)
    f.ball((0,13,0), (23,3.4,4), "e", 5)
    f.ball((0,0,5), (24,6.4,3.35), "z", 6)
    f.ball((0,1,7), (23.2,4.7,3.2), "L", 6)
    for x in (-18,18):
        f.ball((x,1,10), (2.7,2.7,1.7), "G")
    f.ball((0,-1,9), (11.2,12,4.3), "H", 5)
    f.ball((0,0,12), (10.2,10.56,3.42), "y", 5)
    f.ball((0,3,15), (4.56,4.66,2), "D")
    f.plate([(-1,1),(-3,-7),(3,-7),(1,1)], 15, 2, "D")
    return [f.part(turn=(-4,-14,-8))]


def gutter():
    f = Form()
    # A wide brass chamberstick, extinguished after the wax has overflowed.
    f.ring((17,-3,0), 9.6, 3.56, "L")
    f.ball((-4,-10,0), (23,11,19), "z")
    f.tint(Y < -12, "H")
    f.ball((-4,-6,0), (23,6.2,18.8), "y")
    f.ball((-4,-5,1), (19,6,17), "v")
    f.ball((-5,5,0), (11,14,11.7), "M", 3)
    f.ball((-5,14,0), (12.8,5,12), "t", 3)
    f.ball((-5,18,2), (8,2.5,7.2), "r")
    f.pipe([(-5,18,3),(-5,23,3),(-8,25,3)], 1.93, "D")
    for x,h in [(-14,6),(-8,1),(1,8)]:
        f.pipe([(x,15,10),(x,h,11)], [3.3,2.4], "t")
    for x,h,z in [(-19,-9,14),(-11,-17,18),(-1,-19,19),(10,-12,15)]:
        f.pipe([(x,-2,z-4),(x,-4,z),(x,h,z)], [4.2,3.6,2.83], "w")
        f.ball((x,h,z), 3.11, "w")
    return [f.part(turn=(9,-12,3))]


def crease():
    f = Form()
    # Tarnished brass ferrule, creased silk ribbon and a long knotted tassel.
    f.plate([(-16,15),(6,15),(6,-26),(-5,-17),(-16,-26)], 0, 3, "q", 1.7)
    f.plate([(-13,12),(3,12),(3,-20),(-5,-13),(-13,-20)], 3, 2, "u")
    f.line([(-15,-5),(3,-10)], 4, [1.72,1.26], "q")
    f.plate(radial(-5,3,7.14,4,90,3), 5, 1.8, "0")
    f.ring((-5,17,0), 6, 2.31, "y")
    f.pipe([(-6,20,0),(-3,24,0),(7,24,0),(14,18,0),(14,8,0)], 2.14, "H")
    f.ball((-5,15,2), (12.5,3.54,4.88), "L", 5)
    for j in (-1,0,1):
        f.line([(14,6),(15+4*j,-7),(17+5*j,-12)], 0, [2,2.6,1.2], "y" if j<=0 else "H")
    f.ball((14,7,1), 4.1, "M")
    return [f.part(turn=(-2,-11,-16))]


def glass():
    f = Form()
    f.ball((0,0,0), 22, "P")
    f.tint((Y < -7) & (Z<13), "e")
    f.tint((Z>10) & (Y>=-14), "h")
    f.tint((Z>13) & (Y>=-13), "~")
    f.tint((Z>15) & (abs(X)<10), "Q")
    f.ring((0,0,8), 19.65, 1.52, "@")
    f.tint((Z > 0) & (abs(X) <= 5.2*(1-(Y/17.0)**2)), "j")
    f.ball((-9,11,18), (5.21,4.34,2.16), "S")
    f.ball((-14,4,17), 2.41, "S")
    f.line([(8,-13),(13,-9),(15,-5)], 16, [1,1.87,1.32], "K")
    return [f.part(turn=(-5,-5,-9))]


def map_sheet():
    f = Form()
    # Three accordion folds and a corner turned over the route.
    f.plate([(-24,13),(-8,20),(-8,-14),(-24,-21)], 0, 4, "v")
    f.plate([(-8,20),(8,13),(8,-21),(-8,-14)], 0, 4, "G")
    f.plate([(8,13),(15,16),(24,6),(24,-14),(8,-21)], 0, 4, "w")
    f.line([(-23,-7),(-16,0),(-13,10),(-7,16)], 4, 2.03, "P")
    f.line([(10,-18),(14,-11),(22,-9)], 4, 2.43, "I")
    for x,y in [(-16,-10),(-10,-7),(-4,-7),(2,-9),(8,-6),(8,0)]:
        f.ball((x,y,5), 2.05, "E")
    f.ball((6,6,6), (4.66,4.66,2.61), "M")
    f.ball((6,6,8), 1.67, "w")
    f.plate([(15,16),(14,6),(24,6)], 6, 3.18, "H")
    f.plate([(15,16),(15,8),(24,6)], 9, 1.5, "0")
    return [f.part(turn=(-2,-10,-9))]


RELICS = dict(
    letters_moth=moth, letters_wick=wick, letters_prism=prism,
    letters_buckle=buckle, letters_gutter=gutter, letters_crease=crease,
    letters_glass=glass, letters_map=map_sheet,
)


def build(folder=OUT):
    folder = Path(folder)
    for key in ("unknown","relic"):
        (folder / key).mkdir(parents=True, exist_ok=True)
    for name, sculpt in RELICS.items():
        render_icon(sculpt()).save(folder / "relic" / (name+".png"))
    for kind, sculpt in (("potion",potion),("scroll",scroll)):
        for i in range(len(SWATCHES)):
            render_icon(sculpt(i)).save(folder / "unknown" / f"{kind}_{i}.png")


if __name__ == "__main__":
    build()
