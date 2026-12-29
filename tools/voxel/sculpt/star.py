"""star: the pointed, tidy one. Silver hair running into ice, horns, a white coat with copper points."""
from clay import *


def frost(wave, height):
    """Silver at the top, ice at the ends; height runs from 1 (crown) to 0 (tips)."""
    return pick((1 - height) + 0.13 * wave, "S", 0.22, "T", 0.42, "I", 0.80, "J")


# ---------------------------------------------------------------- head
head = Clay("head", (0, 19, 0), "body")
skull = ball(0, 26.4, 0, 7.6, 7.6, 6.9, 3.2) & (Z < 6)
skull &= abs(X) < curve(Y, (19.5, 3.4), (20.5, 5.0), (21.5, 6.2), (22.5, 7))
head.add(skull, "s")

crown = ball(0, 26.8, -0.8, 8.3, 7.9, 8.0, 2.7)
shade = pick(np.sin(np.radians(TURN) * 9) + curve(Y, (22, -0.9), (33, 0.7)), "I", -1.25, "T", -0.02, "S")
head.add(crown & ~((Z > 0) & (Y < 28.5)) & (Y > 20), shade)
edge = curve(X, (-8.5, 19.5), (-7.5, 20.5), (-6.5, 23), (-5.5, 26.4), (-4.5, 27.4), (-3.5, 27), (-2.5, 25.6), (-1.5, 23.4), (-0.5, 23),
             (0.5, 25.4), (1.5, 27.8), (2.5, 28.2), (3.5, 27.6), (4.5, 27.4), (5.5, 26.4), (6.5, 23), (7.5, 20.5), (8.5, 19.5))
fringe = ball(0, 26.6, -0.4, 8.3, 8.2, 7.8, 3.4) & (Z > -0.5) & (Z < 7) & (Y > edge)
temple = (abs(X) > 7) & (Z > -0.5) & (Z < 5) & (Y < 26)
part = np.where(X < 1, X - (30 - Y) * 0.35, -X + (30 - Y) * 0.15)
part = np.where(abs(X) > 6.8, Z * 1.25 - Y * 0.45 + 2, part * 1.5)
head.add(fringe & ~temple, pick(np.sin(part) + curve(Y, (22, -0.7), (31, 0.6)), "I", -1.2, "T", -0.15, "S"))
head.add(box(-7, -7, 20, 25, 0, 4) | box(6, 6, 20, 25, 0, 4), "s")
head.paint(box(1, 1, 30, 36, -4, 9), "T")

# one eye of ice, one of night
head.picture(["nnnn",
              "nwnK",
              ".KnK",
              ".JKJ"], -6, 26)
head.picture(["nnnn",
              "Tkkn",
              "kkk.",
              "mkm."], 2, 26)
head.picture_side([".nnn", ".Kn.", ".Kn.", ".JK."], 1, 26, -7)
head.picture_side([".nnn", ".kk.", ".kk.", ".mk."], 1, 26, 6)
head.picture(["t.", ".t"], -6, 21)
head.picture([".t", "t."], 4, 21)
head.picture(["tt"], -1, 21)

# laid over the eyes by the clips: closed and glad, or knocked out
def lids(name, left, right):
    p = Clay(name, (0, 24, 6), "head", hidden=True)
    p.picture(right, -6, 26, z=6).picture(left, 2, 26, z=6)
    return p.cut(head.full)


# pointed ears and horns
for sx in (-1, 1):
    ear = tube([(sx * 7, 24.4, -0.5), (sx * 9.4, 25.4, -1.2), (sx * 12.4, 27.0, -2)], (1.7, 1.2, 0.5))
    head.under(ear, "s")
    head.paint(ear & (abs(X) > 7.5) & (abs(X) < 10) & (Z > -1.2) & (Y < 25.6) & (Y > 24), "t")
    horn = tube([(sx * 4.6, 33, 0), (sx * 6.6, 35.4, -0.4), (sx * 8.0, 38, -0.8), (sx * 7.6, 41, -0.4)], (1.8, 1.5, 1.2, 0.6))
    head.under(horn, pick(Y + X * sx * 0.1, "J", 34.6, "I", 37.4, "K", 39.4, "Y"))
    head.paint(horn & (abs(Y - 34.5) < 0.6), "y")

# side locks that end in points
lock = Clay("lock", (0, 22, 3), "head")
for sx in (-1, 1):
    lock.add(tube([(sx * 7.4, 22, 5.4), (sx * 7.6, 17.6, 5.0), (sx * 6.4, 13.4, 5.8)], (1.3, 1.25, 0.5)), frost(np.sin(X * 2), curve(Y, (13, 0.1), (22, 0.85))))

# ---------------------------------------------------------------- long straight hair
hair = Clay("hair", (0, 27, -4), "head")
wave = np.sin(np.radians(TURN) * 9 + Y * 0.12)
half = curve(Y, (4, 7.6), (10, 8.6), (16, 8.0), (22, 7.8), (28, 7.4))
back = curve(Y, (4, -9.4), (10, -8.4), (16, -6.6), (22, -5.4), (28, -4.6))
deep = curve(Y, (4, 2.6), (10, 3.4), (16, 3.6), (28, 3.8))
mass = (abs(X / half) ** 2.6 + abs((Z - back) / deep) ** 2.6 <= 1) & (Y < 27)
# five long points along the lower edge
tips = 4.5 + 5.5 * abs(((X + 2 + 40) % 4) / 2 - 1) ** 1.2 + abs(X) * 0.35
hair.add(mass & (Y > tips), frost(wave, curve(Y, (4, 0.02), (12, 0.30), (26, 1.0))))
for sx in (-1, 1):
    hair.add(tube([(sx * 7.6, 17, -7), (sx * 10.0, 11, -8.4), (sx * 13.4, 7.6, -9)], (1.6, 1.5, 0.5)), frost(wave, curve(Y, (6, 0.0), (18, 0.6))))
hair.cut((Z > -4.4) & (abs(X) < 6) & (Y < 19))

# ---------------------------------------------------------------- body
body = Clay("body", (0, 14, 0))
body.add((abs(X) < curve(Y, (13, 3.4), (15, 3.8), (18, 4.8), (20, 3))) & (abs(Z) < 3) & (Y > 12) & (Y < 19), "S")
body.add((np.hypot(X, Z) < 3.3) & (Y > 18) & (Y < 20), "S")
body.picture(["nn", "mm", "mm", "nn", "nn"], -1, 18)
body.picture([".Y.", "yIy"][:1], -1, 18, z=3)
body.picture(["yYYy"], -2, 18, z=3)
body.picture(["II", "II"], -1, 17, z=3)
body.picture(["zyyz"], -2, 14, z=3)
# shoulders: white on the right, a piece of night with thorns on the left
body.add(ball(-4, 18, 0, 2.6, 1.6, 3), "S")
body.add(ball(4.4, 18.0, 0, 3.0, 2.0, 3.6), "m")
body.under(tube([(5.6, 19, -0.6), (8.4, 22.6, -1.6)], (1.2, 0.5)) | tube([(6.4, 18.6, 1.4), (9.4, 20.6, 1.4)], (1.0, 0.5)), "n")
body.paint((X > 7.4) & (Y > 20), "y")

# ---------------------------------------------------------------- arms
arm_r = Clay("arm_r", (-4.8, 17.4, 0), "body")
arm_r.add(tube([(-5.6, 17.2, 0.2), (-7.6, 13.6, 1.0), (-8.4, 11.6, 1.6)], (1.5, 1.7, 2.3)), "S")
arm_r.paint(abs(Y - X * 0.35 - 18.0) < 0.6, "n")
arm_r.paint(Y < 11.4, "n")
arm_r.add(tube([(-8.8, 10.4, 1.8), (-9.2, 9.0, 2.2)], (1.3, 1.3)), "m")
arm_r.paint((Y < 12.4) & (Y > 11.4), "y")
arm_l = Clay("arm_l", (4.8, 17.4, 0), "body")
arm_l.add(tube([(5.8, 17.0, 0.2), (7.4, 14.6, 0.8)], (2.0, 2.2)), "m")
arm_l.under(tube([(7.4, 14, 0.8), (8.4, 11.6, 1.6)], (1.5, 1.5)), "S")
arm_l.under(tube([(8.6, 11, 1.7), (9.2, 9.0, 2.2)], (1.4, 1.3)), "m")
arm_l.paint((Y < 12) & (Y > 11), "Y")

# ---------------------------------------------------------------- skirt of night
skirt = Clay("skirt", (0, 14, 0), "body")
wide = curve(Y, (5, 7.8), (7, 7.2), (10, 5.8), (14, 3.7))
r = np.hypot(X, Z / 0.95)
pleat = np.sin(np.radians(TURN) * 9)
skirt.add((r < wide * (1 + 0.03 * pleat)) & (Y > 6) & (Y < 14), pick(pleat, "n", 0.65, "m"))
skirt.paint((Y < 8) & (Y > 7), "p")
stars = noise(21) > 0.955
skirt.paint(stars & (Y > 8) & (Y < 13), "S")
skirt.picture(["y", "I", "y"], -1, 11).picture(["I"], 0, 10).picture(["I"], -2, 10)


def coat(name, points, breadth, pivot, foot=4):
    """One panel of the coat: white above, copper at the point."""
    p = Clay(name, pivot, "body")
    pts = np.array(points, float)
    for (a, b, wa, wb) in zip(pts, pts[1:], breadth, breadth[1:]):
        for t in np.linspace(0, 1, 40):
            c, w = a + (b - a) * t, wa + (wb - wa) * t
            tangent = np.array([c[2], 0, -c[0]]); tangent /= max(np.linalg.norm(tangent), 1e-6)
            for u in np.linspace(-w, w, 24):
                q = c + tangent * u
                x, y, z = (int(np.floor(v)) for v in (q[0], q[1] + 0.0, q[2]))
                for k in (0, 1):
                    n = np.array([c[0], 0, c[2]]); n /= max(np.linalg.norm(n), 1e-6)
                    xx, zz = int(np.floor(q[0] - n[0] * k * 0.8)), int(np.floor(q[2] - n[2] * k * 0.8))
                    p.g[xx + 36, y + LOW, zz + 36] = PAL.index["S"]
    p.paint(Y < foot + 4.4, "v").paint(Y < foot + 3, "G").paint(Y < foot + 2, "p").paint(Y < foot - 1.4, "a")
    return p


front_l = coat("coat_l", [(3.4, 13.5, 3.2), (5.8, 10.0, 6.0), (7.4, 7.4, 7.2), (8.4, 6.0, 8.2)], (1.6, 2.0, 1.2, 0.3), (0, 14, 0), 6)
front_r = coat("coat_r", [(-3.4, 13.5, 3.2), (-5.8, 10.0, 6.0), (-7.4, 7.4, 7.2), (-8.4, 6.0, 8.2)], (1.6, 2.0, 1.2, 0.3), (0, 14, 0), 6)
tail_l = coat("tail_l", [(3.6, 13.5, -3), (6.6, 8.5, -6.2), (10.0, 4, -7.6), (13.0, 1.2, -9.4)], (3.4, 4.2, 2.6, 0.3), (2, 14, -2))
tail_r = coat("tail_r", [(-3.6, 13.5, -3), (-6.6, 8.5, -6.2), (-10.0, 4, -7.6), (-13.0, 1.2, -9.4)], (3.4, 4.2, 2.6, 0.3), (-2, 14, -2))

# a piece of night sky hanging from her left shoulder
cape = Clay("cape", (5, 18, -2), "body")
for t in np.linspace(0, 1, 60):
    y = 18.5 - 13.5 * t
    cx, cz, w = 6.4 + 4.6 * t, -2.6 - 5.6 * t, curve(t, (0, 2.2), (0.5, 3.4), (0.8, 2.6), (1, 0.4))
    cape.add((abs(Y - y) < 0.6) & (abs((X - cx) * 0.62 + (Z - cz) * 0.78) < w) & (abs((X - cx) * 0.78 - (Z - cz) * 0.62) < 1.05), "m")
cape.paint(noise(31) > 0.93, "S")
cape.paint(Y < 8, "n")
cape.paint(Y < 6, "p")

# ---------------------------------------------------------------- black hole that hangs beside her left arm
hole = Clay("hole", (12.5, 14.5, 3.5))
hx, hy, hz = X - 12.5, Y - 14.5, Z - 3.5
hole.add(np.sqrt(hx**2 + hy**2 + hz**2) < 2.3, "k")
ring = Clay("ring", (12.5, 14.5, 3.5), "hole")
rr = np.hypot(hx, hz)
ring.add((rr > 3.1) & (rr < 4.6) & (abs(hy) < 0.6), pick(rr + 0.9 * np.sin(np.arctan2(hx, hz) + 1), "X", 3.9, "Y"))


def leg(name, sx):
    p = Clay(name, (sx * 2.4, 9, 0))
    x = X - sx * 2.5
    p.add((abs(x) < 1.5) & (abs(Z) < 1.6) & (Y > 0) & (Y < 10), "n")
    p.add((abs(x) < 2) & (abs(x) < curve(Z, (2, 2.1), (6, 0.6))) & (Z > -2) & (Z < curve(Y, (0.5, 6), (1.5, 5), (2.5, 3))) & (Y > 0) & (Y < 3), "m")
    p.under((abs(x) < 2) & (abs(Z) < 2) & (Y > 5) & (Y < 6), "p")
    p.paint((Y > 5) & (Y < 6), "p")
    p.paint((Y > 3) & (Y < 5) & (abs(x) < 0.6) & (Z > 0), "y")
    p.cut((Z > -1) & (Z < 1) & (Y < 1))
    return p


note = """Star, the pointed one: silver hair running into ice, horns with ember tips, a white coat with copper points.
Rows are seen from above: left to right is x (her right hand comes first), top to bottom is z (her back comes first)."""
glad = lids("glad", ["ssss", "snss", "nsns", "ssss"], ["ssss", "ssns", "snsn", "ssss"])
dizzy = lids("dizzy", ["nsns", "snss", "nsns", "ssss"], ["snsn", "ssns", "snsn", "ssss"])
model = build("star", [body, head, glad, dizzy, hair, lock, arm_l, arm_r, skirt, front_l, front_r, tail_l, tail_r, cape, hole, ring,
                       leg("leg_l", 1), leg("leg_r", -1)], note)
if __name__ == "__main__":
    write(model)
