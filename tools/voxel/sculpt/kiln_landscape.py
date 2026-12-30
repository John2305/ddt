"""Night pottery village. The five chambers share a slope and a flue."""
import numpy as np

from forms import Form, save


def slab(f, colour, center, radii):
    f.orb(colour, center, radii, 8)


def wheel(f, x, y, z, shape, colour, rings=(), hollow=0):
    """Turn a profile around the vertical axis. Open the lip to the last few courses."""
    heights, radii = zip(*shape)
    r, h = max(radii), heights[-1]
    s, (u, v, w) = f.region((x-r, y, z-r), (x+r, y+h, z+r))
    local = v-y
    radius = np.interp(local, heights, radii)
    reach = np.hypot(u-x, w-z)
    body = (reach <= radius) & (local >= 0) & (local <= h)
    if hollow:
        body &= (local < h-hollow) | (reach >= radius-2)
    f.mark(colour, body, s)
    for low, high, ink in rings:
        f.mark(ink, body & (local >= low) & (local < high), s)


def arch(f, x, y, z, r, rise, depth, ink):
    """A semicircular head over two straight jambs, seen in elevation."""
    s, (u, v, w) = f.region((x-r, y, z-depth), (x+r, y+rise+r, z+depth))
    dist = np.hypot(u-x, np.maximum(0, v-y-rise))
    f.mark(ink, (dist <= r) & (v >= y) & (abs(w-z) <= depth), s)


def flue(f, x, y, z, h, r):
    wheel(f, x, y, z,
          [(0, r+2), (5, r+2), (6, r), (h-8, r-1), (h-5, r-1),
           (h-4, r+1), (h-2, r+1), (h, r)], "7",
          [(0, 6, "e"), (h*.36, h*.36+2, "f"), (h-10, h-8, "E"),
           (h-7, h-4, "e"), (h-4, h-2, "f"), (h-2, h, "i")], hollow=4)
    f.orb("l", (x, y+h-4, z), (r-2, 1.2, r-2))
    f.line("E", (x, y+8, z+r-.8), (x, y+13, z+r-1.4), 2)
    f.line("H", (x, y+8, z+r), (x, y+12, z+r-.6), 1.22)


def ridge():
    f = Form()
    # A continuous blue roof line rides up the bank one chamber at a time.
    for i in range(5):
        x, y = -32+16*i, 6*i
        slab(f, "e", (x, (y+9)/2, 0), (8.2, (y+9)/2, 6))
        slab(f, "7", (x, y+10, 0), (8.2, 8, 6.5))
        arch(f, x, y+3, 6, 6, 5, 2, "E")
        arch(f, x, y+4, 8, 4, 4, 1.2, "D")
        arch(f, x, y+4, 9, 2.8, 3, 1, "p")
        f.line("Y", (x-1, y+5, 10), (x+.5, y+8+i%2, 10), 1.9, 1.05)
        slab(f, "F", (x, y+3, 8), (5, 1.2, 2.4))
        slab(f, "l", (x, y+16, 0), (10, 1.6, 9))
        f.orb("e", (x, y+17, 0), (9, 3.7, 8), 3)
        for s in (-1, 1):
            f.line("f", (x, y+17, 8), (x+s*10, y+19, 8), 1.5, 1.2)
        f.line("f", (x-7, y+20, 0), (x+7, y+20, 0), 1.4)
        if i in (0, 2, 4):
            h = 10 if i != 4 else 15
            f.line("e", (x+2, y+18, 0), (x+2, y+17+h, 0), 3, 2.3)
            slab(f, "i", (x+2, y+17+h, 0), (3.7, 1.25, 3))
    for k in range(1, 5):
        x, y = -32+16*k, 6*k
        for j in range(2):
            slab(f, "f", (x-11+j*8, y-4+j*3, 7), (4.3, 1.6, 3))
        f.line("7", (x+5, 3, 5), (x+5, y-2, 5), 2.6)
    save("kiln_ridge", [f])


def stacks():
    f = Form()
    for x, y, z, r in [(-16, 35, -3, 5), (1, 56, -1, 6), (17, 26, 3, 5)]:
        flue(f, x, 0, z, y, r)
    # Wind carries the ash to one side, even when the group is reflected.
    for x, y, z, size in [(-16, 35, -3, 3.2), (1, 56, -1, 4.2)]:
        drift = .33 if x < 0 else 1
        f.path("f", [(x, y-2, z), (x-2, y+5, z), (x+5*drift, y+8, z),
                     (x+3*drift, y+13, z), (x+12*drift, y+16, z)],
               [1.5, 2, 2.5, size, size*.8])
        f.orb("f", (x+9*drift, y+18, z), (size*1.45, size, size))
        f.orb("f", (x+16*drift, y+16, z), (size, size*.65, size))
    slab(f, "e", (0, 3, 1), (25, 3, 9.5))
    slab(f, "f", (0, 6, 1), (26, 1.4, 10))
    save("kiln_stacks", [f])


def firebox():
    f = Form()
    flue(f, 11, 9, -6, 35, 5)
    arch(f, 0, 1, -1, 22, 13, 11, "7")
    arch(f, 0, 1, 10, 20, 12, 3, "E")
    # Wedge-shaped bricks around the opening.
    s, (x, y, z) = f.region((-20, 3, 11), (20, 32, 15))
    a = np.arctan2(y-12, x)
    ring = (np.hypot(x, y-12) <= 19.75) & (y >= 12) & (z < 15)
    for k in range(11):
        sector = (a >= k*np.pi/11+.017) & (a < (k+1)*np.pi/11-.017)
        f.mark("FEpFEHEFpEF"[k], ring & sector, s)
    for sign in (-1, 1):
        for j in range(3):
            slab(f, "FEF"[j], (sign*17, 4+j*3.5, 13), (3.1, 1.8, 2.2))
        slab(f, "f", (sign*21, 6, 5), (3, 6, 8))
        slab(f, "7", (sign*21, 12, 5), (3.6, 1.4, 9))
    arch(f, 0, 2, 14, 14, 10, 2, "D")
    arch(f, 0, 3, 15, 12.5, 9, 1.5, "l")
    # Three long tongues and the coals are behind the grate.
    for x, h, end in [(-7, 13, -6), (0, 20, -2), (7, 15, 9)]:
        f.path("p", [(x, 6, 16), (x+1, h-5, 16), (end, h, 16)], [4.5, 3.6, 1.1])
        f.line("Y", (x, 6, 17), (x+1, h-4, 17), 3.3, 1.2)
    f.orb("X", (-1, 6, 18), (9, 3.5, 1.6))
    for x in (-9, -3, 3, 9):
        f.line("D", (x, 3, 20), (x, 10, 20), 1.2)
    f.line("E", (-14, 9, 20), (14, 9, 20), 1.35)
    slab(f, "e", (0, 1.5, 4), (25, 1.6, 17.5))
    slab(f, "7", (0, 3, 17), (18, 1.4, 6))
    save("kiln_firebox", [f])


def bottle(f, x, y, z, body, band):
    wheel(f, x, y, z,
          [(0, 3.5), (2, 3.5), (6, 5), (8, 4.5), (10, 2.5), (12, 2.4), (13, 3.4),
           (15, 3.4)], body, [(0, 2, band), (7, 9, band), (13, 15, band)], 2)


def bowls(f, x, y, z, n):
    for k in range(n):
        wheel(f, x, y+3*k, z, [(0, 3), (1, 3), (4, 6), (6, 6.3)],
              "i", [(4, 6, "T")], hollow=3)


def shed():
    f = Form()
    slab(f, "e", (0, 2, 0), (27, 2, 10))
    slab(f, "7", (0, 4, 0), (28, 1.6, 11))
    # Tempered paper windows behind the workbench.
    slab(f, "D", (-7, 19, -6), (15, 15, 1.6))
    slab(f, "H", (-7, 20, -4), (13, 11, 1.5))
    for x in range(-18, 5, 5):
        slab(f, "E", (x, 20, -2), (1.1, 11, 1.2))
    for y in (10, 22, 28):
        slab(f, "E", (-7, y, -2), (14, 1.3, 1.2))
    for x in (-23, 8, 23):
        f.line("D", (x, 5, 5), (x, 34, 5), 2.25)
        for y in (7, 29):
            slab(f, "F", (x, y, 5), (3.5, 1.8, 3.5))
        f.line("E", (x, 22, 5), (x+(-8 if x == 23 else 8), 32, 5), 1.6)
    slab(f, "F", (0, 33, 5), (29, 2.5, 3))
    slab(f, "D", (-7, 9, 5), (15, 4, 4))
    slab(f, "F", (-7, 13, 5), (16, 1.6, 5.5))
    bottle(f, -13, 14, 5, "T", "P")
    bowls(f, -1, 14, 5, 2)
    # A pair of split indigo curtains with a round porcelain shop mark.
    for x in (12, 19):
        slab(f, "P", (x, 23, 9), (3.3, 8.4, 1.5))
    f.ring("T", (15.5, 23, 10), 4.5, 1.18)
    f.line("T", (15.5, 21, 10), (15.5, 25, 10), 1.5, 1.1)
    # A swept tile roof: the eaves flare and curl up at all four corners.
    s, (x, y, z) = f.region((-35, 30, -13), (35, 52, 13))
    curve = (abs(x)/34)**4
    top = 47 - 13*(abs(z)/13)**.72 + 6*curve
    span = 23 + np.where(z < 0, 4, 12)*abs(z)/13
    roof = (abs(x) < span) & (y <= top) & (y > top-4)
    gable = (abs(x) < span) & (y > 32+4*curve) & (y <= top)
    f.mark("e", gable, s)
    f.mark("e", roof, s)
    f.mark("f", roof & (y > top-1.8) & ((x+2)%5 < 2), s)
    f.mark("i", roof & (abs(z) > 11.2) & (y > top-2.3), s)
    for sign in (-1, 1):
        f.path("f", [(0, 46, 0), (sign*21, 47, 0), (sign*26, 50, 0)],
               [2.2, 2.3, 1.35])
        f.orb("i", (sign*26, 50, 0), 2.1)
        f.line("E", (sign*22, 33, 7), (sign*32, 37, 8), 1.5)
    save("kiln_shed", [f])


def rack():
    f = Form()
    # Mortised shelves keep the vessels separated in silhouette.
    for sign in (-1, 1):
        x = 22*sign
        f.line("E", (x, 2, 0), (x, 47, 0), 2.4)
        slab(f, "D", (x, 2, 0), (3.8, 2, 7))
        for y in (4, 23, 42):
            f.line("F", (x, y+.2, -5), (x, y+.2, 5), 1.7)
            f.orb("G", (x, y+.2, 5.3), 1.3)
    for y in (4, 23, 42):
        slab(f, "E", (0, y, 0), (26, 1.6, 6.1))
        slab(f, "F", (0, y+.8, 0), (26, 1, 6.3))
    for x in (-13, -1):
        bottle(f, x, 6, 0, "9" if x == -13 else "i", "P")
    bowls(f, 12, 6, 0, 3)
    for x in (-11, 10):
        f.orb("T", (x, 33, 0), (8, 8, 2.2))
        f.ring("P", (x, 33, 1), 6.5, 1.45)
        f.orb("i", (x, 33, 2), (3, 3, 1.3))
        for d in (-1, 1):
            f.line("E", (x+d*4, 25, 3), (x+d*4, 28, 3), 1.2)
    bottle(f, -8, 44, 0, "T", "h")
    bowls(f, 8, 44, 0, 1)
    save("kiln_rack", [f])


def vase():
    f = Form()
    wheel(f, 0, 0, 0, [(0, 9), (2, 9), (4, 8), (10, 9), (20, 13), (25, 14),
                       (29, 13), (33, 10), (36, 6), (39, 5), (44, 5), (46, 7),
                       (48, 7)], "T", [(0, 2, "P"), (5, 7, "i"), (28, 30, "P"),
                                       (33, 35, "i"), (44, 46, "h"), (46, 48, "P")], 5)
    # Cobalt lotus and a pair of sweeping leaves painted onto the curved body.
    s, (x, y, z) = f.region((-15, 7, -15), (15, 28, 15))
    for sign in (-1, 1):
        u, v = sign*x, y-12
        leaf = ((u-.82*v)/3.2)**2 + ((v-5)/5.5)**2 < 1
        f.mark("P", leaf & (abs(z) > 5), s, paint=True)
        side = (abs(x) > 7) & (abs(z) < 9) & (abs(v-3 + (u-9)*.27) < 1.28)
        f.mark("h", side, s, paint=True)
    f.mark("h", (x/2.8)**2+((y-21)/6.4)**2 < 1, s, paint=True)
    save("kiln_vase", [f])


def saggars():
    f = Form()
    for x, z, n in [(-9, -1, 3), (10, 2, 2)]:
        for k in range(n):
            wheel(f, x, k*8, z, [(0, 8), (2, 8), (3, 9), (7, 9), (8, 8.5)],
                  "F" if (k+n)%2 else "7", [(0, 2, "E"), (6, 8, "G")],
                  hollow=5 if k == n-1 and x > 0 else 0)
            slab(f, "D", (x+2-k*2, 5+k*8, z+8), (2.4, 1.4, 1.35))
    bowls(f, -9, 24, -1, 1)
    save("kiln_saggars", [f])


def steps():
    f = Form()
    for i in range(5):
        y = 4*i
        x = -27.5+11*i
        slab(f, "e", ((x+27.5)/2, y+2, 0), ((27.5-x)/2, 2.1, 7))
        slab(f, "i", (x+5.5, y+3.5, 0), (6.5, 1.35, 9))
        for j in range(1, 5-i):
            slab(f, "7f"[j%2], (x+5.5+11*j, y+2, 7), (5.3, 2, 1.6))
    for x, y in [(-20, 4), (22, 20)]:
        slab(f, "e", (x, y+5, -6), (2.5, 6, 2.5))
        slab(f, "7", (x, y+11, -6), (3.6, 1.6, 3.6))
        f.orb("i", (x, y+13, -6), 2.3)
    f.path("F", [(-20, 14, -6), (-5, 17, -6), (8, 22, -6), (22, 30, -6)], 1.35)
    for x, y in [(-17, 4), (6, 12), (18, 20)]:
        f.line("g", (x-3, y, 8), (x+1, y, 8), 1.55)
        f.orb("h", (x-2, y+1, 8), (2.1, 1.25, 1.4))
    save("kiln_steps", [f])


def bellows():
    f = Form()
    # Brass air pipe on the left, pleated leather and a wooden pull on the right.
    for x in (-13, 11):
        slab(f, "E", (x, 3, 0), (3, 3, 7))
    for k in range(5):
        x = -11+5*k
        f.orb("D", (x, 11, 0), (4.3, 7.2, 6.1), 4)
        f.orb("F", (x, 11, 0), (1.4, 8.3, 7.4), 4)
    for x in (-15, 13):
        slab(f, "7", (x, 11, 0), (2.4, 10, 8.3))
        for y in (5, 16):
            f.orb("G", (x, y, 8), 1.5)
    f.line("z", (-18, 10, 0), (-26, 9, 0), 4, 2)
    f.line("G", (-19, 10, 0), (-21, 10, 0), 3.8, 3)
    f.line("E", (14, 11, 0), (25, 11, 0), 2.1)
    f.line("G", (25, 6, 0), (25, 16, 0), 1.8)
    save("kiln_bellows", [f])


def bamboo():
    f = Form()
    f.line("g", (0, 1.4, 0), (-2, 16, 0), 1.5, 1.25)
    f.line("g", (0, 1.4, 0), (5, 10, 1), 1.5, 1.25)
    for x, y, u, v, ink in [(-2, 14, -11, 11, "h"), (-2, 15, 6, 18, "g"),
                            (4, 9, 13, 7, "h"), (0, 6, -8, 3, "g"), (0, 4, 7, 2, "P")]:
        f.path(ink, [(x, y, 0), ((u+x)/2, (v+y)/2+1.6, 1), (u, v, 1)],
               [1.35, 2.05, 1.05])
    save("kiln_bamboo", [f])


def shards():
    f = Form()
    # A chipped section of blue-rimmed bisque and a smaller buried fragment.
    s, (x, y, z) = f.region((-9, 0, -4), (10, 11, 5))
    face = (x >= -7+y*.25) & (x <= 8-1.25*y) & (y < 9+x*.24)
    chip = face & (abs(z+.06*x*x-.23*y) < 1.63)
    f.mark("T", chip, s)
    f.mark("P", chip & (y >= 6+x*.24), s)
    f.orb("F", (6, 2, 2), (4, 2, 2), 4)
    f.orb("h", (5, 3, 2), (3, 1.4, 2.1))
    save("kiln_shards", [f])


def clay():
    f = Form()
    slab(f, "E", (-1, 2, -1), (9, 2, 5))
    slab(f, "F", (1, 5, 0), (9, 2, 5))
    f.orb("p", (-3, 8, -1), (6, 3, 4), 4)
    f.line("H", (-6, 9, 2), (-2, 9, 2), 1.25)
    f.line("E", (-4, 5, 5), (-1, 5, 5), 1.3)
    save("kiln_clay", [f])


def ember():
    f = Form()
    f.line("Y", (0, -1, 0), (1, 3, 0), 2.12, 1.06)
    f.orb("X", (-.4, -1, .7), (1.6, 2, 1.3))
    save("kiln_ember", [f])


if __name__ == "__main__":
    ridge()
    stacks()
    firebox()
    shed()
    rack()
    vase()
    saggars()
    steps()
    bellows()
    bamboo()
    shards()
    clay()
    ember()
