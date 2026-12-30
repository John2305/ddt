"""Celadon kiln. Face +Z, feet at y=0, unit scale in world-space voxels.

On the elephant, keep glaze_1 through glaze_N visible. No animation touches
their scale. The nozzle and raised forefeet mark the two release points.
"""
from pathlib import Path
import sys

import numpy as np

from forest import ASSETS, SIDES, A, X, Y, Z, Figure, bend, pose, rise, size


def blink(c, tick, hold=1):
    for t, k in ((tick,1), (tick+3,.12), (tick+3+hold,.12), (tick+6+hold,1)):
        c.key(t, eye_l=size((1,k,1)), eye_r=size((1,k,1)))


def torus(f, ink, radius, height, width):
    f.add(ink, (np.hypot(X,Z)-radius)**2+(Y-height)**2 < width**2)


def jar():
    f = Figure("glaze_jar", "An unbreakable fountain with two swimming carp handles.", 1.64)
    jar = f.part("body", (0,2,0))
    r = np.hypot(X,Z)
    a = np.arctan2(X,Z)
    profile = np.interp(Y[:, :, 0].ravel(),
                        [0,2,4,7,11,16,19,22,25,27,29,32,33],
                        [8,8,7,9,10.5,11.5,11.5,11,9,7,6,7,8])[None,:,None]
    jar.add("S",(Y>=0)&(Y<33)&(r<profile)&((Y<29)|(r>5)))
    jar.paint("w",Y<16)
    jar.paint("P",(Y<4)|((Y>26)&(r<5.6)))
    torus(jar,"h",7,1.6,1.43)
    torus(jar,"y",7,3,1)
    # Two fired bands and a wavy edge where the cobalt has run.
    band = Y-1.35*np.cos(a*6)
    jar.paint("I", (band>=5)&(band<8))
    jar.paint("P", (band>=6)&(band<7))
    edge = Y-.83*np.cos(5*a)-1.8*np.cos(8*a+.5)-1.24*np.sin(3*a)
    jar.paint("y",edge>=18.8)
    jar.paint("I",edge>=20.2)
    jar.paint("P",edge>=22.4)
    jar.paint("e",(Y>=27)&(Y<30))
    jar.paint("h",(Y>=30)&(Y<32.5))
    torus(jar,"0",6.6,28.1,1.1)
    torus(jar,"S",7,31.7,1.61)
    torus(jar,"y",7.3,32.9,1)
    torus(jar,"P",5.97,32.5,1.17)
    # A raised maker's seal, a single gold bead within a rose square.
    seal = (A+abs(Y-13)<5.55)&(Z>9.2)&(Z<12.1)
    jar.add("y",seal)
    jar.paint("M",seal&(A+abs(Y-13)<4.3))
    jar.tube("0",(0,14.5,12,1),(0,12.5,12,1.68))
    for s, k in SIDES:
        fish = f.part("carp_"+k,(s*9,24,0),"body")
        fish.tube("h",(s*8,25,0,1.6),(s*12,25,0,3.03),(s*14.1,21,0,2.15),
                  (s*14.6,18,0,1.52),(s*13.3,16,0,1.36))
        fish.orb("I",s*12,24.75,0,3.01,3.5,2.7)
        fish.paint("S",(Y<25)&(A<13.4))
        fish.orb("y",s*10.12,24.6,1.1,1.72,1.44,1.7)
        fish.orb("j",s*12.73,25.2,2.2,1.62,1.72,1.48)
        fish.orb("w",s*12.38,25.62,3.06,.77,.81,.91)
        fish.tube("0",(s*14,26,0,1.15),(s*16,23,0,1.05),(s*15,21,0,1))
        fish.tube("P",(s*12.4,22.8,2,1.06),(s*15.4,21,2.35,1.34))
        tail = f.part("fin_"+k,(s*13.5,16,0),"carp_"+k)
        tail.tube("I",(s*13.7,17,0,1.61),(s*12,14,0,1.84),(s*10,12,-.7,1.24))
        tail.tube("P",(s*13,16,0,1.63),(s*15.5,14,1,1.81),(s*16.1,11,1.1,1))
        tail.paint("y",Y<13)
    pool = f.part("pool",(0,31,0),"body")
    pool.orb("J",0,31,0,5.66,2.31,5.66)
    pool.orb("K",0,32,0,4.35,1.82,4.35)
    pool.orb("S",-2,33.5,1.9,1.34,.92,1.25)
    # The stream leaves the lip as the combat event fires.
    plume = f.part("plume",(0,32,0),"body",True)
    plume.tube("J",(0,32,0,3.4),(0,36,0,2.74),(0,39,2,2.07),(0,41,6,2.56))
    plume.paint("K",(Z>-.2)&(X<1.3))
    plume.orb("S",-1,42,7,1.04,1.16,1.26)
    for s,k in SIDES:
        beads = f.part("foam_"+k,(s*1.5,33,0),"body",True)
        beads.orb("K",s*4.8,38,1.75,1.7,2.06,1.61)
        beads.orb("I",s*2.3,41,-1,1.11,1.52,1.1)
    c = f.clip("idle",108,True)
    for t,d in ((15,-1),(42,1),(69,-1),(96,1)):
        c.key(t, pool=pose((d*5,0,4*d), (0,.37*d,0), (1,1+.23*d,1)),
              carp_l=bend(0,6*d,5*d),carp_r=bend(0,-6*d,5*d))
        c.key(t+6, fin_l=bend(18*d,-12*d,15*d),fin_r=bend(-17*d,16*d,12*d))
    c = f.clip("walk",42,True,7)
    for t,s in ((0,1),(21,-1)):
        c.key(t,body=pose((0,4*s,4*s),(0,.6,0)),fin_l=bend(15*s),fin_r=bend(-15*s))
        c.key(t+6,body=pose((0,0,0),(0,0,0),(1.02,.95,1.02)))
        c.key(t+15,body=pose((0,-4*s,-2*s),(0,1,0),(.99,1.02,.99)),pool=rise(.72))
    c = f.clip("glaze_spout",57,release=24)
    c.key(9,body=pose((-9,0,0),(0,1.16,-.8),(1.04,.91,1.04)),pool=rise(-1.5),
          carp_l=bend(8,0,-12),carp_r=bend(8,0,12),fin_l=bend(-23),fin_r=bend(-23))
    c.key(17,body=pose((-4,0,0),(0,.4,-1),(1.06,.86,1.06)),pool=rise(-.3))
    c.key(18,plume=size(0))
    c.key(20,"in",plume=size((.7,.35,.7)),pool=size((1,1.46,1)))
    c.key(24,"out",body=pose((11,0,0),(0,1.55,0),(.95,1.04,.95)),plume=size((1.16,1.42,1.22)),
          carp_l=bend(-18,0,18),carp_r=bend(-18,0,-18),fin_l=bend(30,0,19),fin_r=bend(30,0,-19))
    for i,k in enumerate(("l","r")):
        bead = "foam_"+k
        c.key(19+i, **{bead:size(0)})
        c.key(26+i, **{bead:pose((-12,0,-8+i*16),(0,0,3),1)})
        c.key(35+i, **{bead:pose((15,0,2),(0,-3,7),0)})
    c.key(31,plume=size((.7,0,.8)),body=pose((-4,0,0),(0,.51,0),(1.02,.96,1.02)))
    c.key(36,plume=size(0),pool=pose((9,0,0),(0,.26,0),1))
    c.key(43,body=pose((2,0,0),(0,.29,0)),carp_l=bend(8),carp_r=bend(8),fin_l=bend(-12),fin_r=bend(-12))
    c = f.clip("hurt",24)
    c.key(4,"out",body=pose((-8,0,7),(0,1.52,-.6),(1.04,.93,1.04)),pool=rise(.54),
          carp_l=bend(8,0,21),carp_r=bend(8,0,-21))
    c.key(11,body=pose((4,0,-3),(0,.77,0),(.98,1.02,.98)),pool=rise(-1))
    c.key(17,body=pose((0,0,1),(0,.2,0),1))
    c = f.clip("down",46)
    c.key(10,body=pose((0,5,-5),(0,.77,0)),pool=rise(.95))
    c.key(19,body=pose((0,-3,3),(0,.47,0)),fin_l=bend(-10),fin_r=bend(-10))
    c.key(28,body=pose((0,1,-1),(0,.2,0)),pool=rise(-2.75))
    c.key(46,body=pose((0,0,0),(0,0,0)),carp_l=bend(12),carp_r=bend(12),pool=rise(-3))
    return f


def elephant():
    f = Figure("bisque_elephant", "A hollow coil and three individually removable drops of glaze.",1.76)
    body = f.part("body",(0,16,-8))
    body.orb("S",0,17,-6,14.7,13.3,15.8,2.35)
    body.paint("w",Y>14)
    body.paint("I",(Y>19)&(Z<0))
    body.paint("P",(Y>21)&(Z<-1))
    body.paint("y",((abs(Y-22)<.91)|(abs(Z+2.5)<1))&(Y>19)&(Z<0))
    tail = f.part("tail",(0,18,-19),"body")
    tail.tube("w",(0,19,-20,2),(-2,15,-23,1.24),(-1,10,-24,1.18))
    tail.orb("h",-1,8,-24,2.41,3.37,1.92)
    tail.paint("0",abs(Y-10.91)<.95)
    head = f.part("head",(0,21,2),"body")
    head.orb("w",0,24,5.1,14.4,14,11.53,2.3)
    head.paint("S",Y<20)
    for s,k in SIDES:
        ear = f.part("ear_"+k,(s*11,26,4),"head")
        # A soft folded fan. Two overlapping lobes give each ear a low scallop.
        ear.orb("w",s*16.6,27.5,2.3,8.58,10.08,4.27)
        ear.orb("S",s*16.7,21.3,2.8,6.8,6.09,4.1)
        ear.orb("y",s*17.37,26,4.52,6.6,8.65,2.6)
        ear.orb("I",s*17.37,26,5.7,5.73,7.66,2.42)
        ear.tube("P",(s*15.5,21,7,1.4),(s*19,24,7.55,1.3),
                 (s*20,27.2,7.6,1.51),(s*18.6,29,7.5,1.5))
        ear.orb("h",s*18,27,7.43,1.67,1.62,1.45)
        ear.orb("0",s*17.2,16.3,5,1.73,1.82,1.52)
        eye = f.part("eye_"+k,(s*7,23.25,15.5),"head")
        eye.orb("j",s*7,23.25,15.25,2.42,3.05,1.77)
        eye.orb("w",s*7-.54,24.51,16.34,1.02,1.03,.77)
        eye.orb("J",s*7+.38,21.8,16.11,1.03,.86,.81)
        head.orb("M",s*10.2,20.94,13,1.8,1.03,1.26)
        tusk = f.part("tusk_"+k,(s*8.5,18.48,12),"head")
        tusk.tube("v",(s*8.5,18.4,12.1,2.15),(s*9,16.83,15.5,1.9),
                  (s*10.33,17,18.15,1.6),(s*11.71,18.6,19.7,.97))
        tusk.paint("0",Z<14.5)
        tusk.paint("S",Z>16.5)
        for j,z in enumerate((6.5,-14)):
            name = ("front_" if j==0 else "rear_")+k
            foot = f.part(name,(s*8.8,12,z))
            foot.orb("S",s*8.8,8.4,z,5.48,8.37,5.62,3)
            foot.paint("w",Y<8.5)
            foot.paint("P",abs(Y-4.8)<1.2)
            foot.paint("y",(Y>5.65)&(Y<7))
            for i in (-1,0,1):
                foot.orb("I",s*8.8+i*2.85,1.72,z+4.53-.75*abs(i),1.37,1.52,1.37)
        shock = f.part("dust_"+k,(s*8.7,1,8),hidden=True)
        for j in range(3):
            shock.tube("0",(s*(10+j*2),1.1,12-j*4,1.04),
                       (s*(13+j*2),2.3+j,15-j*4,1.13))
    # Three bright suspended drops, on an unbroken ivory ground.
    head.orb("P",0,34,7.9,11.55,4.8,7.23,2.84)
    head.orb("y",0,33,11.6,11.54,4.96,4.36,3.63)
    head.orb("S",0,32.55,12.9,10.86,4.84,3.8,3.6)
    head.tube("0",(-9.8,36,13.26,1.12),(0,37.52,14.4,1.24),(9.8,36,13.26,1.12))
    head.orb("M",0,39,10,2.5,1.84,2.87)
    for i,x in enumerate((-6.7,0,6.7),1):
        y = 36.9-abs(x)*.12
        z = 16.3-abs(x)*.09
        head.tube("0",(x,y+.1,z-2.7,1.13),(x,y,z-.3,.95))
        drop = f.part("glaze_"+str(i),(x,y,z),"head")
        drop.tube("P",(x,y,z,1),(x,y-4.42,z,2.68))
        drop.orb("J",x,y-4.5,z+.76,2.53,2.85,1.98)
        drop.orb("K",x,y-4.76,z+1.6,1.95,2.04,1.56)
        drop.orb("S",x-.48,y-3.8,z+2.6,.89,.91,.74)
    trunk = f.part("trunk",(0,21,14),"head")
    trunk.tube("w",(0,21.4,14,4.68),(-1,18.52,17.11,4.26),(-1.5,13.2,18.21,3.5))
    trunk.paint("I",(abs(Y-17.62)<.74)&(Z>20))
    curl = f.part("curl",(-1.45,13.7,18.21),"trunk")
    curl.tube("w",(-1.45,13.7,18.21,3.53),(-.5,10.45,19.14,3.2),
              (2.76,8.75,19.48,2.96),(6,9.34,19.83,3.1),(8.67,12.42,20.17,3.02))
    curl.paint("P",(abs(X-3)<.86)&(Y<12))
    tip = f.part("nozzle",(8.33,12.18,20),"curl")
    tip.tube("S",(8.33,12.18,20,3.05),(8.76,14.04,21.35,3.48))
    ring = np.hypot(X-8.76,Y-14.04)
    tip.add("y",(ring<4.05)&(Z>21)&(Z<23.75))
    tip.add("I",(ring<3.75)&(Z>=23)&(Z<25))
    tip.paint("e",(ring<2.14)&(Z>=22))
    tip.add(".", (ring<2.14)&(Z>=23))
    ball = f.part("clay",(8.76,14,24),"nozzle",True)
    ball.orb("p",8.76,14,24,3.83,3.83,3.83)
    ball.paint("L",Y>15)
    ball.orb("v",7.5,15.5,26.4,1.14,.94,.97)
    elephant_actions(f)
    return f


def elephant_actions(f):
    c = f.clip("idle",120,True)
    blink(c,41,2)
    for t,s in ((15,1),(46,-1),(75,1),(102,-1)):
        c.key(t,body=rise(.63*s),head=bend(-3*s,4*s,-2*s),
              ear_l=bend(-6*s,-13*s,6*s),ear_r=bend(-5*s,12*s,-6*s),tail=bend(-8,0,-24*s))
        c.key(t+6,trunk=bend(4*s,-6*s,8*s),curl=bend(-4*s,0,6*s),nozzle=bend(-8*s,-5*s))
    c = f.clip("walk",52,True,14)
    for j,name in enumerate(("front_l","rear_l","front_r","rear_r")):
        offset = (0,26,26,0)[j]
        for t in range(53):
            phase = (t+offset)%52
            if 0<phase<26:
                continue
            a = np.pi*(phase-26)/26
            step = rise(3.25*max(0,np.sin(a)), x=-3.5*np.cos(a))
            c.key(t,"linear",**{name:step})
    for t,s in ((0,1),(26,-1)):
        c.key(t,body=pose((0,-3*s,0),(0,-.45,0)),head=bend(3,0,0),tail=bend(0,0,26*s))
        c.key(t+8,ear_l=bend(0,14*s,-3*s),ear_r=bend(0,14*s,3*s),curl=bend(4*s,0,9*s))
        c.key(t+13,body=pose((2,1.5*s,3*s),(.85*s,.8,0)),head=bend(-6,5*s,2*s),
              trunk=bend(-5,-7*s,9*s),nozzle=bend(-6,3*s))
        c.key(t+21,ear_l=bend(-4,-11*s,4*s),ear_r=bend(-4,-11*s,-4*s))
    c = f.clip("spawn",66)
    shut = size((1,.14,1))
    c.key(0,body=pose(p=(0,-5,0),s=(1,.9,1)),head=bend(9),trunk=bend(-13),curl=bend(-11,0,18),
          ear_l=bend(5,31,26),ear_r=bend(5,-31,-26),eye_l=shut,eye_r=shut,**kneel(.62))
    c.key(13,body=pose(p=(0,-3,0),s=1),head=bend(-5,10,4),eye_l=size(1),eye_r=size(1),**kneel(.73))
    c.key(27,"out",body=rise(1.8),head=bend(-11,0,0),trunk=bend(-16,-4,22),curl=bend(-4,0,13),
          ear_l=bend(-4,-18,-7),ear_r=bend(-4,18,7),**kneel(1))
    c.key(36,"in",body=rise(-.87),head=bend(6,-7,-5),ear_l=bend(6,13,11),ear_r=bend(6,-13,-11))
    c.key(45,trunk=bend(4,-3,-9),curl=bend(3,0,-5),nozzle=bend(16))
    c.key(50,head=bend(-5,-2,0),body=rise(.67))
    c = f.clip("clay_ball",66,release=33)
    c.key(11,body=rise(-.9,-1.2),head=bend(6,-9,-4),ear_l=bend(7,23,12),ear_r=bend(7,-23,-12),
          trunk=bend(3,8,-13),curl=bend(-6,0,-3),nozzle=bend(-3))
    c.key(12,clay=size(0))
    c.key(22,body=rise(-1.23,-2.15),head=bend(3,-15,-5),trunk=bend(-4,12,-17),
          curl=bend(-13,5,5),clay=pose(p=(0,0,1.75),s=1))
    c.key(27,"in",head=bend(0,-8,0),trunk=bend(-5,11,-7),curl=bend(-8,0,4))
    c.key(33,"out",body=rise(.81,1.27),head=bend(-5,5,4),ear_l=bend(1,-24,-9),ear_r=bend(1,24,9),
          trunk=bend(-14,3,23),curl=bend(-16,0,19),nozzle=bend(3,-1,-9),
          clay=pose(p=(0,0,4),s=1),tail=bend(21,0,-32))
    c.key(34,"step",clay=size(0))
    c.key(38,head=bend(-8,3,5),trunk=bend(-15,0,29),curl=bend(-21,-7,23))
    c.key(47,body=rise(-.94),head=bend(7,0,-2),trunk=bend(4,-7,-9),curl=bend(-6,0,-2),
          ear_l=bend(7,8,11),ear_r=bend(7,-8,-11))
    c.key(55,head=bend(-2),trunk=bend(-4,0,5))
    blink(c,41)
    c = f.clip("potter_stamp",78,release=40)
    c.key(10,body=rise(-1.9,-1.5),head=bend(5),ear_l=bend(2,11,10),ear_r=bend(2,-11,-10))
    c.key(16,front_l=rise(1),front_r=rise(1))
    c.key(24,body=pose((-15,0,-3),(0,2,-1.7)),head=bend(-6,0,-1),
          front_l=pose((-26,0,-5),(0,8.7,0)),front_r=pose((-22,0,5),(0,7.8,0)),
          ear_l=bend(16,-8,9),ear_r=bend(16,8,-9),trunk=bend(5,0,12),curl=bend(-5,0,18))
    c.key(33,body=pose((-18,0,0),(0,3.6,-2.4)),head=bend(5),
          front_l=pose((-33,0,-4),(0,11,-1)),front_r=pose((-33,0,4),(0,11,-1)),tail=bend(-34))
    c.key(40,"in",body=pose((4,0,0),(0,-1.77,1.3)),head=bend(6),trunk=bend(-12,0,16),
          ear_l=bend(-8,-24,-10),ear_r=bend(-8,24,10),front_l=rise(),front_r=rise(),
          dust_l=size(0),dust_r=size(0))
    c.key(40,front_l=bend(),front_r=bend())
    c.key(44,"out",body=pose((4,0,0),(0,-2,1.6)),head=bend(8,0,3),
          dust_l=size(1),dust_r=size(1))
    c.key(50,dust_l=pose(p=(-5,.75,1.6),s=0),dust_r=pose(p=(5,.75,1.6),s=0),
          body=pose((-2,0,-1),(0,1.2,0)),head=bend(-5))
    c.key(58,ear_l=bend(12,23,13),ear_r=bend(12,-23,-13),trunk=bend(6,0,-12),curl=bend(4,0,2))
    c.key(67,body=rise(-.47),head=bend(3))
    blink(c,38,3)
    c = f.clip("rage",81)
    c.key(14,body=rise(-1.8),head=bend(7,0,4),ear_l=bend(2,35,12),ear_r=bend(2,-35,-12),
          trunk=bend(5,0,-16),eye_l=shut,eye_r=shut)
    c.key(23,"out",body=rise(1.8),head=bend(-12,-4,2),eye_l=size(1.18),eye_r=size(1.18),
          trunk=bend(-26,0,32),curl=bend(-18,0,9),nozzle=bend(-21))
    for t,s in ((24,1),(33,-1),(42,1),(51,-1),(60,1)):
        c.key(t,head=bend(-9,7*s,3*s),ear_l=bend(-14*s,-29*s,-13*s),
              ear_r=bend(-14*s,29*s,13*s),tail=bend(-25,0,30*s))
        c.key(t+2,trunk=bend(-14,5*s,29+7*s),curl=bend(-16,6*s,9*s))
    c.key(67,body=rise(-1.3),head=bend(4),trunk=bend(6,-2,-9))
    c = f.clip("hurt",29)
    c.key(5,"out",body=rise(-1.92,-1),head=bend(-9,-13,8),ear_l=bend(4,-21,-16),ear_r=bend(4,21,16),
          trunk=bend(-15,-12,-12),curl=bend(-8,-6,-8))
    c.key(15,body=rise(.78,.42),head=bend(4,4,-4),ear_l=bend(0,10,9),ear_r=bend(0,-10,-9))
    blink(c,1,3)
    c = f.clip("down",79)
    c.key(12,body=rise(-1.8),head=bend(4,11,-6),ear_l=bend(-12),ear_r=bend(-7))
    c.key(23,body=rise(.32),head=bend(-4,-8,3),trunk=bend(-9,4,4))
    c.key(32,"in",body=rise(-4),head=bend(5,0,-5),trunk=bend(-11,0,5),
          ear_l=bend(0,0,25),ear_r=bend(0,0,-25),eye_l=shut,eye_r=shut,**kneel(.61))
    c.key(44,body=pose(p=(0,-3.1,0),s=1),head=bend(-4,7,4),curl=bend(-1,0,4),**kneel(.73))
    c.key(62,body=pose(p=(0,-6,0),s=(1,.79,1)),head=bend(4,0,4),ear_l=bend(13,15,27),ear_r=bend(13,-15,-27),
          trunk=bend(-9,-3,5),curl=bend(3,0,-4),nozzle=bend(21),tail=bend(-11,0,26),**kneel(.52))
    c.key(79,body=rise(-6.3),head=bend(4,0,5),nozzle=bend(24))


def kneel(k):
    return {name:pose(p=(0,12*(k-1),0),s=(1.05,k,1.05))
            for name in ("front_l","front_r","rear_l","rear_r")}


def finch():
    f = Figure("spoon_finch", "A hollow porcelain spoon, a finch and a spring-loaded handle.")
    # The concave bowl catches a cool blue shadow inside the gilded lip.
    body = f.part("body",(0,13,0))
    bowl = (X/7.46)**2+((Y-12)/8.8)**2
    body.add("S",(bowl+((Z-1.7)/6.86)**2<1)&(Z<4.14))
    body.paint("P",Z<-.84)
    body.paint("h",Z<-2.17)
    body.paint("y",Z>2.45)
    body.add(".", (X/5.57)**2+((Y-11.7)/6.88)**2+((Z-4.7)/3.17)**2<1)
    body.paint("I",(Z>=0)&(bowl<.61))
    body.paint("w",(Z>=0)&(bowl<.32))
    body.tube("h",(-2.3,9,2.6,1),(-.4,8.1,2.4,1),(1.3,9,2.3,1.3))
    head = f.part("head",(0,17,2),"body")
    head.orb("w",0,20.16,2,7.37,6.8,6.46)
    head.paint("S",Y<22)
    head.paint("I",Y>23)
    head.paint("P",Y>24)
    head.paint("w",(Z>2)&(A<2.16))
    tuft = f.part("tuft",(0,25.4,1.8),"head")
    tuft.tube("h",(.45,25,2,1.96),(2,28,.54,1.6),(4,28,-.75,1.26))
    tuft.tube("0",(-.47,25,2.2,1.39),(-1,27.15,1.82,1.13),(-1.5,28.6,1.1,1.14))
    head.tube("y",(0,19,7.94,1.86),(0,18.4,11.5,1))
    bill = f.part("bill",(0,18,7.64),"head")
    bill.tube("H",(0,17.6,7.45,1.54),(0,17.75,10.42,1.09))
    for s,k in SIDES:
        eye = f.part("eye_"+k,(s*4,21,7.17),"head")
        eye.orb("j",s*4,21,7.17,1.74,2.35,1.64)
        eye.orb("w",s*4-.5,21.5,8.5,.47,.5,.5)
        head.orb("M",s*5.48,18.8,5.78,1.37,.94,.97)
        foot = f.part("foot_"+k,(s*2.96,5.1,-.43),"body")
        foot.tube("H",(s*2.83,5.3,0,1.38),(s*3.22,2,1.55,1.32))
        foot.orb("0",s*3.34,1.4,2.75,1.91,1.24,2.1)
        wing = f.part("wing_"+k,(s*5.5,13.65,.53),"body")
        wing.orb("S",s*8.1,14.2,0,4.66,3.94,2.39)
        wing.tube("P",(s*8.37,15.72,0,2.52),(s*11.25,17.68,0,2.22),(s*13.22,19.14,.4,1.11))
        wing.tube("h",(s*9.46,13.69,.87,2.09),(s*11.97,14.69,1.22,2.01),(s*13.86,15.18,1.56,1.35))
        wing.tube("I",(s*8.4,11.6,1,1.87),(s*11.68,10.62,1.6,1.62))
        wing.orb("w",s*8.44,14.27,1.53,2.16,2.53,1.57)
        wing.orb("y",s*10.3,14.77,2.21,1.18,1.33,1.11)
    # The handle rises behind the left wing. The pinhole holds the seed.
    tail = f.part("handle",(-1,11,-2.74),"body")
    tail.tube("w",(-1,11,-2.74,2.86),(-5,16,-6.54,1.96),
              (-8,20,-9,1.55),(-11,24.7,-10.75,1.89))
    tail.paint("P",Z<-7)
    tail.tube("y",(-8.12,20,-8.08,1.08),(-11,24.7,-9.76,1.13))
    ring = np.hypot(X+12.45,Y-26.56)
    tail.add("S",(ring-2.5)**2+(Z+11.2)**2<1.47**2)
    tail.paint("0",(Y>25)&(ring<2.23))
    seed = f.part("seed",(-12.45,26.56,-11.2),"handle",True)
    seed.orb("F",-12.45,26.56,-11.2,2.96,3.57,3.03)
    seed.paint("H",Y>27.2)
    seed.orb("0",-13.41,28.3,-9.08,1.31,1.04,1.36)
    seed.tube("u",(-12,29,-11,1.03),(-10,30.64,-10.37,1.08))
    finch_actions(f)
    return f


def flutter(c, beat, flap, turn):
    for tick in range(0,c.end,beat):
        for i,k in ((0,-1),(1,1)):
            t = tick+i*beat//2
            if t>=c.end:
                continue
            c.key(t,wing_l=bend(k*6,-k*turn,-k*flap),wing_r=bend(k*6,k*turn,k*flap))


def finch_actions(f):
    c = f.clip("idle",108,True)
    flutter(c,18,24,18)
    for t,s in ((13,1),(40,-1),(67,1),(94,-1)):
        c.key(t,body=pose((-3*s,5*s,3*s),(0,2.2+.6*s,0)),
              head=bend(5*s,-11*s,7*s),handle=bend(-4*s,-4,7*s),
              foot_l=bend(14*s),foot_r=bend(-14*s))
        c.key(t+5,tuft=bend(18*s))
    c.key(52,bill=bend())
    c.key(56,bill=bend(26))
    c.key(63,bill=bend())
    blink(c,74)
    c = f.clip("walk",42,True,20)
    flutter(c,14,29,21)
    for t,s in ((0,1),(21,-1)):
        c.key(t,body=pose((8,6*s,-9),(0,2.12,0)),head=bend(-4,6*s,4),
              foot_l=bend(29*s),foot_r=bend(-29*s),handle=bend(-9,4*s,9))
        c.key(t+10,body=pose((4,0,-4),(0,3.23,0)),handle=bend(7,0,2),tuft=bend(-21))
    c = f.clip("tea_seed",50,release=25)
    c.key(5,seed=size(0))
    c.key(12,body=pose((-8,-9,-16),(1,2.24,0)),head=bend(-6,7,13),
          wing_l=bend(0,5,14),wing_r=bend(0,-5,32),handle=bend(-22,0,10),seed=size(1),
          foot_l=bend(25),foot_r=bend(-36))
    c.key(18,body=pose((-10,-15,-19),(1,2.4,-1)),head=bend(-4,17,11),
          wing_l=bend(21,-8,38),wing_r=bend(19,4,-44),handle=bend(-29,-3,14))
    c.key(22,"in",handle=bend(8,0,7),body=pose((0,2,-9),(0,2.7,0)),head=bend(1,13,7))
    c.key(25,"out",body=pose((8,12,6),(0,1.71,1.34)),head=bend(7,6,-5),handle=bend(37,-9,3),
          seed=pose(p=(0,.88,1.79),s=1),bill=bend(22),tuft=bend(-28))
    c.key(26,"step",seed=size(0))
    c.key(28,handle=bend(52,-6,2),wing_l=bend(-7,-26,-24),wing_r=bend(-7,26,24))
    c.key(33,body=pose((4,10,9),(0,1.63,.65)),head=bend(-2,-11,-8),tuft=bend(24))
    c.key(38,handle=bend(-9,6,2),wing_l=bend(4,9,29),wing_r=bend(4,-9,-29))
    c.key(43,body=rise(1.75),head=bend(-4),handle=bend(3),bill=bend())
    blink(c,23)
    c = f.clip("hurt",25)
    c.key(4,"out",body=pose((-9,-7,22),(0,1.45,-.6)),head=bend(-7,8,11),
          wing_l=bend(10,-9,32),wing_r=bend(7,11,32),handle=bend(-21,-11,18),bill=bend(18))
    c.key(12,body=pose((4,4,-8),(0,.88,0)),head=bend(5),wing_l=bend(-11,6,-26),
          wing_r=bend(-11,-6,19),handle=bend(19,0,-8))
    c.key(18,body=rise(1.22),wing_l=bend(6,-4,15),wing_r=bend(6,4,-15))
    blink(c,0,4)
    c = f.clip("down",51)
    c.key(8,body=pose((-11,-8,14),(0,2.3,0)),head=bend(-13),wing_l=bend(0,11,-40),
          wing_r=bend(0,-11,40),bill=bend(16),handle=bend(-18,0,-6))
    c.key(17,body=pose((0,12,-7),(0,1.77,0)),wing_l=bend(0,-14,29),wing_r=bend(0,14,-29))
    c.key(26,"in",body=pose((4,0,0),(0,-2.37,0)),head=bend(23,0,-15),
          eye_l=size((1,.12,1)),eye_r=size((1,.12,1)),foot_l=rise(2.8),foot_r=rise(2.8),
          handle=bend(-48,0,33),tuft=bend(35))
    c.key(34,body=rise(-1.1),head=bend(11,-8,-9),wing_l=bend(4,6,49),wing_r=bend(4,-6,-49))
    c.key(50,body=rise(-2.4),head=bend(23,-13,-22),handle=bend(-32,3,39),bill=bend())


if __name__ == "__main__":
    output = Path(sys.argv[1]) if len(sys.argv)>1 else Path(ASSETS)
    (output/"anim").mkdir(parents=True,exist_ok=True)
    for make in (jar,elephant,finch):
        make().save(output)
