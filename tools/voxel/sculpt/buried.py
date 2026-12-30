"""Buried rewards and their matching status icons.

Run buried.py [asset directory] to write voxel/*.txt and icons/status/*.png.
All three pieces have a centred foot and face +Z.
"""

from pathlib import Path
import sys

import numpy as np

from forms import ASSETS, COORD, Form, PAL
from emblems import render_icon
from voxels import Model, assemble, place, rotation, save_model


def chest():
    """A raspberry sweet box with a rolled lid and a mint twist."""
    f = Form()
    x, y, z = COORD
    f.orb("r", (0, 6.82, 0), (15.71, 6.79, 8.57), 6)
    f.mark("M", (y > 3) & (abs(x) < 13), paint=True)
    f.orb("M", (0, 13.2, 0), (16.11, 8.53, 8.71), 3.44)
    f.mark("r", (y < 10) | (z < -3) | (abs(x) > 13), paint=True)
    f.mark("M", (y > 2.1) & (y < 9) & (abs(x) < 12) & (z >= 6), paint=True)
    # Gold hoops cradle both ends, and a dark seam separates the lid.
    hoop = (abs(x) > 8.1) & (abs(x) < 12)
    f.mark("z", (abs(x) > 7) & (abs(x) < 12.69), paint=True)
    f.mark("y", hoop, paint=True)
    f.mark("0", hoop & ((z > 5) | (y > 17)), paint=True)
    f.mark("e", (y > 9) & (y < 11), paint=True)
    f.mark("H", (y > 11) & (y < 12), paint=True)
    for sign in (-1, 1):
        u = sign*13.16
        f.orb("z", (u, 2.77, 0), (2.83, 2.7, 8.87), 4.34)
        f.orb("y", (u, 3.51, 7.8), (2.92, 2.27, 1.67), 3.57)
        f.orb("w", (u-.08, 4.23, 9.17), 1.08)
        f.orb("y", (sign*15.21, 12.18, -.04), (1.83, 2.09, 7.97), 4.08)
        f.orb("0", (sign*10, 15, 8.03), (1.86, 1.84, 1.73))
        f.orb("W", (sign*10-.42, 15.37, 9.37), .87)
    # A raised escutcheon and a deep keyhole stay legible at thumbnail scale.
    f.orb("e", (0, 10.58, 8.68), (6.5, 6.91, 2.21), 3.23)
    f.orb("z", (0, 10.91, 9.36), (5.93, 6.18, 2.92), 2.91)
    f.orb("0", (0, 11.23, 10.6), (5.68, 5.89, 2.31), 2.64)
    f.orb("j", (0, 12.77, 12.19), (2.56, 2.44, 1.36))
    f.line("j", (0, 11.12, 12.32), (0, 7.96, 12.18), .87, 1.38)
    f.orb("W", (-3.11, 14.21, 11.88), 1.13)
    for sign in (-1, 1):
        for dy in (0, 4.47):
            f.line("h", (sign*4, 23.88, 0), (sign*10.36, 21.72+dy, .31), 1.37, 1.69)
        f.line("~", (sign*4, 23.82, .42), (sign*9.96, 23.95, .7), 1.51, 2.97)
    f.orb("P", (0, 24.04, .29), (6.2, 5.29, 5.09))
    f.orb("h", (0, 24.51, .71), (5.92, 5.12, 4.83))
    f.line("w", (-3.29, 21.69, 4.02), (2.57, 27.71, 3.68), 1.97)
    f.orb("K", (-3.27, 26.4, 4.21), 1.44)
    return f


def sleeper(f, u, v, w, ink, hat, tilt):
    """Tuck a round earthen face into a cap with a small trailing pompom."""
    f.orb("E", (u, v, w), (7.64, 6.95, 5.71), 2.42)
    f.orb(ink, (u, v+.36, w+1.56), (7.19, 6.19, 5.02), 2.31)
    f.orb("G", (u, v-.81, w+3.74), (6.43, 4.35, 3.64))
    for sign in (-1, 1):
        eye = u+sign*2.96
        f.line("j", (eye-1.36, v+.01, w+6.24), (eye+1.36, v+.01, w+6.24), .84, paint=True)
        f.orb("M", (u+sign*4.57, v-1.54, w+6.08), (1.21, 1.04, .82))
    f.orb("D", (u, v-1.78, w+7.2), (1.13, .89, .93))
    # The folded crown leans out, leaving space for the face behind it.
    f.orb(hat, (u, v+4.51, w-.06), (6.96, 3.92, 5.47))
    f.path(hat, [(u, v+5.16, w), (u+tilt*4.18, v+8.93, w),
                 (u+tilt*8.48, v+6.67, w+2.12)], (3.81, 2.63, 1.33))
    f.orb("w", (u+tilt*8.72, v+5.34, w+2.78), 2.24)
    f.orb("T", (u, v+3.91, w+.35), (7.59, 1.61, 5.98), 2.72)
    f.orb("w", (u, v+4.16, w+2.04), (7.44, 1.43, 4.58), 2.52)


def nest():
    """Three sleeping mudlings wrapped in interlaced reeds."""
    f = Form()
    x, y, z = COORD
    f.orb("D", (0, 5.13, -.13), (16.71, 5.13, 9.43), 2.56)
    f.orb("F", (0, 5.46, -.17), (17.01, 4.63, 9.77), 2.84)
    f.orb("E", (0, 13.61, -3.41), (9.23, 10.84, 5.31))
    sleeper(f, 0, 23.59, -3.15, "H", "m", 1)
    sleeper(f, -7.61, 12.37, 2.07, "x", "P", -1)
    sleeper(f, 7.61, 12.37, 2.07, "H", "f", 1)
    # Use two winding bands, with a few loose ends pointing above the rim.
    for sign in (-1, 1):
        f.path("F", [(sign*10, 4, 6), (sign*15, 7.87, 5.72),
                     (sign*17.64, 11.09, 5.26)], (2.37, 1.98, 1.01))
        f.line("G", (sign*9.89, 5.88, 7.31), (sign*16.21, 8.7, 7.21), 1.69, 1.06)
    for i in range(-2, 3):
        u = i*5.56
        w = 9.63-.011*u*u
        f.line("E", (u-2.93, 3.16, w-.7), (u+2.66, 6.69, w), 1.76, 1.73)
        f.line("H", (u-2.57, 6.71, w), (u+2.03, 3.69, w+.28), 1.51, 1.45)
    f.mark("G", (y > 5.31) & (y < 7.87) & (z > 8) & (np.sin(.97*x) > .52), paint=True)
    return f


def shard():
    """A split aureus. The central mint mark ends at a crystal fracture."""
    f = Form()
    x, y, z = COORD
    u, v = x-3.4, y-16.41
    r = np.hypot(u, v)
    f.mark("z", (r < 16.56) & (abs(z) < 3.26))
    f.mark("y", (r < 16.67) & (z > .1) & (z < 3.31))
    f.ring("0", (3.4, 16.41, 2.71), 14.62, 1.88)
    f.ring("L", (3.4, 16.41, -2.41), 14.48, 1.57)
    f.mark("z", (r < 13.69) & (z > 1.77) & (z < 4))
    f.mark("m", (r < 12.41) & (abs(z) < 4.46))
    f.mark("e", (r < 10.67) & (z > 2.66) & (z < 4.44))
    for t in np.arange(0, 2*np.pi, np.pi/5):
        f.orb("w", (3.4+14.1*np.cos(t), 16.41+14.1*np.sin(t), 4.28), 1.62)
    # A sunken brass bezel surrounds the crystalline mint mark.
    f.ring("z", (1.21, 16.42, 3.96), 8.41, 1.28)
    star = (abs(u+2.47)**.61 + abs(v-.6)**.61) <= 4.04
    f.mark("h", star & (z > 3) & (z < 5.37))
    f.mark("@", star & (z > 4.08) & (z < 6.38) & (u+v > -7.47))
    f.mark("K", star & (z > 5.22) & (z < 6.46) & (u < -.82))
    f.orb("W", (.43, 17.87, 6.21), 1.32)
    # Saw through the complete coin to leave an irregular diagonal edge.
    split = np.interp(v, [-17, -9, -6, -.7, 6, 8.7, 17], [-8, -1.9, -4, 4.96, 2.86, 9.59, 6.92])
    f.mark("h", u > split-1.91, paint=True)
    f.mark("@", (u > split-1.46) & (z > 0), paint=True)
    f.mark("K", (u > split-1.48) & (v > 3.55) & (z > 2), paint=True)
    f.grid *= (u < split) & (y > 0)
    return f


def build(folder=None):
    root = Path(folder) if folder is not None else Path(ASSETS).parent
    models = root/"voxel"
    icons = root/"icons"/"status"
    models.mkdir(parents=True, exist_ok=True)
    icons.mkdir(parents=True, exist_ok=True)
    for name, make, yaw in (("buried_chest", chest, -14),
                            ("buried_nest", nest, 0),
                            ("buried_shard", shard, -9)):
        part = make().part({})
        part.pivot = (part.grid.shape[0]*.5, 0, part.grid.shape[2]*.5)
        model = Model(name, [part], "Static. Foot centred. Face +Z.")
        save_model(model, PAL, str(models/(name+".txt")))
        pose = place(rotation(0, yaw, 0), (0, 0, 0))
        icon = render_icon([(p.grid, m, True) for p, m in assemble(model, root=pose)], pitch=10)
        icon.save(icons/(name+".png"))


if __name__ == "__main__":
    build(sys.argv[1] if len(sys.argv) > 1 else None)
