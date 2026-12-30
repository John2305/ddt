"""Two-ended court cards. Native facing +Z, baseline at the middle of the foot.

The card pivot sits on its true centre. In the inverted state override
only card.rot with (0, 0, 180) after sampling any clip except court_flip.
"""
import math

import numpy as np

from forms import BASE, COORD, save
from forest import bend, pose, rise, size
from timepieces import Rig

# Ink, velvet, silk, light, enamel. Saturated alarm red is not used.
SUITS = {
    "spade":   ("j", "e", "J", "%", "K"),
    "heart":   ("M", "r", "M", "t", "0"),
    "diamond": ("b", "a", "c", "L", "X"),
    "club":    ("o", "g", "u", "~", "Q"),
}
# Half-width, half-height, presentation scale.
RANKS = {"jack": (18, 32, 1), "queen": (19, 34, 1.06), "king": (20, 31, 1.29)}
SINGLE = {("jack", "spade"), ("jack", "heart"), ("king", "diamond")}
HALVES = ("top", "base")


def emblem(f, suit, x, y, z, radius, ink):
    """Give both dark suits a stalk, separating the club leaves from the pointed spade."""
    r = radius
    extent = np.array((r*1.12, r*1.12, 2.13))
    origin = np.array((x, y, z))
    box, coords = f.region(origin-extent, origin+extent)
    u, v, d = [(c-p)/r for c,p in zip(coords, origin)]
    tail = (v > -.97) & (v < .12) & (abs(u) < .21+.41*np.maximum(0, -.35-v))
    if suit == "diamond":
        shape = abs(u)*1.12+abs(v) <= 1.1
    elif suit == "club":
        shape = ((abs(u)-.595)**2+(v+.152)**2 < .423**2)
        shape |= (u*u+(v-.568)**2 < .438**2)
        shape |= (u*u+v*v < .253**2) | tail
    else:
        k = v if suit == "heart" else -1.21*(v-.24)
        lobes = (abs(u)-.46)**2 + (k-.32)**2 <= .51**2
        shape = lobes | ((k > -.96) & (k <= .27) & (abs(u) < .81*(.96+k)))
        if suit == "heart":
            shape &= (v < .19+1.32*abs(u))
        if suit == "spade":
            shape &= (v < 1.08)
            shape |= tail
    f.mark(ink, shape & (abs(d*r) < (1.72 if r > 5 else 1.35)), box)


def index_mark(f, rank, suit, ink, w, h):
    """Two raised corner indices are fixed to the paper, not the portraits."""
    i, j = -w+5.35, h-7.07
    if rank == "jack":
        f.path(ink, [(i+2, j+3.75, 2.6), (i+2, j-2.13, 2.6), (i+.66, j-3.53, 2.6),
                     (i-1.35, j-3.53, 2.6), (i-2.58, j-1.8, 2.6)], 1.37)
        f.line(ink, (i-1, j+3.75, 2.6), (i+2.75, j+3.75, 2.6), 1.21)
    elif rank == "queen":
        f.ring(ink, (i, j+.44, 2.51), 3.23, 1.28)
        f.line(ink, (i+.38, j-.45, 2.77), (i+3.29, j-4.29, 2.8), 1.18)
    else:
        f.line(ink, (i-2.7, j+3.75, 2.6), (i-2.7, j-3.75, 2.6), 1.33)
        f.path(ink, [(i+2.55, j+3.74, 2.6), (i-1.62, j+.1, 2.6),
                     (i+2.55, j-3.76, 2.6)], 1.32)
    emblem(f, suit, i, j-10, 2.53, 4.09, ink)


def mount(a, rank, suit, w, h):
    ink, velvet, silk, light, enamel = SUITS[suit]
    p = a.form("card", 0, 0, 0)
    x, y, z = COORD

    def rectangle(inset):
        corner = 4.65
        dx = np.maximum(abs(x)-w+corner, 0)
        dy = np.maximum(abs(y)-h+corner, 0)
        return ((dx*dx + dy*dy <= (corner-inset)**2) &
                (abs(x) < w-inset) & (abs(y) < h-inset))

    p.mark("G", rectangle(0) & (abs(z) < 2))
    p.mark("w", (z > 0) & rectangle(.5), paint=True)
    p.mark(velvet, (z < 0) & rectangle(1.5), paint=True)
    p.mark(silk, (z < 0) & rectangle(3) & ((abs(x)+abs(y))%10 < 2), paint=True)
    p.mark("y", (z > 0) & (abs(y) < 9), paint=True)
    p.mark(velvet, (z > 0) & (abs(y) < 7), paint=True)
    for s in (-1, 1):
        p.line("L", (s*(w-3), 9, 2), (s*(w-3), -9, 2), 1.35)
    p.ring("y", (0, 0, -2), 9.8, 1.55)
    emblem(p, suit, 0, 0, -2.36, 7.4, light)

    # Distinct central regalia give each rank a recognisable profile.
    badge = a.form("badge", 0, 0, 13.5, "card")
    if rank == "jack":
        outline = [(0, 11), (-11, 8), (-10, -3), (-7, -8), (0, -13),
                   (7, -8), (10, -3), (11, 8), (0, 11)]
        for k in range(1, 11):
            badge.path("y" if k >= 9 else "w", [(u*k*.1, v*k*.1, 13.6) for u,v in outline], 1.63)
        badge.orb("w", (0, 0, 14.68), (8.64, 8.36, 1.51))
    elif rank == "queen":
        for t in (-.56, 0, .56):
            badge.line(velvet, (0, -8.4, 12), (16*math.sin(t), 8.65*math.cos(t), 11.2), 2.85, 3.68)
            badge.orb("y", (16*math.sin(t), 8.65*math.cos(t), 12.73), 2.03)
        badge.orb("y", (0, 0, 13), (10.38, 10, 2.1), 3)
        badge.orb("w", (0, 0, 14.53), (8.78, 8.42, 1.71), 3)
    else:
        badge.orb("y", (0, 0, 12.6), (11.15, 10.72, 2.72))
        badge.orb("w", (0, 0, 14.55), (9.25, 8.99, 1.57))
    emblem(badge, suit, 0, .28, 16.56, 7.13, ink)


def portrait(a, rank, suit, tag, w, h):
    ink, velvet, silk, light, enamel = SUITS[suit]
    single = (rank, suit) in SINGLE
    lower = tag == "base"
    # The two halves speak with different expressions. A profile's eye and
    # nose change sides after the half turn. The index stays on the left.
    gaze = -1 if lower else 1
    cx = 1.24
    cy = h-15.34
    cloak = a.form("coat_"+tag, 0, 3, 5, "card")
    index_mark(cloak, rank, suit, ink, w, h)
    cloak.orb(velvet, (1, 5.42, 4.5), (13.48, 7.17, 4.3), 2.6)
    cloak.orb(silk, (1, 5.2, 6.37), (10.58, 7.29, 3.27))
    for s in (-1, 1):
        cloak.line("y", (s*7, 10.5, 8), (s*11.74, 6.3, 8.6), 1.71, 2.48)
        cloak.orb(light, (s*11.2, 4, 7.5), (4.87, 4.55, 3.46))
    head = a.form("head_"+tag, cx, cy, 5, "card")
    hair = {"jack": "E", "queen": "r", "king": "F"}[rank]
    if lower:
        hair = {"jack": "n", "queen": "m", "king": "i"}[rank]
    head.orb(hair, (cx, cy+.73, 4.71), (9.55, 8.81, 4.41), 2.42)
    face_x = cx + (1.66*gaze if single else 0)
    head.orb("s", (face_x, cy, 6.99), (7.7, 6.67, 4.86), 2.47)
    if single:
        head.orb("s", (face_x+gaze*6.83, cy-.16, 9.65), (3.33, 1.96, 2.7))
        head.orb(hair, (face_x-gaze*7, cy+1.3, 8.08), (3.58, 6.33, 3.39))
        head.orb("y", (face_x-gaze*5.92, cy-.7, 10.9), 1.83)
    for s in (-1, 1):
        if rank == "queen":
            for k in (0, 1, 2):
                head.orb(hair, (cx+s*(8.18-.43*k), cy+1-3.85*k, 7.36), (2.52, 3.26, 2.63))
            head.orb("0", (cx+s*7.63, cy-5.56, 9.77), 1.56)
        elif rank == "jack" and not single:
            head.orb(hair, (cx+s*7.67, cy+2.39, 7.35), (1.99, 4.46, 2.53))
    eyes = a.form("eyes_"+tag, face_x, cy+.6, 11.5, "head_"+tag)
    brows = a.form("brows_"+tag, face_x, cy+3.2, 12, "head_"+tag, True)
    for s in ([gaze] if single else [-1, 1]):
        u = face_x + s*(3.92 if single else 3.56)
        eyes.orb("j", (u, cy+.58, 11.48), (1.94, 2.54, 1.65))
        eyes.orb("w", (u-.85, cy+1.65, 12.78), .77)
        brows.line("E", (u-1.87*s, cy+2.36, 12.21), (u+1.87*s, cy+4.13, 11.89), 1.25, 1.07)
        if rank != "king":
            head.orb("t", (u+s*1.21, cy-1.74, 10.51), (1.47, 1.13, 1.16))
    if rank == "king":
        # Split beard and two curled moustache tips below the eye line.
        head.orb(hair, (face_x, cy-4.85, 8.35), (7.82, 3.74, 4.29), 2.57)
        for s in (-1, 1):
            head.path("v" if not lower else "S",
                      [(face_x, cy-2.14, 12.08), (face_x+s*3, cy-3.53, 13.04),
                       (face_x+s*6.88, cy-2.19, 11.69)], [1.6, 1.94, 1.03])
    else:
        u = face_x + (3.16*gaze if single else 0)
        head.path("r", [(u-1.44, cy-2.69, 11.71), (u, cy-3.28, 11.8),
                        (u+1.47, cy-2.61, 11.56)], .99)
    crown = a.form("crown_"+tag, cx, cy+5.4, 5, "head_"+tag)
    if rank == "jack":
        crown.orb(velvet, (cx, cy+8, 5.5), (9.68, 4.68, 5.16), 2.47)
        crown.orb(silk, (cx+3.36, cy+8.56, 6.38), (8.22, 4.08, 4))
        crown.line("L", (cx-7.47, cy+5.13, 9.35), (cx+8.26, cy+5.13, 9.35), 1.66)
        # A swept plume, distinct from the peaks of both crowns.
        crown.path(light, [(cx+6.1, cy+6.82, 7), (cx+10.73, cy+11.9, 5.69),
                           (cx+15.04, cy+11.43, 5.62)], [1.7, 2.56, 1.32])
        crown.orb("y", (cx+5.96, cy+6.3, 10), 2.23)
    else:
        span = 7.25 if rank == "queen" else 8
        crown.line("H", (cx-span, cy+6, 7), (cx+span, cy+6, 7), 2.54)
        crown.line("y", (cx-span, cy+5.3, 9.71), (cx+span, cy+5.3, 9.71), 1.64)
        for index, k in enumerate((-1, 0, 1)):
            u = cx+span*k
            top = cy+12.28-abs(k)*(2.54 if rank=="queen" else .96)
            crown.line("y", (cx+span*k*.69, cy+6.4, 7), (u, top, 6.32),
                       2.54 if rank=="queen" else 3.52, 1.44)
            if rank == "queen":
                crown.orb("w" if k else enamel, (u, top, 6.77), 2.1)
            else:
                crown.orb("0", (u, top, 6.48), (2.12, 1.79, 2.51), 4)
        crown.orb(ink, (cx, cy+6.75, 10.82), (2.02, 2.14, 1.27))
    if (rank, suit) == ("king", "heart"):
        sword = a.form("sword_"+tag, 12.2, cy+9.45, 11.5, "head_"+tag)
        sword.line("J", (11.61, cy+9.6, 11.15), (-4.63, cy+5.71, 7.96), 2.16, .98)
        sword.line("S", (11.4, cy+9.96, 12.47), (2.83, cy+8.06, 10.14), 1.36)
        sword.line("E", (11, cy+9.25, 11.5), (17, cy+11.2, 11.5), 1.47)
        sword.line("L", (10.59, cy+13.29, 12), (12.56, cy+5.41, 12), 1.61)
        sword.orb("y", (17.2, cy+11.24, 11.77), 2.08)


def perform(a, rank, suit, w, h):
    ink, velvet, silk, light, enamel = SUITS[suit]
    for s, tag in ((1, "right"), (-1, "left")):
        hand = a.form("hand_"+tag, 12*s, 0, 9, "card")
        hand.orb("v", (12.6*s, 0, 9.66), (3.98, 4.87, 3.79), 2.74)
        hand.orb("w", (12.1*s, .31, 13.5), (3.18, 3.76, 2.36))
        hand.orb("s", (11.69*s, 2.72, 14.72), (2.31, 2.16, 1.81))
    flick = a.form("flash", 0, 0, 8, "card", True)
    for s in (-1, 1):
        flick.path(enamel, [(s*10, 9.23, 8), (s*15, 11, 8), (s*17, 14, 8)],
                   [1.24, 1.89, .94])
        flick.path(enamel, [(s*10, -9.23, 8), (s*15, -11, 8), (s*17, -14, 8)],
                   [1.24, 1.89, .94])
    idle, pace, stride = {"jack": (87, 30, 27), "queen": (112, 42, 32), "king": (99, 36, 28)}[rank]
    accent = {"jack": 1, "queen": -1, "king": .72}[rank]
    for action, period, force in (("idle", idle, 1), ("walk", pace, 2), ("rage", 64, 1.55)):
        c = a.clip(action, period, True)
        if action == "walk":
            c.stride = stride
        for i, sway in ((1, 1.), (2, 0.), (3, -1.)):
            t = round(period*i/4)
            k = accent*sway*force
            lift = abs(sway)*(2.85 if action == "walk" else .87)
            c.key(t, root=pose((0, 3*k, 0), (0, lift, 0)),
                  head_top=bend(k, 2*k, 2.6*k), head_base=bend(0, -k, -1.8*k),
                  crown_top=bend(0, 0, -k*2.45), crown_base=bend(0, 0, k*1.85),
                  hand_left=rise(k*.8), hand_right=rise(-k*.8))
            if rank == "jack":
                c.key(t, badge=pose((0, 3.8*k, 0), (0, k*.81, 0)))
            elif rank == "queen":
                c.key(t, badge=bend(0, 0, 6.84*k))
            else:
                c.key(t, badge=size(1+.039*abs(k)))
        if action != "walk":
            for tag, t in (("top", round(.39*period)), ("base", round(.67*period))):
                for tick, height in ((t-3, 1), (t, .13), (t+4, 1)):
                    c.key(tick, **{"eyes_"+tag: size((1, height, 1))})
        if action == "rage":
            c.key(0, brows_top=size(1), brows_base=size(1))
            for t, k in ((0, 1.04), (16, 1.25), (25, .74), (31, 1.27), (44, .87)):
                c.key(t, flash=size(k))

    c = a.clip("hurt", 24)
    c.key(4, "out", root=pose((-2, -23, 0), (0, 1, 0), (.92, 1.06, 1)),
          badge=size(.77), head_top=bend(-9, -11, 5), head_base=bend(-9, 11, 5),
          eyes_top=size((1, .13, 1)), eyes_base=size((1, .13, 1)))
    c.key(13, root=bend(0, 8), badge=size(1.06), eyes_top=size(1), eyes_base=size(1))
    c = a.clip("down", 48)
    c.key(10, root=pose((0, -23, 0), (0, 2.6, 0)), badge=size(.82))
    c.key(23, "in", root=pose((-64, 0, 0), (0, .6, 0)), eyes_top=size((1, .14, 1)),
          eyes_base=size((1, .14, 1)), head_top=bend(-10, 0, 8), head_base=bend(11, 0, -8))
    c.key(30, "out", root=pose((-52, 0, 0), (0, 1.7, 0)))
    c.key(39, root=pose((-76, 0, 0), (0, .6, 0), .78))
    c.key(48, root=pose((-85, 0, 0), (0, 0, 0), .04))
    c = a.clip("spawn", 45)
    c.key(0, root=pose((0, -143, 0), (0, 5*abs(accent), 0), .08))
    c.key(15, root=pose((0, -77, 0), (0, 4.67, 0), .78))
    c.key(27, "out", root=pose((0, 9, 0), (0, .12, 0), 1.033), badge=size(1.11))
    c.key(35, root=bend(0, -5))
    # All other tracks leave this pivot untouched. A complete half turn
    # is therefore transferable to any active clip without moving its foot.
    c = a.clip("court_flip", 46, release=23)
    for t, spin, k in ((0, 0, 1), (6, -4, .96), (14, 30, .85), (23, 90, .94),
                       (32, 150, .85), (40, 184, .96), (46, 180, 1)):
        c.key(t, "linear" if t in (23, 32) else "smooth",
              card=pose((0, 0, spin), s=k))
    c.key(12, badge=size(1.11))
    c.key(23, badge=size(.94), flash=size(1.14))
    c.key(36, flash=size(0))
    if rank == "jack":
        jack(a, suit)
    elif rank == "queen":
        queen(a, suit)
    else:
        king(a, suit)


def jack(a, suit):
    ink, velvet, silk, light, enamel = SUITS[suit]
    rim = a.form("wall", 0, 0, 13, "badge", True)
    for s in (-1, 1):
        rim.path(enamel, [(0, 15, 13), (s*14, 11, 13), (s*14, -4, 13),
                          (s*9, -12, 13), (0, -17, 13)], 1.64)
    p = a.form("lance", 13, 0, 13, "card", True)
    p.line("H", (9, 0, 13), (33, 0, 13), 1.83)
    p.line("S", (32, 0, 13), (43, 0, 13), 4.66, .95)
    p.line("J", (33, 0, 16), (40, 0, 14), 1.49, 1.15)
    p.orb("y", (29, 0, 13), (2.34, 6.62, 2.72))
    p.orb(enamel, (29, 0, 15), 2.11)
    c = a.clip("jack_guard", 61, release=23)
    c.key(14, badge=pose((0, -19, -11), s=.82), head_top=bend(7), head_base=bend(-7))
    c.key(17, wall=size(.5))
    c.key(23, "out", badge=pose(p=(0, 0, 6), s=1.38),
          hand_left=rise(0, 6, -2), hand_right=rise(0, 6, 2), wall=size(1.02))
    c.key(31, badge=pose(p=(0, 0, 4), s=1.21), wall=size(.94))
    c.key(45, badge=pose(p=(0, 0, 3), s=1.19), wall=size(1))
    c.key(54, wall=size(0))
    c = a.clip("jack_lunge", 47, release=22)
    c.key(6, lance=pose((0, 0, 56), s=0))
    c.key(15, root=pose((0, -12, 0), (-3, .6, 0)), head_top=bend(-7, -8),
          badge=rise(0, 0, -4), lance=pose((0, 0, 39), (-6, 0, 0), .67))
    c.key(22, "in", root=pose((0, 8, 0), (6, 1.3, 0)), head_top=bend(5, 4),
          hand_right=rise(0, 2, 4.56), badge=rise(0, 0, -1), lance=pose((0, 0, 0), (0, 0, 1), 1.03))
    c.key(26, "out", root=pose((0, 5, 0), (5, 1, 0)), lance=size(.97))
    c.key(36, root=rise(.25, 0, -1), lance=pose((0, 0, 18), s=.52))
    c.key(42, lance=size(0))


def queen(a, suit):
    ink, velvet, silk, light, enamel = SUITS[suit]
    for j in range(3):
        p = a.form("deal_"+str(j), 0, 0, 19, "card", True)
        p.orb("G", (0, 0, 19), (5.75, 8.43, 1.49), 6)
        p.orb("w", (0, 0, 20), (5.31, 7.94, 1.41), 6)
        emblem(p, suit, 0, 0, 21.56, 4.09, ink)
    c = a.clip("queen_deal", 62, release=32)
    c.key(11, badge=pose((0, 0, -13), s=.87), hand_right=rise(-2), head_top=bend(4, -8))
    c.key(22, hand_right=rise(5, 5, 4), badge=bend(3, 0, 7))
    c.key(32, hand_right=rise(8, 2, 5), head_top=bend(-7, 9), crown_top=bend(0, 0, -9))
    c.key(46, hand_right=rise(4, 1, 2), head_top=bend(0, 2))
    for t, u, v, k, turn in ((11, 6, 1, 0, -28), (23, 13, 5, .92, -17),
                             (32, 19, 12, 1.38, 5), (43, 24, 17, 1.29, 4),
                             (55, 23, 23, 0, -12)):
        c.key(t, deal_1=pose((0, 0, turn), (u, v, 2), k))
    c = a.clip("queen_fan", 64, release=26)
    c.key(13, hand_left=rise(-1.5, 3, 4), hand_right=rise(2.4, 2, -3.5), badge=size(.8))
    c.key(21, head_top=bend(-5, -11, -3), badge=bend(0, -21, 11))
    c.key(27, "out", hand_left=rise(3, 4, 8), hand_right=rise(-4, 4, 4),
          badge=bend(0, 14, -9), head_top=bend(2, 13, 6))
    c.key(44, badge=size(1.09))
    # The release event marks the first throw. The other two follow after
    # three and six ticks. Each flying card can be hidden independently.
    for j in range(3):
        d = j-1
        for tick, u, v, k, tilt in ((5, 2, 0, 0, 0), (16, 18, 14*d, .92, -41*d),
                                    (23, 23-4*abs(d), 18*d, 1.14, -35*d),
                                    (26+3*j, 27, 19*d, 1.12, -22*d),
                                    (33+3*j, 34, 22*d, .96, -20*d-25),
                                    (39+3*j, 40, 25*d, .73, -25*d-54),
                                    (44+3*j, 45, 27*d, 0, -36*d-74)):
            c.key(tick, "linear", **{"deal_"+str(j): pose((0, 0, tilt), (u, v, 2*j), k)})


def king(a, suit):
    ink, velvet, silk, light, enamel = SUITS[suit]
    sceptre = a.form("sceptre", 15, 0, 15, "card")
    sceptre.line("z", (16.31, -6, 14), (16.31, 13, 14), 1.56)
    sceptre.orb("y", (16.31, -6, 14), 2.12)
    sceptre.orb("y", (16.31, 13, 14), (4, 4.53, 3.46))
    sceptre.orb(silk, (16.31, 13, 16.13), 2.62)
    sceptre.orb(enamel, (15.78, 14, 17.81), 1.41)
    sceptre.line("0", (12.5, 9, 14), (20, 9, 14), 1.56)
    call = a.form("command", 16, 13, 16, "sceptre", True)
    for s in (-1, 1):
        call.path("X", [(16+s*5, 23, 16), (16+s*10, 18, 16),
                       (16+s*10, 8, 16), (16+s*5, 3, 16)], 1.54)
    call.line("0", (16, 22, 16), (16, 28, 16), 1.62)
    c = a.clip("king_order", 68, release=33)
    c.key(12, sceptre=bend(-4, 0, -19), head_top=bend(-7), head_base=bend(7))
    c.key(22, command=size(.36), sceptre=pose((0, 0, 5), (0, 5, 0)))
    c.key(33, "out", hand_right=rise(4, 2, 2), sceptre=pose((0, 0, 7), (1, 7, 0)),
          command=size(1), badge=size(1.07), flash=size(1))
    c.key(40, command=size(.71), flash=size(0))
    c.key(47, command=size(1.12), sceptre=pose((0, 0, 2), (0, 4, 0)))
    c.key(56, command=size(0))
    if suit == "heart":
        for t, x, y, roll in ((11, 1, 1, -4), (22, 4.62, 2.48, -14),
                              (33, -5.56, -2.1, 20), (38, -3, -1, 12), (50, .85, 0, -5)):
            c.key(t, sword_top=pose((0, 0, roll), (x, y, 0)),
                  sword_base=pose((0, 0, roll), (-x, -y, 0)))
        c.key(33, eyes_top=size((1, .12, 1)), eyes_base=size((1, .12, 1)))
        for t in (27, 43):
            c.key(t, eyes_top=size(1), eyes_base=size(1))
    c = a.clip("king_strike", 57, release=29)
    c.key(14, sceptre=pose((0, 0, 17), (-1, 3, 3)), hand_right=rise(3, 0, -1),
          head_top=bend(-8, -5))
    c.key(22, sceptre=pose((0, 0, 35), (-1, 5, 4), 1.29),
          hand_right=rise(6, 3, -1), head_top=bend(-11, 2), badge=bend(0, -9, 5))
    c.key(29, "in", sceptre=pose((0, 0, -108), (7, -3, 4), 1.46),
          hand_right=rise(-3, 3, 5.5), head_top=bend(7, 4), badge=bend(0, 9, -8))
    c.key(34, "out", sceptre=pose((0, 0, -89), (6, -2, 4), 1.33))
    c.key(44, sceptre=pose((0, 0, -35), (2, .5, 2), 1.11), hand_right=rise(1, 0, 1))


def build(rank, suit):
    w, h, scale = RANKS[rank]
    a = Rig(rank+"_"+suit, scale)
    mount(a, rank, suit, w, h)
    for tag in HALVES:
        portrait(a, rank, suit, tag, w, h)
    perform(a, rank, suit, w, h)
    # Work about the centre while sculpting. Copy neither the face nor the
    # rig for the second end: its hair, gaze and gestures are its own.
    for key, part in a.parts.items():
        if key.endswith("_base"):
            part.grid = np.flip(part.grid, (0, 1))
            part.pivot[:2] *= -1
            offset = h-2*BASE[1]-part.grid.shape[1]
        else:
            offset = h
        part.grid = np.roll(part.grid, offset, axis=1)
        part.pivot[1] += h
    for c in a.actions:
        if ("root", "scale") not in c.keys:
            c.key(0, root=size(1))
    save(a.name, list(a.parts.values()), "Foot at origin. Turn card 180 degrees about Z after court_flip.",
         ["\n".join(c.encode(a)) for c in a.actions])


if __name__ == "__main__":
    for rank in RANKS:
        for suit in SUITS:
            build(rank, suit)
