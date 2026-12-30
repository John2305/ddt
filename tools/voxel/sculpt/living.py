"""Expedition glyphs. Both read upright from +Z, even during westbound travel."""
from pathlib import Path
import sys

import numpy as np

from forest import ASSETS, SIDES, X, Y, Z, Figure, pose, bend, rise, size
from typeset import blink, gait


def wing(f, side, key):
    # Each return stroke of the B ends in a wrist. The two wrists sit at
    # different heights, but their long outer fingers meet the same airfoil.
    high = side > 0
    base = 24 if high else 16
    w = f.part("wing_"+key, (side*10,base,-1), "bowl_"+key)
    x = X*side
    edge = np.interp(x, [10,14,19,23,26], [base+1,26,29,28,22])
    hem = np.interp(x, [10,15,21,26], [base-1,12,14,18])
    for a,b in [(10,15),(15,21),(21,26)]:
        u = np.clip((x-a)/(b-a),0,1)
        hem += 3.2*np.sqrt(4*u*(1-u))
    depth = -1-.24*(x-10)+.22*(Y-22)
    w.add("m", (x>10)&(x<26)&(Y<=edge)&(Y>hem)&(abs(Z-depth)<1.52))
    w.paint("N", Z>depth)
    w.tube("N", (side*10,base,-1,2.4), (side*14,25,-1,2.05),
           (side*19,28,-1.6,2.05), (side*23,27,-3,1.7), (side*25,23,-4,1.23))
    for i,j,k in [(15,12,-4.2),(21,14,-5),(25,18,-5.3)]:
        w.tube("^", (side*19,28,.15,1.33), (side*i,j,k+.6,1.08))
    w.paint("m", (Y<edge-2)&(Z<depth+.6))
    w.paint("^", (Y>edge-.65)&(x<22))
    w.tube("O", (side*18.8,28,-1.6,1.75), (side*20.1,31,-1.1,1.08))


def bat():
    f = Figure("exp_bat", "A split B. The upper arch unfurls right and the lower return opens left.", .55)
    stem = f.part("body", (0,20,0))
    stem.tube("N", (-10,7,0,3.45), (-10,32,0,3.45))
    stem.tube("N", (-10,20,0,3.42), (3,20,0,3.35))
    upper = f.part("bowl_r", (-10,26,0), "body")
    upper.tube("N", (-10,32,0,3.35), (2,32,0,3.4), (7,30.5,0,3.36),
               (9.6,27,0,3.38), (9,24,0,3.4), (5,21,0,3.4), (1,20,0,3.35))
    lower = f.part("bowl_l", (-10,13,0), "body")
    lower.tube("N", (1,20,0,3.35), (8,18.5,0,3.4), (11.5,15,0,3.5),
               (11,11,0,3.46), (8,8,0,3.38), (3,7,0,3.6),
               (-10,7,0,3.35), (-10,16,-1,2.8))
    for part in (stem,upper,lower):
        part.paint("m", Z<-1.65)
        part.paint("^", Z>1)
    for s,k in SIDES:
        wing(f,s,k)
        x = -2.5+s*5.5
        ear = f.part("ear_"+k, (x,32,0), "bowl_r")
        ear.tube("N", (x,32,-.7,3.25), (x+s*2.7,39,-1,1.16))
        ear.tube("O", (x,33,1,1.64), (x+s*2.25,37,.4,1.06))
        x = -2.5+s*3.1
        eye = f.part("eye_"+k, (x,20.5,3.7), "body")
        eye.orb("j", x,20.5,3.8,3.3,3.5,2.54)
        eye.orb("0", x,20.5,5.3,2.61,2.85,1.92)
        eye.orb("j", x+.47,20.5,6.5,1.21,2.16,1.31)
        eye.orb("W", x-.42,21.75,7.3,1.01,.99,1.18)
        x = s*6
        foot = f.part("foot_"+k, (x,6,0), "bowl_l")
        foot.tube("N", (x,6,0,2.15), (x-s*.4,2.5,.45,1.96))
        for j in (-1,1):
            foot.tube("L", (x+j*1.2,4,.5,1.45), (x+j*1.52,3,3.2,1.05))
    mouth = f.part("jaw", (-2.5,18,3), "body")
    mouth.orb("j", -2.5,16.55,3,5.1,2.68,2.68)
    mouth.orb("M", -2.5,14.96,5,3.42,1.13,1.04)
    for s,_ in SIDES:
        x = -2.5+s*3.45
        stem.tube("w", (x,18,5.74,1.46), (x-s*.31,15.52,6.4,1.02))

    def spread(a,fold=0,arch=0):
        pose_map = {}
        for s,k in SIDES:
            pose_map["wing_"+k] = bend(-s*7, s*fold, s*a)
            pose_map["bowl_"+k] = bend(-s*arch, s*arch*.7, s*arch*.33)
            pose_map["foot_"+k] = bend(8+a*.52, 0, s*(6+a*.28))
        return pose_map

    c = f.clip("idle",72,True)
    for t,h,a,v in [(0,0,0,16),(12,1.5,-26,12),(24,2.8,16,38),
                    (36,.6,-30,5),(48,.23,21,35),(60,1.4,-24,8)]:
        c.key(t,body=pose((0,h*1.5,h),(0,h,0)),**spread(a,v,a*.16))
    c.key(14,ear_l=bend(-31,0,22))
    c.key(19,ear_l=bend(8,0,-5))
    c.key(26,ear_l=bend())
    blink(c,40)
    c = f.clip("walk",28,True,20)
    for t,a,h,r in [(0,20,0,-5),(7,-38,3,0),(14,16,5.3,4),(21,-33,2.5,-2)]:
        c.key(t,body=pose((3,6,r),(0,h,0)),**spread(a,26+a*.36,a*.16))
    c = f.clip("bite",40,release=21)
    c.key(8,body=pose((-6,-6,5),(-1,2,-2)),jaw=size((.95,.53,1)),**spread(16,48))
    c.key(16,body=pose((-9,5,7),(-1,5,0)),jaw=size((1.26,1.9,1.31)),
          ear_l=bend(32,0,17),ear_r=bend(32,0,-17),**spread(27,-8,7))
    c.key(21,"in",body=pose((9,11,-7),(3,-.6,3),(1.07,.9,1)),
          jaw=size((1.1,.83,1)),**spread(-34,2,-5))
    c.key(24,"out",body=pose((5,6,-4),(2,-.8,2)),jaw=size((1,.32,.9)))
    c.key(30,body=rise(1),jaw=size(1),**spread(-9,25))
    c = f.clip("hurt",22)
    c.key(4,"out",body=pose((8,-11,14),(-1.4,1,0),(1.08,.86,.9)),
          wing_l=bend(-8,-26,-40),wing_r=bend(9,20,-36),ear_l=bend(-40))
    c.key(12,body=pose((-2,8,-5),(0,1.2,0)),**spread(18,25))
    blink(c,1)
    c = f.clip("down",38)
    c.key(8,"out",body=pose((-5,15,-9),(0,5,0)),**spread(20,15),jaw=size((1,.25,1)),
          eye_l=size((1,.12,1)),eye_r=size((1,.12,1)))
    c.key(18,"in",root=size((1.04,.29,1)),body=rise(),**spread(-23,48),
          ear_l=bend(46),ear_r=bend(46))
    c.key(22,"out",root=size((1,.39,1)),**spread(-8,56))
    c.key(29,root=size((.9,.25,.91)))
    c.key(38,"in",root=size(0))
    return f


def scales(part, x, y, slope):
    """A repeated lozenge wraps around the tube. The belly stays pale."""
    along = (X-x) + slope*(Y-y)
    across = Y-y - slope*(X-x)
    part.paint("q", Z<-.6)
    part.paint("Q", (across<-1.42)&(Z>-.5))
    pattern = abs((along+9)%18-9) + abs(across)
    part.paint("u", (pattern<4)&(Z>0))
    part.paint("0", (pattern<2.35)&(Z>0))


def snake():
    f = Figure("exp_snake", "The terminal stroke of an S uncoils into a fork-tongued viper.", .58)
    body = f.part("body", (0,14,0))
    body.tube("~", (-19,19,-1,3.04), (-15,16,-.6,3.17), (-4,14.5,.6,3.25),
              (7,14,1,3.25), (15,13,.6,3.13), (18,11,0,3.1))
    scales(body,-6,14.65,-.089)
    coil = f.part("coil", (18,11,0), "body")
    coil.tube("~", (18,11,0,3.08), (18,8,0,3.06), (14,5,-.3,3.22),
              (5,4.4,-.77,3.1), (-10,4.9,-1,2.9))
    scales(coil,11,4.45,-.02)
    tail = f.part("tail", (-10,5,-1), "coil")
    tail.tube("~", (-10,4.9,-1,2.92), (-16,5.5,.3,2.69), (-20,8,1.5,2.2),
              (-22.6,12,1.7,1.14))
    tail.paint("q", Z<-.7)
    tail.paint("0", X<-19)
    tail.paint("g", (X<-16)&(X>-18))
    hood = f.part("hood", (-19,19,-1), "body")
    hood.tube("~", (-19,19,-1,3.05), (-18.5,22,-.8,3.15), (-13,24.6,0,3.16),
              (-6,25.1,0,3.18), (4,24.9,0,3.08), (9,24,0,3))
    scales(hood,-8,25,0)
    # A wedge in plan and in profile. The eyes sit along the wide end.
    head = f.part("head", (8,24,0), "hood")
    head.tube("~", (7,24.7,0,3.54), (11,25,1,4.72), (19.5,23.8,2,2.2))
    for s,k in SIDES:
        head.tube("~", (7.2,25,s*3.9,2.7), (13,24.5,1+s*3.6,2.55),
                  (19.75,23.8,2+s*1.1,1.94))
        foot = f.part("foot_"+k, (s*7,3,-.3))
        foot.orb("q",s*7,3.83,-.45,2.38,2.54,2.62)
        foot.orb("q",s*7,2.24,.45,3.42,2.25,3.67)
        foot.orb("Q",s*7,1.65,2.2,3,1.68,2.32)
        x = 12.25+s*2.88
        eye = f.part("eye_"+k, (x,25.6,5.6), "head")
        eye.orb("g", x,25.6,5.5,2.88,3.28,2.4)
        eye.orb("0", x,25.65,6.4,2.57,2.8,2.21)
        eye.orb("j", x+.52,25.54,8,1.24,2.5,1.3)
        eye.orb("W", x,26.82,8.75,1.05,.98,.98)
    head.paint("q", Y<23)
    head.orb("g", 19.6,24.55,4,1.05,.98,1.07)
    head.orb("0", 9.2,28.6,1.5,2,1,2.55)
    lower = f.part("jaw", (9,22,1), "head")
    lower.tube("v", (9,22,1,2.37), (14,21.77,1.3,1.87), (20,21.7,2.2,1.57))
    lower.tube("M", (10,22.9,2.5,1.85), (19.6,22.43,3.32,1.14))
    for s,k in SIDES:
        x = 16.49+s*2.5
        fang = f.part("fang_"+k, (x,23,4.2), "head")
        fang.tube("w", (x,23,4.2,1.37), (x-.25,19.85,4.65,.97))
    tongue = f.part("tongue", (19.65,22.4,2.4), "head", True)
    for s,_ in SIDES:
        tongue.tube("O", (19.65,22.4,2.4,1.28), (23.44,22,2.75,1.07),
                    (26.85,22+s*2.54,3.63,1.01))

    c = f.clip("idle",89,True)
    c.key(18,hood=bend(0,6,3),head=bend(-6,-11,4),tail=bend(0,-6,-11))
    c.key(35,hood=bend(0,-2,0),head=bend(1,6,-3),tail=bend(0,13,8))
    c.key(52,hood=bend(0,3,-1.4),head=bend(-2,-4,1),tail=bend(0,-12,-8))
    c.key(61,hood=bend(0,-4,.7),head=bend(0,-7,3),tail=bend(0,4,3))
    c.key(72,hood=bend(0,2,2.4),head=bend(-5,3,0))
    for t,h,a in [(46,0,0),(52,.93,8),(56,.54,-4),(61,1.18,3),(65,.83,-5),(69,0,0)]:
        c.key(t,tongue=pose((0,0,a),s=(h,min(h*2,1),min(h*2,1))),jaw=bend(0,0,-4*h))
    blink(c,23)
    c = f.clip("walk",24,True,8)
    gait(c,8,1.35)
    for t,u in [(0,0),(6,1),(12,0),(18,-1)]:
        c.key(t,body=pose((0,-8*u,2*u),(1.5*u,abs(u)*.47,0)),hood=bend(0,18*u,.7*u),
              head=bend(-4*abs(u),-14*u,2*u),coil=bend(0,10*u,-1.6*u))
    for t,v in [(3,-1),(9,0),(15,1),(21,0)]:
        c.key(t,tail=bend(0,16*v,-11*v))
    c = f.clip("bite",33,release=17)
    c.key(7,body=pose((0,-9,1),(-1,.3,0)),hood=pose((0,12,4),s=(.86,1,1)),
          head=bend(-5,-18,9),tail=bend(0,-14,-19),jaw=bend(0,0,-18),tongue=size(1))
    c.key(12,hood=pose((0,7,6),s=(.89,1,1)),head=bend(-8,-9,7),
          jaw=bend(0,0,-38),tongue=size(.57),fang_l=size(1.35),fang_r=size(1.35))
    c.key(16,tongue=size(0),jaw=bend(0,0,-23))
    c.key(17,"in",body=pose((0,3,-3),(1.6,.8,0)),hood=pose((0,-3,-4),s=(1.13,.96,1)),
          head=bend(6,-12,-3),tail=bend(0,9,8),jaw=bend(0,0,-10))
    c.key(19,"out",jaw=bend(0,0,3),fang_l=size(.85),fang_r=size(.85))
    c.key(21,"out",hood=pose((0,2,-3),s=1),head=bend(2,0,1),body=rise())
    c.key(25,jaw=bend(),fang_l=size(1),fang_r=size(1))
    c = f.clip("hurt",22)
    c.key(4,"out",body=pose((2,-10,2),(-1,-.85,0),(1,.86,1)),hood=bend(0,18,3),
          head=bend(0,-14,21),tail=bend(0,-20,-26),jaw=bend(0,0,-14))
    c.key(12,body=size((1,1.04,1)),hood=bend(0,-5,1),head=bend(0,4,-6),tail=bend(0,6,11))
    blink(c,1)
    c = f.clip("down",38)
    c.key(8,"out",body=rise(1),hood=bend(0,-12,6),head=bend(-6,-5,-20),
          eye_l=size((1,.11,1)),eye_r=size((1,.11,1)),tail=bend(0,8,-25))
    c.key(18,"in",root=size((1.09,.34,1)),body=rise(),hood=bend(0,7,-8),
          head=bend(3,6,-20),tail=bend())
    c.key(23,"out",root=size((1,.41,1)),tail=bend(0,5,-9))
    c.key(29,root=size((.91,.28,1)),tail=bend())
    c.key(38,"in",root=size(0))
    return f


if __name__ == "__main__":
    output = Path(sys.argv[1]) if len(sys.argv)>1 else Path(ASSETS)
    (output/"anim").mkdir(parents=True,exist_ok=True)
    for make in (bat,snake):
        make().save(output)
