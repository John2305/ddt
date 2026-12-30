"""Two trench specialists, their temporary crossing and a moving earthwork.

All four face +Z. The worker and the burrower advance towards +X.
"""

import math

import numpy as np

from forms import COORD, Form, save
from forest import bend, pose, rise, size
from timepieces import Rig


def finish(a, note):
    for c in a.actions:
        if ("root", "scale") not in c.keys:
            c.key(0, root=size(1))
    save(a.name, list(a.parts.values()), note,
         ["\n".join(c.encode(a)) for c in a.actions])


def rock(a):
    p = a.form("stone", 0, 0, 0, hide=True)
    p.orb("8", (0, 0, 0), (3.15, 2.83, 2.82), 2.73)
    x, y, z = COORD
    p.mark("7", y < .45*x-.7, paint=True)
    p.mark("T", y > .7-.31*x+.22*z, paint=True)
    p.mark("S", (x < -.7) & (z > .3) & (y > .7), paint=True)


def toss(c, keys):
    # The projectile belongs to the simulation from the release tick on.
    for t, u, v, z, angle, scale in keys:
        c.key(t, "linear", stone=pose((0, 0, angle), (u, v, z), scale))
    c.key(c.release, "step", stone=size(0))


def pebble():
    p = Form()
    x,y,z=COORD
    p.orb("T",(0,0,0),(4.84,4.12,4.02),2.7)
    p.mark("8",y<.45*x-1,paint=True)
    p.mark("9",(x>2)&(y<0),paint=True)
    p.mark("S",(z>2.5)&(y>-.44*x+.6),paint=True)
    p.mark("W",(x<-1.2)&(y>1)&(z>1.7),paint=True)
    save("trench_pebble",[p],"Hand-off projectile. Rotate about its centre.")


def lumber(p, length=40, depth=10, thick=6):
    """A single slab with two riveted hoops. The origin is on its top."""
    x, y, z = COORD
    u, v, w = x*40/length, y*6/thick, z*10/depth
    p.mark("H", (abs(u) < 20.02) & (v < 0) & (v >= -6) & (abs(w) < 5))
    p.mark("G", (v >= -1.4) | (abs(u) > 18.5), paint=True)
    p.mark("x", (v < -4.5) | ((u > 1) & (u < 8) & (v < -3.2) & (v > -4.5)), paint=True)
    p.mark("F", ((abs(u+7.5) < 4.8) & (v < -2) & (v > -3.1)) |
           ((abs(u-3) < 6) & (abs(w-1) < .9) & (v > -1)), paint=True)
    p.mark("e", (abs(u) > 13.2) & (abs(u) < 17.2), paint=True)
    p.mark("i", (abs(u) > 13.2) & (abs(u) < 17.2) & (v > -1.5), paint=True)
    p.mark("0", (abs(abs(u)-15.25) < 1.1) &
           (((abs(w) > 3.5) & (abs(v+3) <= 1.1)) | ((v > -1.5) & (abs(w) <= 1.2))), paint=True)


def worker():
    a = Rig("trench_builder", 1.38)
    x, y, z = COORD
    body = a.form("coat", 2, 9, 0)
    body.orb("q", (2.6, 11.3, 0), (7.44, 7.41, 5.83), 2.56)
    body.mark("o", (y < 7.35) | (z < -1), paint=True)
    body.orb("u", (3, 13.7, 2), (5.74, 4.43, 4.32))
    body.line("E", (-1, 17, 4.7), (6.85, 8.2, 5.1), 1.63)
    body.orb("L", (3.5, 12, 6.3), (2.3, 2.22, 1.21), 5)
    body.orb("z", (3.5, 12, 7.4), (1.12, 1.02, .8), 5)
    # A low sling stays in place even after the last plank is used.
    body.orb("D", (-6.5, 10, -3.4), (6.88, 3.91, 3.74), 3.45)
    body.orb("F", (-7.8, 11, .5), (5.82, 1.82, 1.61), 5)
    body.orb("y", (-11, 11.5, 1.7), (1.27, 1.41, 1.14))
    for j, (x0, top) in enumerate(((-12.5, 32), (-9, 30), (-5.5, 28)), 1):
        plank = a.form("board_"+str(j), x0, 11, -3.7, "coat")
        width = 1.22 if j == 2 else 1.57
        plank.mark("H", (abs(x-x0) < width) & (y > 8) & (y < top) & (abs(z+4) < 3))
        plank.mark("F", (x < x0-.49) | (z < -5), paint=True)
        plank.mark("G", y >= top-2, paint=True)
        plank.mark("e", (y > top-6) & (y <= top-3), paint=True)
        plank.orb("0", (x0, top-4.37, -1.04), 1.14)
    for side, u in zip(("near", "far"), (-1, 7)):
        foot = a.form("boot_"+side, u, 4.6, 0)
        foot.orb("e", (u, 5.1, 0), (3, 2.55, 3.07))
        foot.orb("E", (u+.26, 2.7, .88), (3.93, 2.67, 3.73), 2.76)
        foot.mark("D", y < 1, paint=True)
        foot.mark("H", (y > 2) & (y <= 3) & (z > .3) & (x < u+1), paint=True)
    for sign, name in ((-1, "near"), (1, "far")):
        u, w = 2.8+sign*6.23, 2-sign*1.58
        hand = a.form("arm_"+name, u, 14, w, "coat")
        hand.line("P", (u, 14, w), (u+sign*1.21, 11, w+.76), 2.9, 2.62)
        hand.orb("0", (u+sign, 10.55, w+.75), (2.79, 1.43, 2.7))
        hand.orb("v", (u+sign*.64, 8.6, w+1.44), (2.76, 2.69, 2.69), 2.23)
        hand.orb("w", (u-sign*1.47, 9, w+3), 1.31)
    head = a.form("head", 3, 17.4, 1, "coat")
    head.orb("x", (3.1, 21.4, 1), (8.3, 6.17, 6.6), 2.36)
    head.mark("H", (y > 16) & (z > 3.4), paint=True)
    head.orb("E", (-3.7, 22.64, 2.58), (2.56, 3.56, 2.55))
    head.orb("G", (-4, 22.64, 4.12), (1.76, 2.32, 1.47))
    head.orb("s", (4.26, 18.66, 6.88), (5.72, 2.95, 2.86))
    head.orb("D", (4.85, 18, 9.27), (2.98, 1.15, 1.13))
    for i in (3.66, 6.43):
        head.orb("w", (i, 16.94, 9.84), (.98, 1.68, 1.13), 5)
    head.orb("l", (5, 20, 9), (2.1, 1.41, 1.51))
    eyes = a.form("eyes", 4, 22, 7.31, "head")
    for u in (.5, 8.36):
        eyes.orb("j", (u, 21.42, 7.23 if u < 2 else 6.42), (1.73, 2.04, 1.51))
        eyes.orb("w", (.5 if u < 2 else 8.5, 22.5, 8.5 if u < 2 else 7.5), .67)
    cap = a.form("helmet", 3, 24.72, 1, "head")
    cap.orb("y", (3.1, 25.26, 1), (8.44, 5.69, 7.71), 2.27)
    cap.mark("H", y < 25.1, paint=True)
    cap.mark("0", (abs(x-3.3) < 1.65) & (y > 26), paint=True)
    cap.orb("L", (4.07, 24.65, 1.66), (10.8, 1.08, 7.91), 3.05)
    cap.orb("y", (4.07, 25.26, 1.66), (10.56, 1.24, 8.04), 3.1)
    cap.orb("e", (4.3, 26.58, 8.19), (3.51, 3.46, 1.93))
    cap.orb("h", (4.3, 26.58, 9.73), (2.55, 2.51, 1.26))
    cap.orb("@", (4.3, 26.58, 10.29), (1.79, 1.72, 1.22))
    cap.orb("W", (3.68, 26.98, 11.01), 1.23)
    rock(a)
    lumber(a.form("plank", 0, 0, 0, hide=True), 28, 8, 4)
    work(a)
    finish(a, "Foot centred. Mask board_1 through board_3 as consumed. On bridge_board, pass the next one to plank at 14. Place the crossing at release.")



def work(a):
    c = a.clip("idle", 104, True)
    for t, s in ((0, 0), (19, 1), (49, -.85), (74, .78), (90, -.56)):
        c.key(t, coat=pose((0, 2.7*s, -1.2*s), (0, .69*s, 0)),
              head=bend(-4*s, 3*s), arm_far=bend(8*s, 0, 6*s),
              arm_near=bend(-8*s, 0, -5*s), helmet=rise(max(0, s*.23)))
    for t, k in ((42, 1), (45, .12), (50, 1)):
        c.key(t, eyes=size((1, k, 1)))
    c = a.clip("walk", 32, True)
    c.stride = 16
    for d, limb in ((0, "boot_near"), (16, "boot_far")):
        # Half a stride in contact with the ground, then a high return arc.
        for t in range(0, 33, 2):
            phase = (t+d) % 32
            if phase <= 16:
                pos = pose((0, 0, 0), ((8-phase)*c.stride/32, 0, 0))
            else:
                angle = math.pi*(phase-16)/16
                pos = pose((0, 0, 14*math.sin(2*angle)),
                           (-4*math.cos(angle), 3*math.sin(angle), 0))
            c.key(t, "linear", **{limb: pos})
    for t in range(0, 32, 4):
        k = math.cos(t*math.pi/16)
        high = 1-k*k
        c.key(t, coat=pose((0, 6*k, -3.5), (0, 1.44*high, 0)),
              head=bend(5*high-1, -3*k, 3.5), arm_far=bend(6*k, 0, 32*k),
              arm_near=bend(-6*k, 0, -32*k), helmet=rise(.32*high))
    c = a.clip("hurt", 23)
    c.key(4, "out", coat=pose((0, -22, 16), (-2, 1.35, 0)),
          head=bend(-12, 0, 7), arm_near=bend(0, 0, -46), arm_far=bend(0, 0, 73),
          eyes=size((1, .12, 1)), helmet=rise(2.35))
    c.key(13, coat=bend(0, 9, -6), eyes=size((1, .72, 1)), helmet=bend(0, 0, -8))
    c = a.clip("down", 49)
    c.key(10, coat=pose((0, -13, 15), (0, 3, 0)), arm_near=bend(0, 0, 99),
          arm_far=bend(0, 0, 127), eyes=size((1, .11, 1)))
    c.key(16, helmet=pose((0, 0, 21), (1, 5, 0)))
    c.key(24, "in", root=pose((-49, 0, 27), (0, 1.6, 0), (.96, .73, 1.06)),
          coat=bend(0, 0, 4), helmet=pose((0, 0, 64), (-5, 7, 0)))
    c.key(33, "out", root=pose((-38, 0, 19), (0, 3.18, 0), (.92, .8, .92)))
    c.key(49, root=pose((-81, 0, 28), (0, 0, 0), .02))
    c = a.clip("bridge_board", 64, release=44)
    c.key(7, coat=bend(0, -8, 3), head=bend(4, -7), arm_near=bend(0, 0, -49))
    c.key(14, coat=pose((0, -16, 8), (0, -.74, 0)), head=bend(-6, -17, 10),
          arm_near=pose((0, 0, -117), (-.31, .57, 2.2)), arm_far=bend(0, 0, 34))
    c.key(19, arm_near=pose((0, 0, -149), (-1, 2.8, 3.1)))
    c.key(23, coat=rise(1.3), head=bend(-11, 3, -6),
          arm_near=pose((0, 0, -202), (2.3, 3.4, 6.3)),
          arm_far=pose((0, 0, 152), (1.4, 2.1, 3)))
    c.key(30, coat=bend(0, 14, -6), head=bend(-7, 9, -7),
          arm_near=pose((0, 0, -244), (3, 1.2, 6.4)),
          arm_far=pose((0, 0, 139), (2.4, 2.2, 5)))
    c.key(39, coat=bend(0, 16, -14), head=bend(12, 15, -9),
          arm_near=pose((0, 0, -312), (4, 0, 3)),
          arm_far=pose((0, 0, 76), (2, 0, 3)))
    c.key(44, "in", coat=pose((0, 2, -18), (2, -1.85, 0)), head=bend(15, 13),
          arm_near=bend(0, 0, -322), arm_far=bend(0, 0, 29), helmet=rise(1.13))
    c.key(52, coat=bend(0, 1, -6), head=bend(2, 10), arm_near=bend(0, 0, -367),
          arm_far=bend(0, 0, -12))
    c.key(64, arm_near=bend(0, 0, -360))
    # Keep the temporary plank separate so the same throw works with any load.
    for t, u, v, w, spin, k in ((10, -10, 19, -4, 90, 0), (14, -10, 20, -1, 89, .79),
                                (19, -7, 25, 6, 62, .83), (23, 2, 27, 12, 44, .85),
                                (30, 13, 24, 12, 23, .89), (36, 19, 18, 8, 12, .96),
                                (40, 23, 11, 3, 7, 1), (43, 26, 2, 0, 1, 1.03),
                                (44, 26, 0, 0, 0, None)):
        c.key(t, "linear", plank=pose((0, 0, spin), (u, v, w), k))
    c.key(44, "step", plank=size(0))
    c = a.clip("trench_stone", 55, release=33)
    c.key(8, coat=pose((0, 7, -23), (0, -3.9, 0)), head=bend(14),
          arm_near=bend(0, 0, 37), arm_far=bend(0, 0, 24))
    c.key(15, coat=bend(0, -10, 1), arm_far=pose((0, 0, 93), (1, 0, 2.2)))
    c.key(24, coat=pose((0, -11, 8), (0, .8, 0)), head=bend(-9, 11, 4),
          arm_far=pose((0, 0, 173), (2, 2.5, 6.5)), arm_near=bend(0, 0, 63))
    c.key(29, arm_far=pose((0, 0, 162), (2.7, 2.8, 6)))
    c.key(33, "in", coat=pose((0, 15, -13), (1.38, 1.27, 0)),
          head=bend(0, 11, -6), arm_far=pose((0, 0, 128), (2.8, 1.88, 3)),
          arm_near=bend(0, 0, -49))
    c.key(38, "out", coat=bend(1, 11, -19), arm_far=bend(0, 0, 62), helmet=rise(.96))
    c.key(44, arm_far=bend(0, 0, -21))
    toss(c, ((4, 10, 1, 4, 0, 0), (9, 12, 3, 4, -4, 1), (15, 15, 14, 5, 6, 1),
             (24, 9, 24, 9, 29, 1), (28, 11, 25, 10, 15, 1), (32, 20, 21, 9, -21, 1),
             (33, 22, 21, 8, -44, None)))



def feelers(a, parent, x, y, z, shift):
    for sign, side in ((-1, "l"), (1, "r")):
        u = x + 3.17*sign
        h = y + 4.71 - max(0, sign*.8)
        p = a.form("feeler_"+side, u, y, z, parent)
        p.path("m", [(u, y, z), (u+sign*.5, h-2.26, z+.1),
                     (u+sign*2.44+shift, h-.6, z+.77)], (1.21, 1.13, .88))
        p.orb("h", (u+sign*2.44+shift, h-.6, z+.77), 1.84)
        p.orb("~", (u+sign*2.44+shift, h+.04, z+1.23), 1.69)
        p.orb("Q", (u+sign*2.44+shift-.3, h+.52, z+2.14), 1.03)


def worm():
    a = Rig("trench_worm", 1.27)
    x, y, z = COORD
    for key, u, h, r, w in (("tail", -10, 4, 5.14, -.8),
                          ("ridge", -3.68, 6.55, 5.35, -.38),
                          ("fore", 4, 5.05, 6.11, .31)):
        p = a.form(key, u, h, w)
        p.orb("N", (u, h, w), (r, h, r-.11), 2.27)
        p.mark("^", (y > h-.94) & (z > -2), paint=True)
        p.mark("G", (y < 3.21) & (z > 0), paint=True)
        p.mark("m", (y < 1.11) | (x > u+.57*r), paint=True)
        p.orb("M", (u-1, h+.11, w+r-1), (1.93, 1.31, 1.42))
        p.orb("0", (u-1, h+.16, w+r-.15), 1.3)
    p = a.parts["tail"]
    p.line("m", (-13, 6, -1), (-13.78, 11.02, -1), 1.91, 1.21)
    p.line("^", (-13, 10, -1), (-10.53, 9, -.6), 1.43, 1.08)
    p.orb("~", (-13.44, 11.4, -1), (1.5, 1.79, 1.61))
    p = a.parts["ridge"]
    p.line("m", (-6.38, 10.6, -.85), (-2.26, 11.63, -.64), 2.6, 2.23)
    p.orb("%", (-4.56, 12.46, -.45), (2.52, 1.87, 2.21))
    head = a.form("head", 4, 8, .31, "fore")
    head.orb("m", (4.06, 11.16, 0), (7.82, 6.93, 7.16), 2.21)
    head.mark("N", (y > 11.9) & (z > -3), paint=True)
    head.orb("^", (4.4, 14.87, 1.97), (6.76, 3.45, 5.18))
    head.orb("v", (5.03, 10, 4.23), (6.79, 5.34, 3.77))
    head.orb("w", (5.32, 8.92, 4.47), (5.71, 4.14, 3.76))
    head.orb("t", (.59, 9.33, 7), (1.75, 1.35, 1.07))
    head.orb("r", (5, 8, 7.74), (1.87, 1.17, .89))
    eyes = a.form("eyes", 5, 12.34, 6, "head")
    for u in (2.11, 8.69):
        eyes.orb("j", (u, 12.35, 7.14), (1.84, 2.51, 1.71))
        eyes.orb("w", (2.5 if u < 3 else 8.5, 13.5, 8.5), .69)
    feelers(a, "head", 4, 15.65, 1, 1)
    # Helical flutes wind around an axle passing through the muzzle.
    auger = a.form("auger", 9.35, 9.36, 4.67, "head")
    auger.line("i", (8.58, 9.36, 4.67), (14.4, 9.36, 4.67), 3.78, .81)
    ph = 1.54*x+np.arctan2(z-4.67, y-9.36)
    auger.mark("S", np.cos(ph) > 0, paint=True)
    auger.mark("e", np.cos(ph) < -.72, paint=True)
    auger.ring("z", (9.52, 9.36, 4.67), 3.21, 1.03, axis=0)
    auger.ring("0", (9.84, 9.36, 4.67), 3.13, 1.09, axis=0)
    auger.orb("S", (14.21, 9.36, 4.67), 1.02)
    rock(a)
    clods(a)
    burrow(a)
    finish(a, "Advance +X. Swap to worm_mound while hidden. Swap back for worm_emerge or worm_break.")


def clods(a):
    for j, (u, z) in enumerate(((-11, 3), (-6, 7), (6, 8), (12, 3))):
        p = a.form("clod_"+str(j), u, 1, z, hide=True)
        p.orb("F", (u, 1, z), (2.26, 1.74, 1.69), 3.29)
        p.orb("G", (u+1, 1.93, z), 1.14)
        p.orb("E", (u+3, 3.1, z+.21), 1.06)


def scatter(c, start, power):
    for j in range(4):
        u = (-1 if j < 2 else 1)*(6+j % 2*2.15)
        delay = start+(j*5) % 4
        d = int(11*power)
        h = (9+(j*7) % 6)*power
        for i, k in enumerate((0, .86, 1, .82, .56, 0)):
            t = i/5
            p = pose((0, i*27, i*26), (u*power*t, 4*h*t*(1-t), 2*t), k)
            c.key(delay+round(d*t*2), "linear", **{"clod_"+str(j): p})



def burrow(a):
    c = a.clip("idle", 98, True)
    for t, s in ((0, 0), (25, 1), (47, -.74), (68, .57), (79, -.25)):
        c.key(t, head=pose((-5*s, 5*s, 4*s), (0, .64*s, 0)), ridge=rise(.46*s),
              feeler_l=bend(-3*s, 0, 16*s), feeler_r=bend(0, 0, -22*s),
              auger=bend(39*s), tail=bend(0, 0, -8*s))
    for t, k in ((26, 1), (30, .08), (35, 1), (38, .16), (42, 1)):
        c.key(t, eyes=size((1, k, 1)))
    c = a.clip("walk", 32, True)
    c.stride = 8
    # A rear push followed by a forward reach. Alternate the two anchors.
    for d, limb in ((0, "fore"), (16, "tail")):
        for t in range(0, 33, 2):
            phase = (t+d) % 32
            if phase <= 16:
                u, v = (8-phase)*.25, 0
            else:
                angle = math.pi*(phase-16)/16
                u, v = -2*math.cos(angle), 1.41*math.sin(angle)
            c.key(t, "linear", **{limb: rise(v, 0, u)})
    for t in range(0, 32, 4):
        k = math.cos(t*math.pi/16)
        c.key(t, ridge=pose((0, 0, 7*k), (0, 1.83*(1-k), 0),
                            (1+.1*k, 1-.13*k, 1)),
              head=bend(3*k, 5*k, -6*k), feeler_l=bend(0, 0, 23*k),
              feeler_r=bend(0, 0, 14*k))
    c.key(32, "linear", auger=bend(-360))
    c = a.clip("hurt", 24)
    c.key(4, "out", head=pose((11, -17, 24), (-2, 1.35, 0)),
          fore=rise(.81, 0, -2.14), ridge=size((1.09, .83, 1.12)), tail=rise(1.3),
          feeler_l=bend(0, 0, 44), feeler_r=bend(0, 0, -33), eyes=size((1, .11, 1)))
    c.key(11, head=bend(-4, 6, -11), ridge=rise(1.08), eyes=size((1, .84, 1)))
    c.key(16, tail=rise(.76, 0, -1))
    c = a.clip("down", 45)
    c.key(7, head=pose((0, 8, 14), (-1, 2.7, 0)), eyes=size((1, .1, 1)))
    c.key(15, "in", head=pose((0, 0, -52), (2, -2.9, 2)), ridge=rise(3),
          tail=bend(0, 0, -26), feeler_l=bend(0, 0, 49), feeler_r=bend(0, 0, -33))
    c.key(21, root=size((1.11, .59, 1.11)), tail=rise(2))
    c.key(26, "out", root=pose((13, 0, 0), (0, 2.8, 0), (.92, .84, 1)))
    c.key(34, root=size((.89, .51, .91)))
    c.key(45, root=pose((7, 0, 0), (0, 0, 0), .03))
    c = a.clip("trench_stone", 50, release=29)
    c.key(7, head=pose((3, -5, -46), (0, -2.75, .5)), ridge=rise(1.93),
          feeler_l=bend(0, 0, 23), feeler_r=bend(0, 0, -9))
    c.key(12, head=bend(-7, -13, -16), ridge=rise(.88), fore=rise(.53, 0, -1))
    c.key(21, head=pose((-14, -18, 32), (-4, 2, 0)), ridge=rise(2.1, 0, -1.63),
          fore=rise(1, 0, -1.38), feeler_l=bend(0, 0, -13), feeler_r=bend(0, 0, -22))
    c.key(29, "in", head=pose((-4, 10, 11), (2.13, 1.81, 0)), fore=rise(1.4, 0, 2))
    c.key(35, "out", head=bend(8, 14, -24), ridge=rise(.76, 0, 1))
    c.key(42, head=bend(-4, 2, 6))
    toss(c, ((4, 12, 1, 5, 0, 0), (7, 14, 3, 6, 4, .95),
             (12, 14, 8, 7, 14, .95), (21, 5, 20, 9, 49, .95),
             (26, 12, 20, 8, 28, .95), (28, 18, 18, 7, -4, .95),
             (29, 21, 18, 6, -24, None)))
    c = a.clip("worm_mound", 44, release=32)
    c.key(8, head=pose((-8, -7, 10), (-1, 1.64, 0)), ridge=rise(.88))
    c.key(13, head=bend(0, 17, -37), ridge=rise(2.6), tail=bend(0, 0, -9))
    c.key(20, head=bend(0, 11, -78), fore=pose(p=(.48, -2.2, 0), s=.81),
          ridge=rise(2.7, 0, 2.61), tail=rise(2.08, 0, 1.64))
    c.key(25, fore=pose(p=(.2, -5.08, 0), s=0), ridge=pose((0, 0, -38), (4, -.33, 0), .93),
          tail=pose((0, 0, -33), (4, 2.4, 0)))
    c.key(29, ridge=pose(p=(7.1, -6.6, 0), s=0), tail=pose((0, 0, -55), (7, .93, 0), .74))
    c.key(32, tail=pose(p=(9.81, -4, 0), s=0))
    c.key(44, fore=size(0), ridge=size(0), tail=size(0))
    c.key(25, "linear", auger=bend(-1080))
    scatter(c, 19, .91)
    c = a.clip("worm_emerge", 51, release=18)
    c.key(0, fore=size(0), ridge=size(0), tail=size(0))
    c.key(8, fore=pose(p=(-3.3, -5.1, 0), s=0), head=bend(1, -12, 64))
    c.key(13, fore=pose(p=(-2.44, -3, 0), s=.59), ridge=pose(p=(2.7, -6.56, 0), s=0))
    c.key(18, "out", fore=pose(p=(-.81, 2.1, 0), s=.94), head=bend(-5, -10, 48),
          ridge=pose(p=(2.3, -1.4, 0), s=.72), tail=pose(p=(3, -4, 0), s=0))
    c.key(24, fore=rise(3.7), ridge=rise(1.47), head=bend(2, 7, 17),
          tail=pose(p=(1.32, -.7, 0), s=.87), feeler_l=bend(0, 0, 23), feeler_r=bend(0, 0, -14))
    c.key(32, "in", head=rise(-1), fore=size((1.07, .84, 1.05)), ridge=rise(.6), tail=rise(.7))
    c.key(38, "out", head=bend(2, 0, 8), fore=rise(.48), tail=rise(.22))
    c.key(26, "linear", auger=bend(-1080))
    c.key(51, auger=bend(-1080))
    scatter(c, 7, 1.07)
    c = a.clip("worm_break", 56, release=12)
    c.key(0, head=bend(-14, 0, 18))
    # Project the three segments around their shared centre. The clods have
    # independent ballistic paths and stay in world space as the worm spins.
    for t, u, v, spin, k, sx, sy in (
            (0, 0, -6, 0, 0, 1, 1), (4, 0, -5, 0, .19, 1, 1),
            (7, 0, 1.2, 7, .89, 1, 1), (12, -2, 10.8, 22, 1, 1, 1),
            (16, -3.3, 15.06, 36, 1, 1, 1), (19, -3.9, 16.2, 42, 1, 1, 1),
            (22, -3, 15.29, 37, 1, 1, 1), (26, -2, 10.8, 21, 1, 1, 1),
            (29, -1, 5.46, 8, 1, 1, 1), (32, 0, .27, 0, 1, 1.17, .64),
            (38, 0, 2.12, 4, 1, .93, 1.09), (45, 0, .12, 0, 1, 1.05, .94)):
        theta = math.radians(spin)
        for key in ("tail", "ridge", "fore"):
            x, y, z = a.parts[key].pivot
            du = k*(x*sx*math.cos(theta)-y*sy*math.sin(theta)) - x
            dv = k*(x*sx*math.sin(theta)+y*sy*math.cos(theta)) - y
            p = pose((0, 0, spin), (u+du, v+dv, 0), (k*sx, k*sy, k))
            c.key(t, "linear" if t < 33 else "smooth", **{key: p})
    c.key(6, eyes=size((1, .11, 1)))
    c.key(12, head=bend(6, 9, 25), feeler_l=bend(0, 0, 42), feeler_r=bend(0, 0, -37))
    c.key(19, head=bend(9, 0, 13))
    c.key(32, "in", head=bend(5, 0, -24), eyes=size((1, .12, 1)))
    c.key(38, "out", head=bend(-3, -5, 11))
    c.key(45, eyes=size((1, .81, 1)))
    scatter(c, 1, 1.24)



def bridge():
    a = Rig("bridge_board", 1)
    x, y, z = COORD
    # Both halves share a jagged cut, so the intact deck has no gap.
    seam = np.where(y > -1, -1, np.where(y > -3, 1, np.where(y > -4, -1, 0)))
    for s, side in ((-1, "left"), (1, "right")):
        p = a.form(side, s*17, -2, 0)
        lumber(p)
        p.mark("F", (abs(x-seam) < 1) & (y < -1), paint=True)
        p.grid *= (x-seam)*s > 0
    for j in range(3):
        p = a.form("chip_"+str(j), 0, -2, 1, hide=True)
        p.line("H", (-2.44, -1, 1), (2.39, -4, 1), 1.36, .8)
        p.mark("G", y > -2, paint=True)
    a.clip("idle", 90, True)
    c = a.clip("down", 35, release=6)
    for t, phi, lift, d, k in ((3, -4, -.47, 0, 1), (6, 19, 1.7, 0, .99),
                               (10, 42, 2.41, -1.04, .94), (16, 61, -.32, -4, .86),
                               (25, 128, -10, -7, .54), (35, 166, -24, -10, 0)):
        c.key(t, "linear", left=pose((3, 2, phi), (-d, lift, 0), k),
              right=pose((-4, -5, -phi*1.15), (d, lift*.74, 1), k))
    for j in range(3):
        for t, s in ((4, 0), (6, .95), (12, 1), (20, .57), (26, 0)):
            u = (t-4)/22
            k = j-1
            p = pose((15*t, 0, 17*t*k), (16*k*u, 4*(11-3*k)*u*(1-u)-6*u, 5*u), s)
            c.key(t, "linear", **{"chip_"+str(j): p})
    finish(a, "Top centre at origin. Forty cubes between ends. Stretch along X to meet the banks.")


def mound():
    a = Rig("worm_mound", 1.27)
    x, y, z = COORD
    m = a.form("earth", 0, 0, 0)
    m.orb("D", (0, 1, 0), (13.79, 4.17, 7.1), 2.63)
    m.orb("E", (1, 3.25, 0), (10, 4.66, 6.44), 2.39)
    m.mark("F", y > 4.11+np.cos(x*.68)*1.2, paint=True)
    m.mark("D", y <= 1.54, paint=True)
    m.grid *= y > 0
    crest = a.form("crest", 1, 3, 0, "earth")
    crest.orb("m", (1, 6, 1), (7.91, 3.49, 5.53))
    crest.orb("^", (1, 7.4, 1.8), (7.22, 2.82, 4.34))
    crest.orb("j", (1, 5.76, 5.7), (6.75, 2.16, 2.21))
    eyes = a.form("eyes", 1, 6, 7.5, "crest")
    for u in (-2, 4):
        eyes.orb("Q", (u, 6, 7.4), (1.33, 1.46, 1.46), 2.44)
    feelers(a, "crest", 1, 8.42, 1.36, .84)
    crest.orb("F", (1, 9.16, 1.36), (5.63, 2.09, 3.21), 2.53)
    crest.orb("G", (.32, 10.31, 2.29), (2.15, 1.11, 1.56))
    for s, label in ((-1, "left"), (1, "right")):
        p = a.form(label, s*6, 2, 1)
        for u, v, w, r in ((11.44, 1.97, .8, 3.5), (8, 4.44, 3.57, 3.28),
                          (9, 2.37, 5.1, 3.35), (4.74, 2.14, 6.35, 2.82), (1.8, 1, 7.32, 2.31)):
            p.orb("E", (u*s, v, w), (r, r*.92, r*.85), 2.55)
        p.mark("F", y > 1.8+1.4*np.sin(x*1.71), paint=True)
        p.mark("+", (y > 4) & (np.sin(x) > .4) & (z > 3), paint=True)
        p.grid *= y > 0
    clods(a)
    c = a.clip("idle", 68, True)
    for t, k in ((0, 0), (11, -.5), (20, 1), (27, -.53), (39, .75), (55, -.24)):
        c.key(t, earth=size((1-.046*k, 1+.062*k, 1)),
              crest=pose((0, k*6, -5*k), (.56*k, .82*k, 0)),
              left=rise(0, 0, -.63*k), right=rise(0, 0, .68*k),
              feeler_l=bend(0, 0, k*21), feeler_r=bend(0, 0, k*-13))
    for t, k in ((26, 1), (29, .08), (33, 1)):
        c.key(t, eyes=size((1, k, 1)))
    c = a.clip("spawn", 17)
    c.key(0, root=size((.19, .04, .52)), crest=size(0))
    c.key(8, "out", root=size((1.09, 1.14, 1)), crest=size(.94))
    c.key(13, root=size((.95, .89, 1)))
    c = a.clip("down", 32, release=6)
    c.key(3, earth=size((1.05, .83, 1)), crest=size(.9), eyes=size((1, .07, 1)))
    c.key(6, "out", crest=size(0), earth=size((1.13, .68, 1.13)))
    c.key(17, earth=size(0))
    c.key(32, earth=size(0), crest=size(0))
    for s, side in ((-1, "left"), (1, "right")):
        for t, d, lift, angle, k in ((4, 0, 0, 0, 1), (10, 4.3, 3.12, 24, .91),
                                      (17, 7, .94, 67, .73), (25, 11, -1, 94, 0)):
            c.key(t, **{side: pose((0, 0, -angle*s), (d*s, lift, 0), k)})
    scatter(c, 3, 1.13)
    finish(a, "Foot centred. The eyes and feelers mark a burrow occupied by a worm.")


if __name__ == "__main__":
    pebble()
    worker()
    worm()
    bridge()
    mound()
