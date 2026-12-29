"""tide: the round, fluffy one. Orange curls, a flower, ivory over night blue."""
from clay import *


def strands(wave, height, low=0.2, high=0.74):
    """Broad, quiet locks of hair: dark in the grooves, light on the crests, lighter towards the top."""
    return pick(0.5 + 0.36 * wave + 0.14 * height, "a", low, "b", high, "c")


# ---------------------------------------------------------------- head
head = Clay("head", (0, 19, 0), "body")
skull = ball(0, 26.4, 0, 7.6, 7.6, 6.9, 3.2) & (Z < 6)
skull &= abs(X) < curve(Y, (19.5, 4.2), (20.5, 5.6), (21.5, 6.6), (22.5, 7))
head.add(skull, "s")

crown = ball(0, 27.0, -0.8, 8.8, 7.9, 8.2, 2.6)
tone = strands(np.sin(np.radians(TURN) * 8), curve(Y, (20, -1), (33, 0.8)))
face_gap = (Z > -0.4 - (Y < 25) * 0.8) & (Y < 28.5)
head.add(crown & ~(face_gap & (Z > 0)) & (Y > 20) & ~(face_gap & (Y < 24)), tone)
# the fringe: parted above her left eye, sweeping down over the right one, one cube thick
edge = curve(X, (-8.5, 19.5), (-7, 20.6), (-5, 21.6), (-2, 22), (-1, 22.6), (0, 24), (1, 26), (2, 27.8), (3.5, 27.8), (5, 26.8), (6, 25.5), (7, 24), (8.5, 22.5))
sweep = np.sin((X - (28 - Y) * 0.45) * 1.25 + 0.6)
fringe = ball(0, 26.6, -0.4, 8.7, 8.3, 7.8, 3.4) & (Z > -0.5) & (Z < 7) & (Y > edge)
temple = (abs(X) > 7) & (Z > -0.5) & (Z < 5) & (Y < 26)
fringe &= ~temple
head.add(fringe, strands(sweep, curve(Y, (21, -0.5), (30, 0.6))))
# ring of shine
ring = abs(Y - (30.6 + 0.9 * np.sin(np.radians(TURN) * 5 + 1.2))) < 0.6
head.paint(ring & head.skin() & (Z > -3) & (abs(np.sin(np.radians(TURN) * 2.5 + 1)) > 0.30), "d")
head.paint(ball(-2.5, 34.3, 1, 3.4, 1.3, 1.6) & head.skin(), "d")
head.paint(box(2, 2, 30, 36, -4, 9), "a")

# face
head.picture(["kkkk",
              "wkyk",
              "yky.",
              "yyy.",
              ".z.."], 2, 26)
head.picture([".tt", "tt."], 3, 21)
head.picture(["pp"], 0, 21)
head.picture([".aa."], 2, 28)
# the same eye seen from the side, and a lowered lash behind the fringe on the other side
head.picture_side(["kkk", "yk.", "yk.", "yy."], 2, 26, 6)
head.add(box(-7, -7, 20, 25, 0, 4), "s")
head.picture_side([".kkk", "..yk", "..yk", ".tyy"], 1, 25, -7)

# laid over the eye by the clips: closed and glad, or knocked out
def lids(name, rows, corners):
    p = Clay(name, (0, 24, 6), "head", hidden=True)
    for x in corners:
        p.picture(rows, x, 26, z=6)
    return p.cut(head.full)


# braid round the back of the head
braid = ball(0, 27.0, -0.8, 9.6, 8.0, 9.1, 2.6) & (abs(Y - 27) < 1.6) & (Z < -1.5)
twist = (np.floor((TURN + 360) / 10) + np.floor(Y)) % 3
head.add(ball(0, 26.4, -0.8, 9.5, 8.0, 9.2, 2.6) & (abs(Y - 24.5) < 1.1) & (Z < -1.5), "k")  # a ribbon under the braid
head.add(braid, np.select([twist == 0, twist == 1], [PAL.index["a"], PAL.index["c"]], PAL.index["b"]).astype(np.uint8))

# flower above her left ear: a full dome, neighbouring petals in turn lighter and darker
fx, fy, fz = X - 8.5, Y - 31.5, Z - 0.4
phi, rho = np.degrees(np.arctan2(fx, fy)) + 360, np.hypot(fx, fy)
petal = abs(np.sin(np.radians(phi) * 4 + np.pi / 2))  # 1 in the middle of a petal, 0 between two
dome = 3.2 + 4.2 * np.sqrt(np.clip(1 - (rho / 5.4) ** 2, 0, 1)) + 0.8 * ((rho > 2.3) & (rho < 3.1))
bloom = (rho < 3.9 + 1.2 * petal) & (fz < dome) & (fz > 3.2 - 5 * np.sqrt(np.clip(1 - (rho / 5) ** 2, 0, 1)))
head.add(bloom, np.where((phi + 22.5) // 45 % 2 == 0, PAL.index["d"], PAL.index["c"]).astype(np.uint8))
head.paint(bloom & (rho > 2.3) & (petal < 0.30), "a")
head.paint(bloom & (rho < 2.3), "b")
head.paint(bloom & (rho < 1.6) & (fz > 3), "y")
# the same flower seen from the side
ex, ez = Y - 31.5, Z - 3
phi, rho = np.degrees(np.arctan2(ex, ez)) + 360, np.hypot(ex, ez)
flank = bloom & (X > 11)
head.paint(flank & (abs(np.sin(np.radians(phi) * 4 + np.pi / 2)) < 0.30) & (rho > 1.9), "a")
head.paint(flank & (rho > 1.2) & (rho < 2.3), "c")
head.paint(flank & (rho < 1.2), "y")
# black bow under the flower
bow = tube([(8.6, 26, -1), (11.6, 27, -2.4)], (0.9, 1.8)) | tube([(8.6, 25.6, -1), (11.2, 22.8, -2)], (0.9, 1.5))
bow |= tube([(8.6, 24.6, -2), (9.6, 21, -3.4), (11, 18.0, -4)], (1.0, 0.8, 0.8))
head.under(bow, "k")
head.dots([(7, 21, 1), (7, 20, 1)], "h").dots([(7, 22, 1)], "y")
# a loose curl on top
head.dots([(-1, 35, -1), (-2, 36, -1), (-3, 36, 0), (-4, 35, 0)], "c")

# ---------------------------------------------------------------- one long curl in front of her right shoulder
lock = Clay("lock", (-8, 22, -1), "head")
for i, y in enumerate(np.arange(21.5, 13.4, -0.25)):
    a = i * 0.36
    lock.add(ball(-8.0 + 0.7 * np.sin(a), y, 0.6 + 0.7 * np.cos(a), 1.4, 0.8, 1.4), "abcb"[int(a * 1.3) % 4])

# ---------------------------------------------------------------- the big mass of curls behind
hair = Clay("hair", (0, 27, -4), "head")
wave = np.sin(np.radians(TURN) * 8 + np.sin(Y * 0.5) * 1.3)
half = curve(Y, (12, 8), (15, 9.4), (19, 9), (24, 8.4), (28, 8))
deep = curve(Y, (12, 4.4), (15, 5.2), (19, 5.4), (24, 5.6), (28, 5))
bump = 1 + 0.05 * wave
mass = (abs(X / (half * bump)) ** 2.4 + abs((Z + 3.4) / (deep * bump)) ** 2.4 <= 1) & (Z < -2.2) & (Y > 11) & (Y < 27)
hair.add(mass, strands(wave, curve(Y, (12, -0.6), (18, 0.2), (26, 0.0))))
# ringlets along the lower edge, parted in the middle so that the bow at her waist shows from behind
for k, a in enumerate((-1, -0.74, -0.49, -0.27, 0.27, 0.49, 0.74, 1)):
    bend = a * 104
    ex, ez = np.sin(np.radians(bend)), -np.cos(np.radians(bend))
    foot = 11.6 + 1.3 * (k % 2) + 0.6 * abs(a) - 1.4 * (abs(a) > 0.6)
    for y in np.arange(20, foot, -0.25):
        t = (20 - y) / (20 - foot)
        out = 7.6 + 3.6 * np.sin(t * 2.0) + 0.6 * np.sin(y * 0.9 + k)
        fat = curve(t, (0, 1.2), (0.45, 2.3), (0.8, 2.2), (1, 1.1))
        cx, cz = ex * out * 1.06, -2.6 + ez * out * 0.80
        lap = ((Y * 0.95 + (X - cx) * (1 if a <= 0 else -1) * 0.75 + k * 1.7) % 4.4) / 4.4
        hair.add(ball(cx, y, cz, fat, 0.7, fat), pick(lap, "a", 0.2, "b", 0.62, "c"))
hair.cut((Z > -4.6) & (abs(X) < 6) & (Y < 19))
hair.cut((abs(X) < curve(Y, (10, 6.2), (14, 5.4), (17, 3.6), (20, 0.4))) & (Y < 20) & (Z < -4))

# ---------------------------------------------------------------- body
body = Clay("body", (0, 14, 0))
body.add((abs(X) < curve(Y, (13, 3.6), (15, 4), (18, 4.6), (20, 3))) & (abs(Z) < 3) & (Y > 12) & (Y < 19), "w")
body.paint(Y < 15, "r")
body.add((np.hypot(X, Z) < 3.2) & (Y > 18) & (Y < 20), "v")
body.add(ball(0, 18.0, 0, 6.0, 1.7, 4.4) & (X < 0), "w").add(ball(0, 18.0, 0, 6.0, 1.7, 4.4) & (X > 0), "h")
body.picture(["wwww", "vwwv"], -2, 16, z=3)
body.picture(["kk..kk", "kkkkkk", ".k..k."], -3, 18, z=4)
body.picture(["yc", "cy"], -1, 18, z=5)

# the large wine bow at the back of her waist
bow_ = Clay("bow", (0, 14.4, -5), "body")
for sx in (-1, 1):
    bow_.add(tube([(sx * 0.8, 14.2, -7.4), (sx * 4.4, 16.0, -9.0)], (1.1, 2.7)) & (Z < -4), "r")
    bow_.add(tube([(sx * 1.0, 13.2, -7.6), (sx * 2.8, 9.6, -10.2), (sx * 3.8, 7.4, -11.6)], (1.0, 1.5, 1.2)), "r")
    bow_.paint(ball(sx * 4.6, 16.6, -10.4, 1.5, 1.6, 1.6), "k")
bow_.add(tube([(0, 14.4, -4), (0, 14.4, -8.6)], (1.9, 1.7)), "y")

# ---------------------------------------------------------------- arms
arm_r = Clay("arm_r", (-4.8, 17.4, 0), "body")
arm_r.add(tube([(-5.6, 17.0, 0.4), (-7.8, 13.6, 1.4)], (1.9, 2.4)), "w")
arm_r.add(tube([(-8.4, 12.4, 1.8), (-9.0, 11.2, 2.2)], (1.5, 1.6)), "v")
arm_r.add(tube([(-9.2, 10.2, 2.4), (-9.4, 9.6, 2.6)], (1.35, 1.3)), "s")
arm_l = Clay("arm_l", (4.8, 17.4, 0), "body")
arm_l.add(tube([(5.6, 17.0, 0.4), (7.4, 14.4, 1.2)], (2.0, 2.3)), "h")
arm_l.under(tube([(7.8, 13.8, 1.4), (8.8, 11.2, 2.2), (9.2, 9.6, 2.6)], (1.5, 1.5, 1.5)), "g")
arm_l.paint((abs(Y - 13.5) < 0.6) & (arm_l.g == PAL.index["h"]), "z")
arm_l.picture(["yky"], 6, 15)

# ---------------------------------------------------------------- skirt
skirt = Clay("skirt", (0, 14, 0), "body")
wide = curve(Y, (5, 9.0), (7, 8.4), (10, 6.6), (12, 5.0), (15, 3.8))
pleat = np.sin(np.radians(TURN) * 8)
r = np.hypot(X, Z / 0.95)
skirt.add((r < wide * (1 + 0.03 * pleat)) & (Y > 6) & (Y < 14), pick(pleat, "n", 0.72, "m"))
skirt.paint((Y < 8) & (Y > 7), "z")
turn = abs(TURN)
open_front = turn < curve(Y, (6, 48), (9, 34), (14, 14))
open_back = turn > curve(Y, (6, 146), (10, 158), (14, 170))
hem = curve(turn, (34, 8.6), (60, 7.2), (100, 6.4), (150, 5.4)) + 0.5 * np.sin(np.radians(TURN) * 8)
over = (r < (wide + 1.3) * (1 + 0.04 * pleat)) & (Y > hem) & (Y < 14) & ~open_front & ~open_back
skirt.add(over, pick(pleat, "v", -0.55, "w"))
skirt.paint(over & (Y < hem + 1.3), "G")
sprig = (abs((TURN + 360) % 45 - 22.5) < curve(Y - hem, (1, 11), (2.4, 5), (4.5, 2)))
skirt.paint(over & sprig & (Y < hem + 4.2), "G")
layer = (r < (wide + 0.7)) & (turn > 128) & (turn < 164) & (Y > 7) & (Y < 13)
skirt.add(layer, pick((Y + X * 0) % 5, "r", 2.6, "b"))
for x, y in ((-3, 9), (-1, 9), (1, 8), (3, 8)):
    skirt.picture(["y"], x, y)
# wine bow with a green stone; gold sun with a tassel on the other side
skirt.picture(["rr..rr", "rrhhrr", "rr..rr"], -7, 13, z=5)
skirt.picture([".r..r.", "..yy..", ".r..r."], -7, 13, z=6)
skirt.picture([".y.", "ycy", ".y.", ".G.", ".G."], 3, 13, z=6)


# ---------------------------------------------------------------- legs
def leg(name, sx):
    p = Clay(name, (sx * 2.6, 9, 0))
    x = X - sx * 3
    p.add((abs(x) < 1.5) & (abs(Z) < 1.6) & (Y > 4) & (Y < 10), "k")
    p.add((abs(x) < 2) & (Z > -3) & (Z < 2) & (Y > 0) & (Y < 6), "E")
    p.add((abs(x) < 2.5) & (abs(x) < curve(Z, (3, 2.6), (5, 1.6))) & (Z > -3) & (Z < curve(Y, (0, 5), (2, 5), (3, 4))) & (Y > 0) & (Y < 3), "E")
    p.paint(Y < 1, "D")
    p.paint((Y > 5) & (Y < 6), "F")
    p.paint((abs(x) < 0.6) & (Z > 0) & (Y > 2) & (Y < 5), "G")
    return p


note = """Tide, the round and fluffy one: orange curls over the right eye, a flower, ivory over night blue.
Rows are seen from above: left to right is x (her right hand comes first), top to bottom is z (her back comes first)."""
glad = lids("glad", ["ssss", "ssss", "skss", "ksks", "ssss"], (2,))
dizzy = lids("dizzy", ["ssss", "ksks", "skss", "ksks", "ssss"], (2,))
model = build("tide", [body, bow_, head, glad, dizzy, hair, lock, arm_l, arm_r, skirt, leg("leg_l", 1), leg("leg_r", -1)], note)
if __name__ == "__main__":
    write(model)
