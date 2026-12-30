"""Brass scales and their two attendants at the moonlit docks.

Rebuild with forms.py and the shared palette. Native yaw is zero. The
floating silhouettes and the sidestepping crab all read frontally.
"""
import math

import numpy as np

from forms import COORD
from forest import bend, pose, rise, size
from timepieces import Rig, SIDES


def tide_pan():
    a = Rig("tide_pan", 1.5)
    x, y, z = COORD
    hook = a.form("hook", 0, 18, -3)
    hook.ring("y", (0, 17.9, -3), 2.85, 1.25)
    hook.orb("e", (0, 15, -3), (4, 1.64, 2.4), 3)
    hook.orb("y", (0, 14.2, -3), (4.4, 1.26, 2.58), 3)
    hook.orb("K", (0, 15, -.86), (1.75, 1.33, 1.32))

    # A pair of swept bronze braces behind the weights, with a fork at each toe.
    sling = a.form("sling", 0, 15, -3, "hook")
    for i, side in SIDES:
        sling.path("H", [(i*3, 15, -3), (i*16, 11.7, -4), (i*19, 8, -2)], 1.38)
        sling.line("y", (i*5, 14.6, -3), (i*12.7, 12.6, -3.6), 1.32)
        sling.line("H", (i*16, 11.7, -4), (i*19, 8, 3), 1.32)
        sling.orb("y", (i*19, 8, 3), (2.25, 2.05, 2.07))

    dish = a.form("dish", 0, 7, 0, "sling")
    r = np.hypot(x, z*2.07)
    floor = 1 + 4.5*(r/21)**2.75
    inner = 4.85 + 2.1*(r/21)**3
    dish.mark("P", (r < 21) & (y > floor) & (y <= inner))
    dish.mark("h", (y >= floor+1.2), paint=True)
    dish.mark("e", (y > inner-1.36), paint=True)
    dish.mark("y", (r >= 18.5) & (r < 22.5) & (y >= 5.9) & (y < 8.2))
    dish.orb("e", (0, 1.95, 0), (10.8, 1.96, 5), 3.6)
    dish.orb("H", (0, 3.1, 0), (12.9, 1.13, 6.6), 3)
    for i, side in SIDES:
        dish.orb("v", (i*14, 7, 8.15), (1.6, 1.47, 1.18))
    dish.orb("z", (0, 5, 10), (4.75, 3.91, 2))
    dish.orb("y", (0, 5, 11), (4, 3.57, 1.61))
    dish.orb("e", (0, 5, 12), (2.85, 2.55, 1.48))
    dish.orb("K", (0, 5, 13.2), (1.74, 1.66, 1.47))

    # Each weight is a separate part. The display can replace just the
    # weight tracks from ballast while the platform rocks or the arrow floats.
    slots = []
    for j, u in enumerate((-4, 4, -12, 12)):
        key = "weight_"+str(j+1)
        slots.append(key)
        w = a.form(key, u, 5, 2, "dish", True)
        w.orb("H", (u, 8.7, 2), (3.52, 3.85, 3.35), 3)
        w.mark("y", y > 8, paint=True)
        w.orb("z", (u, 12.5, 2), (1.39, 1.68, 1.41))
        w.orb("L", (u, 14, 2), (2.49, 1.24, 2.29))
        w.orb("w", (u-.9, 10.8, 4.8), (1.3, 1.33, 1))
    arrow = a.form("arrow", 0, 13, 13, "dish", True)
    arrow.path("K", [(-4, 13, 13), (0, 17, 13), (4, 13, 13)], 1.66)
    arrow.line("K", (0, 16, 13), (0, 10, 13), 1.66)
    pulse = a.form("pulse", 0, 5, 13, "dish", True)
    pulse.ring("X", (0, 5, 13), 3.3, 1.15)

    c = a.clip("idle", 116, True)
    for t, k in [(27, 1), (64, -.71), (92, .52)]:
        c.key(t, sling=bend(0, k*4, k*2.7), dish=bend(-2*k, 0, -k*3.1))
    c = a.clip("walk", 48, True)
    c.stride = 26
    c.key(12, hook=pose((0, 0, 5), (0, 1.62, 0)), dish=bend(0, 0, -5))
    c.key(36, hook=pose((0, 0, -4), (0, .58, 0)), dish=bend(0, 0, 4))
    c = a.clip("ballast", len(slots))
    for i, key in enumerate(slots):
        c.key(i, **{key: pose(p=(0, 8, 0), s=0)})
        c.key(i+1, "in", **{key: rise(0)})
        c.key(i+1, "out", **{key: size(1)})
        c.key(len(slots), "out", **{key: size(1)})
    c = a.clip("light", 56, True)
    for t, lift, scale in ((0, 0, .8), (18, 2, 1.13), (31, 3, .92), (46, .25, .73)):
        c.key(t, arrow=pose(p=(0, lift, 0), s=scale))
    c.key(22, hook=rise(1.8), dish=bend(-3))
    c = a.clip("load", 39, release=15)
    c.key(0, weight_1=pose(p=(0, 8, 0), s=0))
    c.key(15, "out", weight_1=size(1))
    c.key(15, "in", weight_1=rise(0))
    c.key(39, weight_1=size(1))
    c.key(8, hook=rise(1.42), sling=bend(-5, 0, -2))
    c.key(15, "in", hook=pose(p=(0, .66, 0), s=(1, 1.055, 1)), dish=bend(7, 0, 4),
          pulse=size(.51))
    c.key(20, "out", hook=size((1, .95, 1)), dish=bend(-4, 0, -3), pulse=size(1.31))
    c.key(25, pulse=size(0))
    c.key(27, hook=size((1, 1.02, 1)), dish=bend(0, 0, 1))
    c = a.clip("hurt", 23)
    c.key(4, "out", sling=bend(-8, 0, 11), hook=rise(1.43), dish=bend(3, 0, -5))
    c.key(12, sling=bend(3, 0, -6), dish=bend(-2, 0, 4))
    c = a.clip("down", 44)
    c.key(10, hook=rise(2), dish=bend(10, 0, -6))
    c.key(21, "in", hook=pose((11, 0, 9), (0, -7, 0), (1, .47, 1)), dish=bend(-4))
    c.key(26, "out", hook=pose((0, 0, -3), (0, -6, 0), (1, .63, 1)))
    c.key(44, hook=pose((-8, 0, 13), (0, -17, 0), .05))
    a.save()


def balloon_ray():
    a = Rig("balloon_ray", 1.24)
    x, y, z = COORD
    mantle = a.form("mantle", 0, 11, 1)
    mantle.orb("P", (0, 10.7, 0), (10.35, 6.28, 9.6), 2.2)
    mantle.orb("h", (0, 11.25, 4), (10.6, 5.3, 6.8), 2.44)
    mantle.mark("w", y < 10.5+.025*x*x, paint=True)
    mantle.mark("I", (y < 9) & (z < 3), paint=True)
    mantle.mark("J", (abs(x) < 4) & (z < 0) & (y > 12), paint=True)
    mantle.mark("P", (abs(x) < 3.4) & (y > 12), paint=True)
    for i, side in SIDES:
        # Paired head fins curve gently upwards framing the smile and nozzle.
        horn = a.form("fin_"+side, i*7, 9, 8, "mantle")
        horn.path("w", [(i*8, 9, 7), (i*9, 8, 11), (i*8, 9.2, 14), (i*7, 11, 15)],
                  [2.35, 2.18, 1.7, 1.27])
        horn.mark("I", y < 7.6, paint=True)
        horn.mark("L", z > 13, paint=True)
        eye = a.form("eye_"+side, i*5, 11.8, 9.6, "mantle")
        eye.orb("j", (i*5, 11.8, 9.6), (2.38, 2.82, 2.1))
        eye.orb("S", (i*5-.72, 12.8, 11.16), 1.04)
        mantle.orb("y", (i*6, 14.8, 7.72), (1.7, 1.14, 1.8))
        # The diving leading edge and scalloped trailing edge curl out of plane.
        wing = a.form("wing_"+side, i*7, 11, 0, "mantle")
        u = np.clip((x*i-6)/19, 0, 1)
        chord = 9.9*(1-u)**.72+1.22
        forward = 8-14.5*u**1.55
        back = forward-chord*1.78
        thick = 3.5*(1-u)+1.42
        height = 11+4.6*u**2.1-.071*z
        wing.mark("P", (x*i > 6) & (x*i < 25) &
                  (abs((y-height)/thick)**2+abs((z-forward)/(.5*(forward-back))+1)**2 < 1))
        wing.mark("h", (y > height-.8) & (z >= back+2), paint=True)
        wing.mark("I", (y <= height-.8), paint=True)
        wing.mark("K", (u > .65) & (z >= forward-2.5), paint=True)
        wing.mark("e", (z < back+2.63), paint=True)
        wing.orb("y", (i*14, 13, 2.6), (1.68, 1.17, 1.72), paint=True)
        wing.orb("y", (i*18, 14.2, .48), (1.51, 1.2, 1.63), paint=True)
    mouth = a.form("mouth", 0, 9.5, 10.55, "mantle")
    mouth.path("j", [(-2.1, 9.8, 10.5), (0, 9, 10.56), (2.1, 9.8, 10.5)], 1.05)
    tail = a.form("tail", 0, 10, -6, "mantle")
    tail.path("P", [(0, 10, -6), (0, 8, -12), (-2, 5, -15), (-8, 3.5, -16),
                    (-14, 5.9, -15)], [2.19, 1.85, 1.52, 1.31, 1.17])
    tail.orb("L", (-14, 5.94, -15), (2.27, 2.16, 1.61))
    sac = a.form("sac", 0, 15.5, -3, "mantle")
    sac.orb("H", (0, 17.6, -3), (3.72, 3.91, 3.74))
    sac.orb("y", (0, 25.55, -3), (7.74, 8.64, 7.63))
    sac.mark("L", (abs(x) > 4.6) | ((abs(x) < 1.72) & (y < 29)), paint=True)
    sac.mark("H", y < 21, paint=True)
    sac.orb("w", (-3.5, 29.25, 2.36), (1.86, 2.42, 1.49))
    sac.orb("w", (-.25, 30.9, 2.4), (1.21, 1.23, 1.25))
    sac.ring("e", (0, 18, -3), 3.39, 1.23, axis=1)
    bubble = a.form("bubble", 0, 9.22, 13, "mantle", True)
    bubble.orb("J", (0, 9.22, 13), 4.78)
    bubble.mark("K", (y > 7.5) & (z > 11.5), paint=True)
    bubble.orb("S", (-1.45, 11, 16.5), (1.41, 1.38, 1.16))
    bubble.orb("S", (1.25, 11.9, 16.26), .99)

    def fins(c, t, flap, curl=0, trail=0):
        c.key(t, wing_l=bend(trail, 0, -flap), wing_r=bend(trail, 0, flap),
              fin_l=bend(curl, 0, 0), fin_r=bend(curl, 0, 0))

    c = a.clip("idle", 120, True)
    for t, dy, tilt, swell in [(23, 1.7, -4, 1.04), (54, -.7, 4, .96),
                               (78, 1.06, -2, 1.02), (107, -.43, 1, .99)]:
        c.key(t, mantle=pose((tilt, 0, .48*tilt), (0, dy, 0)),
              sac=pose((-tilt, 0, -.9*tilt), s=(swell, 1/swell, swell)),
              tail=bend(tilt*1.4, tilt*3, -.75*tilt))
    for t, flap, curl in [(11, -12, -3), (43, 18, 5), (70, -9, -6), (94, 12, 4)]:
        fins(c, t, flap, curl, -flap*.27)
    for t, k in [(67, 1), (70, .08), (74, 1)]:
        c.key(t, eye_l=size((1, k, 1)), eye_r=size((1, k, 1)))
    c = a.clip("walk", 44, True)
    c.stride = 38
    for t, dy, roll, flap in [(9, 1.7, -3.5, -18), (25, -.64, 5, 24), (36, -.18, -2, 10)]:
        c.key(t, mantle=pose((.8*roll, abs(roll)*2, roll), (0, dy, 0)),
              sac=bend(-roll, 0, roll), tail=bend(1.4*roll, abs(roll)*5))
        fins(c, t, flap, .42*flap, -flap*.32)
    c = a.clip("bubble_arc", 64, release=32)
    c.key(13, mantle=pose((-3, -4, 0), (0, 1.1, 0)), sac=size(1.1))
    c.key(23, mantle=pose((8, -9, -4), (0, -.77, 0)), sac=size(1.19),
          mouth=size((.48, 1.98, 1)))
    c.key(32, "out", mantle=pose((-13, 14, 4), (0, .95, 0)), sac=size((.86, .53, .89)),
          mouth=size((.6, 2.86, 1)))
    c.key(40, mantle=pose((-3, 7, -1), (0, 1.2, 0)), sac=size(.79), mouth=size((.76, 1.4, 1)))
    c.key(52, mantle=pose((3, 0, 1), (0, -.35, 0)), sac=size(1.06))
    for t, flap, curl in ((16, 11, 3), (23, 28, 8), (32, -14, -21), (47, 11, -6)):
        fins(c, t, flap, curl)
    for t, dx, dy, dz, k in ((18, 0, 0, 0, 0), (26, 0, 0, 3, .55), (32, 0, 1, 6, 1.16),
                             (39, 7, 7, 7, 1.27), (46, 15, 11, 7, .78), (51, 20, 14, 7, 0)):
        c.key(t, "linear", bubble=pose(p=(dx, dy, dz), s=k))
    c.key(23, tail=bend(-6, -25))
    c.key(38, tail=bend(15, 17))
    c = a.clip("hurt", 26)
    c.key(5, "out", mantle=pose((-9, -15, 8), (-1, 1, -1)), sac=size((.83, 1.08, .82)),
          eye_l=size((1, .12, 1)), eye_r=size((1, .12, 1)))
    c.key(14, mantle=bend(5, 5, -4), sac=size((1.08, .94, 1)), tail=bend(15, 23))
    c.key(16, eye_l=size(1), eye_r=size(1))
    fins(c, 7, -21, 12)
    fins(c, 15, 12, -3)
    c = a.clip("down", 55)
    c.key(10, mantle=pose((-9, 0, -3), (0, 1.49, 0)), sac=size(1.1))
    c.key(21, sac=pose((0, 0, -22), s=(.8, .26, .8)), tail=bend(15, 21),
          eye_l=size((1, .13, 1)), eye_r=size((1, .13, 1)))
    c.key(32, "in", mantle=pose((8, 16, 1), (0, -6.1, 0), (1, .64, 1)), sac=size(.16))
    c.key(38, "out", mantle=pose((-2, 4, -2), (0, -5.3, 0), (1, .82, 1)))
    c.key(55, mantle=pose((0, 0, 0), (0, -9.2, 0), (.87, .2, .7)), sac=size(.05))
    fins(c, 12, -11, -8)
    fins(c, 25, 32, 9)
    fins(c, 34, -3)
    fins(c, 43, 12)
    fins(c, 55, -6)
    a.save()


def brass_crab():
    a = Rig("brass_crab", 1.19)
    x, y, z = COORD
    shell = a.form("shell", 0, 10, 0)
    shell.orb("x", (0, 10, 0), (10.88, 7, 8.21), 2.42)
    shell.mark("H", y > 7, paint=True)
    shell.mark("L", (y > 12) | ((y > 9) & (z < -4)), paint=True)
    shell.mark("y", y > 15.3, paint=True)
    shell.mark("e", (y < 8.6) & (y > 6), paint=True)
    shell.orb("v", (0, 8.48, 6.57), (6.95, 3.8, 2.33), 2.22)
    shell.path("j", [(-2.7, 10.12, 8.5), (0, 9, 8.69), (2.7, 10.12, 8.5)], 1.08)
    shell.ring("z", (0, 11, -7.51), 4.3, 1.38)
    shell.orb("h", (0, 11, -7.84), (3.34, 3.4, 1.46))
    shell.orb("K", (0, 11, -8.5), 1.64)
    legs = []
    for i, side in SIDES:
        # Two swivelling eyestalks sit above a low armoured hull.
        stalk = a.form("stalk_"+side, i*4, 14, 2, "shell")
        stalk.line("z", (i*4, 14, 2), (i*5, 19, 3), 1.92)
        stalk.orb("y", (i*4.88, 18.92, 3), (4.15, 4.27, 3.67))
        stalk.orb("q", (i*4.88, 18.92, 4.08), (3.82, 3.9, 3.48))
        lens = a.form("eye_"+side, i*4.88, 19, 6.3, "stalk_"+side)
        lens.orb("S", (i*4.88, 19, 6.31), (3.19, 3.32, 2.57))
        lens.orb("j", (i*4.5, 18.79, 7.64), (2.29, 2.63, 1.86))
        lens.orb("w", (i*4.5-.58, 19.75, 9), 1.06)
        shell.orb("y", (i*7.9, 10, 5.89), 1.82)
        # Hinges stay visible even at a distance. Both lower jaws can close.
        arm = a.form("arm_"+side, i*8.1, 10, 1, "shell")
        arm.path("z", [(i*7, 10, 1), (i*13, 11, 1), (i*15, 16, 4)], [2.2, 2.77, 2.23])
        arm.orb("y", (i*13, 11, 1), 2.87)
        claw = a.form("claw_"+side, i*15, 16, 4, "arm_"+side)
        claw.orb("H", (i*15.6, 17.15, 4.6), (5.33, 5.54, 4.27), 2.23)
        claw.path("L", [(i*17.2, 18, 4.6), (i*19, 22.63, 4.45),
                        (i*18.3, 25.85, 4.45), (i*16.8, 28.72, 4.47)],
                  [3.46, 2.24, 1.59, 1.23])
        claw.mark("v", y > 26, paint=True)
        claw.orb("y", (i*15.9, 17.5, 8.41), (3.1, 3.17, 1.42))
        claw.orb("g", (i*15.9, 17.5, 9.2), (2.04, 2.12, 1.18))
        claw.orb("K", (i*15.9, 17.5, 10.2), 1.35)
        jaw = a.form("jaw_"+side, i*13, 19.4, 4.35, "claw_"+side)
        jaw.path("y", [(i*13.55, 19.37, 4.35), (i*11.45, 22, 4.35),
                       (i*11, 24.19, 4.35), (i*12.2, 26.14, 4.35)],
                 [2.45, 2.14, 1.56, 1.14])
        jaw.mark("v", y > 24.8, paint=True)
        for j, depth in enumerate((-5, .3, 5)):
            leg = "leg_"+side+str(j+1)
            legs.append((leg, i, j))
            u = 15.5 - j*2.55
            foot = a.form(leg, i*5, 9, depth*.68)
            foot.path("x", [(i*4, 9, depth*.69), (i*u, 8.15, depth),
                            (i*(u+2.35), 1.29, depth*1.39)], [2.18, 2.1, 1.31])
            foot.mark("H", y > 6, paint=True)
            foot.mark("e", y < 3, paint=True)
            foot.orb("y", (i*u, 8, depth), 2.19)
        jets = a.form("spray_"+side, i*16, 22, 5, "claw_"+side, True)
        for j in (-1, 0, 1):
            b = 16+j*3.9
            jets.line("K", (i*b, 24.8, 6), (i*(b+j*.92), 29-abs(j), 8), 1.33, 1.88)
            jets.orb("w", (i*(b+j*.92), 29-abs(j), 9.35), 1.16)

    c = a.clip("idle", 126, True)
    for t, r, lift in ((22, 3, .78), (51, -2, -.21), (74, 2.38, .68), (104, -1, 0)):
        c.key(t, shell=pose((0, 0, r), (0, lift, 0)), arm_l=bend(0, 0, -r*1.71),
              arm_r=bend(0, 0, -r), stalk_l=bend(.26*r, r*2, -r), stalk_r=bend(.26*r, r*2, -r))
    for t, k in ((13, 0), (19, 1), (28, .2), (33, 1), (49, 0)):
        c.key(t, jaw_r=bend(0, 0, -k*34), claw_r=bend(-k*4, 0, -k*8))
    c.key(83, stalk_l=bend(-3, 0, 13), stalk_r=bend(4, 0, -15))
    c.key(91, eye_l=size((1, .06, 1)), eye_r=size((1, .06, 1)))
    for t in (87, 95):
        c.key(t, eye_l=size(1), eye_r=size(1))

    c = a.clip("walk", 24, True)
    c.stride = 12
    for t, k in ((6, 1), (18, -1)):
        c.key(t, shell=pose((0, k*3, -k*3.4), (0, .89, 0)),
              arm_l=bend(k*9, 0, k*5), arm_r=bend(-k*9, 0, k*5),
              jaw_l=bend(0, 0, 17+10*k), jaw_r=bend(0, 0, -17+10*k))
    c.key(12, shell=rise(0))
    # A crab sidesteps along +X. Exactly half of each tripod cycle compensates
    # world travel. The raised feet follow a sampled ellipse back to the front.
    for leg, i, j in legs:
        phase = 12*((j+(i < 0)) % 2)
        for t in range(25):
            step = (t+phase) % 24
            if 0 < step < 12:
                continue
            u = math.pi*(step-12)/12
            c.key(t, "linear", **{leg: rise(2.6*math.sin(u), 0, -3*math.cos(u))})

    c = a.clip("clamp_spray", 56, release=28)
    for t, shift, roll, lift, swing, pinch in ((11, -1, 2, .3, -4, 9),
                                               (20, -1.6, 4, -.82, -14, -15),
                                               (28, .48, -3, 1.54, 6, 29),
                                               (34, -.66, 2, .65, 1, 31),
                                               (45, .22, -.5, -.21, 7, 5)):
        ease = "out" if t == 28 else "smooth"
        c.key(t, ease, shell=pose((roll, roll, roll), (shift, lift, 0)),
              arm_l=bend(-lift*5, 0, swing), arm_r=bend(-lift*4, 0, swing),
              claw_l=bend(-lift*2, 0, -swing*1.6), claw_r=bend(-lift*2, 0, -swing*1.6),
              jaw_l=bend(0, 0, pinch), jaw_r=bend(0, 0, -pinch))
    for t, k, dx, dy in ((22, 0, 0, 0), (28, .58, 0, 0), (34, 1, 4, 4),
                         (39, .72, 9, 6.75), (45, 0, 13, 6.1)):
        c.key(t, "linear", spray_l=pose((0, 0, -dx*1.45), (dx, dy, 0), k),
              spray_r=pose((0, 0, -dx*1.45), (dx, dy, 0), k))
    c = a.clip("hurt", 22)
    c.key(4, "out", shell=pose((-9, -7, 7), (-.92, .55, -1.15)),
          eye_l=size((1, .18, 1)), eye_r=size((1, .18, 1)),
          arm_l=bend(9, 0, 16), arm_r=bend(9, 0, -14))
    c.key(12, shell=bend(4, 3, -2), eye_l=size(1), eye_r=size(1),
          arm_l=bend(-9, 0, -7), arm_r=bend(-9, 0, 6))
    c = a.clip("down", 48)
    c.key(9, shell=pose((-11, 0, -3), (0, 2, 0)), jaw_l=bend(0, 0, 31), jaw_r=bend(0, 0, -31))
    c.key(19, "in", shell=pose((6, 0, 4), (0, -3, 0)),
          arm_l=bend(4, 0, 33), arm_r=bend(4, 0, -33),
          eye_l=size((1, .12, 1)), eye_r=size((1, .12, 1)))
    c.key(26, "out", shell=pose((-2, 0, -2), (0, -2.1, 0)),
          arm_l=bend(2, 0, 19), arm_r=bend(2, 0, -19))
    c.key(48, shell=pose((3, 0, 0), (0, -6, 0), (1, .47, 1)),
          arm_l=bend(0, 0, 29), arm_r=bend(0, 0, -29),
          stalk_l=bend(13), stalk_r=bend(13))
    for leg, i, j in legs:
        c.key(9, **{leg: bend(0, 0, -i*6)})
        c.key(20+j, **{leg: pose((0, 0, i*21), (0, -2, 0), .87)})
        c.key(48, **{leg: pose((0, 0, i*12), (0, -5, 0), .5)})
    a.save()


if __name__ == "__main__":
    tide_pan()
    balloon_ray()
    brass_crab()
