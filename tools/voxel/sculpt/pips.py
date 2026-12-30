"""Suit soldiers for the card table. Local +Z is the readable face.

The client keeps pip_1 through pip_N. For an ace, hide all ten, unhide
pip_ace with a unit scale, then draw the whole figure at 1.5 times its size.
The hit pips are independent parts. No motion track overrides their scales.
"""
from math import pi
from pathlib import Path
import sys

import numpy as np

from forest import ASSETS, SIDES, A, X, Y, Z, Figure, Motion, pose, bend, rise, size
from typeset import gait


def plate(part, profile, ink, bevel, back, depth=5):
    """A rounded fillet on a thick, slightly convex enamel surface."""
    relief = np.minimum(depth, 2.34+profile*.91)
    part.add(ink, (profile>=0)&(abs(Z)<relief))
    part.paint(bevel, profile<1.9)
    part.paint(back, Z<-.9)


def stud(part, x, y, z, ace=False):
    r = 5.22 if ace else 2.14
    disk = (X-x)**2 + (Y-y)**2
    part.add("j",(disk<=(r+.18)**2)&(abs(Z-z+.6)<1.41))
    if ace:
        part.add("z",(disk<=r*r)&(abs(Z-z-.33)<1.92))
        part.add("0",(disk<=(r-.68)**2)&(abs(Z-z-1.53)<1.37))
        part.orb("X",x,y,z+2.61,3.77,3.77,1.93)
        part.paint("W", (Z>z+3.1)&(X<x-.5)&(Y>y+.55))
    else:
        part.add("j",(disk<5.7)&(abs(Z-z-.91)<1.02))
        part.add("X",(disk<3.96)&(abs(Z-z-1.87)<1.29))


def pips(f, y, z=5):
    # Counts two, four, six, eight and ten each have bilateral symmetry.
    xy = [(-3,0),(3,0),(0,5),(0,-5),(-5,5),(5,5),(-5,-5),(5,-5),(-8,0),(8,0)]
    for i,(x,dy) in enumerate(xy,1):
        p = f.part("pip_"+str(i),(x,y+dy,z),"body")
        stud(p,x,y+dy,z)
    ace = f.part("pip_ace",(0,y,z),"body",True)
    stud(ace,0,y,z,True)


def eyes(f, x, y, z, parent="body", prefix="", small=False):
    for s,k in SIDES:
        a = x+s*(2.14 if small else 2.87)
        p = f.part(prefix+"eye_"+k,(a,y,z),parent)
        if small:
            p.orb("w",a,y,z,2.19,2.68,1.94)
            p.orb("j",a+.32,y-.22,z+1.47,1.32,1.78,1.36)
        else:
            p.orb("w",a,y,z,2.94,3.49,2.42)
            p.orb("j",a+.39,y-.18,z+1.72,1.91,2.48,1.64)
            p.orb("w",a-.36,y+1.18,z+2.83,1.04,1.13,.97)


def lids(height,prefix=""):
    return {prefix+"eye_"+k:size((1,height,1)) for _,k in SIDES}


def blink(c,t,prefix=""):
    for tick,h in ((t,1),(t+3,.11),(t+6,1)):
        c.key(tick,**lids(h,prefix))


def legs(f, gap, ink, trim, reach=8):
    for s,k in SIDES:
        x = gap*s
        foot = f.part("foot_"+k,(x,3,0))
        foot.tube(ink,(x,3,0,2.35),(x*.53,reach,0,2.23))
        foot.orb(ink,x,2.37,1,3.55,2.41,4.4,3)
        foot.paint(trim,(Y>1)&(Z>2))
        foot.paint("j",Y<1)


def mittens(f, joint, hand, ink, trim):
    for s,k in SIDES:
        x,y = joint
        u,v = hand
        limb = f.part("arm_"+k,(s*x,y,0),"body")
        limb.tube(ink,(s*x,y,0,2.24),(s*u,v+1,1,2.03))
        limb.orb(trim,s*u,v,1.45,2.98,3.23,3.08)
        limb.orb(trim,s*(u-2),v+1.04,3,1.37,1.66,1.59)


def steps(f, length, stride, lift, swing, tilt):
    c = f.clip("walk",length,True,stride)
    gait(c,stride,lift)
    for j,a in enumerate((0,1,0,-1)):
        c.key(j*length//4,body=pose((0,5*a,tilt*a),(0,abs(a)*.58,0)),
              arm_l=bend(-swing*a,0,4*a),arm_r=bend(swing*a,0,4*a))
    return c


def stagger(f):
    c = f.clip("hurt",21)
    c.key(4,"out",body=pose((6,-9,8),(-.37,0,0),(1.08,.89,.87)),
          arm_l=bend(-16,3,-33),arm_r=bend(-37,0,48))
    c.key(11,body=pose((-4,5,-3),(0,.6,0),(.98,1.04,1)),arm_l=bend(16),arm_r=bend(13))
    return c


def fall(f):
    c = f.clip("down",38)
    c.key(8,"out",body=pose((-5,6,1),(0,.92,0),(1,1.04,1)),
          arm_l=bend(-28,0,-46),arm_r=bend(-28,0,46),**lids(.1))
    c.key(18,"in",root=size((1.14,.3,1)),body=rise(),arm_l=bend(),arm_r=bend())
    c.key(23,"out",root=size((1,.41,1)))
    c.key(29,root=size((1,.27,1)))
    c.key(38,"in",root=size(0))


def spade():
    f = Figure("suit_spade","A shovel helm with two flared lobes. Hold burrow at 24 and surface after 30.",.79)
    body = f.part("body",(0,9,0))
    edge = np.interp(A,[0,2,8,13,16.6,17],[46,42,34.7,29.5,24.5,22])
    base = 10.18-np.hypot(A-7.1,np.minimum(Y-21.6,0))
    stem = np.minimum(np.minimum(Y-5.5,21-Y),np.interp(Y,[5.5,11,17],[9.4,4.6,4.1])-A)
    silhouette = np.maximum(stem,np.minimum(base,(edge-Y)*.67))
    plate(body,silhouette,"m","i","n")
    body.paint("T", (Y>34)&(X<0)&(Z>0))
    body.paint("J", (Y>34)&(X>0)&(Z>0))
    body.paint("S", (Y>39)&(A<1.5)&(Z>0))
    body.paint("0",(Y>33)&(Y<35)&(Z>1))
    body.orb("j",0,30.7,4,6.34,3.84,2.14)
    eyes(f,0,30.58,5.57)
    pips(f,20)
    legs(f,4.95,"e","i")
    for s,k in SIDES:
        arm = f.part("arm_"+k,(s*13,19,0),"body")
        arm.tube("e",(s*13,19,0,2.4),(s*18,15,1,2.4))
        arm.orb("i",s*18,14.5,1.7,2.96,3.14,3.22,2.64)
        arm.paint("L",(Y>15)&(Y<17))
        arm.tube("T",(s*18,13,1.82,2.8),(s*19,9.4,2.2,1.02))
    earth = f.part("earth",(0,11,3),hidden=True)
    earth.orb("E",0,11,3,5.72,3.53,4,2.94)
    earth.paint("F",Y>11.37)
    earth.paint("2",Y>13)
    c = f.clip("idle",84,True)
    c.key(16,arm_r=bend(-12,0,29),body=bend(-4,6,2))
    c.key(23,"in",arm_r=bend(3,0,-15),body=pose((0,3,0),(0,-.95,0),(1,.94,1)))
    c.key(30,arm_r=bend(),body=pose((0,0,0),(0,.35,0),1))
    c.key(57,arm_l=bend(-23,0,-18),body=bend(0,-7,-2))
    blink(c,41)
    steps(f,28,8,2.8,25,3)
    c = f.clip("spade_thrust",40,release=20)
    c.key(10,body=pose((-3,-6,13),(0,-.5,0),(1,.87,1)),arm_l=bend(-14,0,-31),arm_r=bend(-17,0,19))
    c.key(15,body=pose((-4,-5,14),(0,-.61,0),(1,.89,1)),arm_r=bend(-18,0,49))
    c.key(20,"in",body=pose((3,5,-40),(1,1.53,0),(.94,1.08,1)),
          arm_l=bend(8,0,-38),arm_r=bend(-5,0,119))
    c.key(23,"out",body=pose((4,5,-35),(1,1.3,0),(.97,1.02,1)))
    c.key(31,body=pose((0,0,4),(0,.36,0),1),arm_r=bend(-8,0,14))
    c = f.clip("spade_burrow",52,release=24)
    c.key(7,root=pose((0,0,0),(0,0,0)),body=size((1.07,.87,1)),arm_l=bend(0,0,-29),arm_r=bend(0,0,29))
    c.key(11,"in",root=pose((0,0,42),(12,8,0)),body=size(1))
    c.key(14,"linear",root=pose((0,0,84),(18,19,0)))
    c.key(17,"linear",root=pose((0,0,141),(11.3,31.5,0)))
    c.key(19,"linear",root=pose((0,0,180),(0,32,0)),arm_l=bend(),arm_r=bend())
    c.key(24,"in",root=pose((0,0,180),(0,-2,0),1))
    c.key(25,"step",root=pose((0,0,0),(0,-40,0),0))
    c.key(30,"step",root=pose((0,0,0),(0,-40,0),1))
    c.key(40,"out",root=rise(4),arm_l=bend(-6,0,-43),arm_r=bend(-6,0,43))
    c.key(45,"in",root=rise(),body=size((1.05,.91,1)))
    c = f.clip("spade_fill",46,release=26)
    c.key(9,body=pose((8,-9,6),(0,-1,0),(1.11,.78,1)),arm_l=bend(-32,0,42),arm_r=bend(-32,0,-42))
    c.key(12,earth=pose(p=(0,-8,3),s=.28))
    c.key(19,earth=pose(p=(0,-2,5),s=1),arm_l=bend(-51,0,32),arm_r=bend(-51,0,-32))
    c.key(26,"in",body=pose((-7,8,-4),(0,1,0),(.95,1.05,1)),
          arm_l=bend(-47,0,-44),arm_r=bend(-35,0,101),earth=pose((0,0,-18),(18,10,6),1))
    c.key(27,"step",earth=size(0))
    c.key(34,body=bend(0,0,3),arm_l=bend(),arm_r=bend(0,0,18))
    blink(stagger(f),1)
    fall(f)
    return f


def heart():
    f = Figure("suit_heart","A rose heart with two white gloves. A saved pip blooms above the cleft.",.8)
    body = f.part("body",(0,8,0))
    arch = 9.48-np.hypot(A-8.25,np.maximum(Y-29.5,0))
    arch = np.maximum(arch,np.minimum(6-A,31-Y))
    point = np.interp(Y,[4,12,19,25,29],[.5,8.13,14,17.1,17.75])-A
    field = np.minimum(arch,np.minimum(Y-4,point*.85))
    plate(body,field,"M","t","r")
    body.paint("r",(Z<0)&(Y<29))
    body.paint("t",(A>10.8)&(Y>33.5)&(Z>0))
    eyes(f,0,28.7,5.61)
    pips(f,18)
    legs(f,4.54,"r","t",9.6)
    mittens(f,(11,22),(17.45,16.47),"r","w")
    cross = f.part("mend",(0,41,1),hidden=True)
    cross.orb("~",0,41,1,6.76,2.18,2.12,5)
    cross.orb("~",0,41,1,2.18,6.76,2.12,5)
    cross.paint("Q",Z>1)
    cross.orb("X",0,41,3.5,1.91,1.94,1.16)
    gift = f.part("gift",(0,0,0),hidden=True)
    for s,_ in SIDES:
        gift.orb("M",s*2.51,1.5,0,3.06,3.01,2.63)
        gift.tube("M",(s*2.5,.4,0,2.8),(0,-4,0,1.1))
    gift.paint("t",(Z>1.75)&(Y>1.1))
    c = f.clip("idle",88,True)
    c.key(14,body=pose((-2,0,3),(0,.38,0),(1.035,1.025,1)),arm_l=bend(-34,0,27),arm_r=bend(-34,0,-27))
    c.key(21,body=pose((0,0,3),(0,0,0),(.98,.98,1)),arm_l=bend(-51,0,42),arm_r=bend(-51,0,-42))
    c.key(29,body=pose((0,0,3),(0,.33,0),(1.05,1.06,1)),arm_l=bend(-47,0,30),arm_r=bend(-47,0,-30))
    c.key(39,body=pose((0,0,0),(0,0,0),1),arm_l=bend(),arm_r=bend())
    c.key(64,body=bend(0,-5,-3),arm_r=bend(-6,0,16))
    blink(c,58)
    steps(f,24,7,2.43,23,3)
    c = f.clip("heart_mend",47,release=26)
    c.key(9,body=pose((4,0,0),(0,-.34,0),(1.02,.93,1)),
          arm_l=bend(-54,0,27),arm_r=bend(-54,0,-27))
    c.key(12,mend=pose((0,0,-30),(0,-1,0),0))
    c.key(19,arm_l=bend(0,0,-84),arm_r=bend(0,0,84),mend=pose((0,0,6),(0,1.4,0),.58))
    c.key(26,"out",body=pose((-5,0,0),(0,.62,0),(.99,1.07,1)),
          arm_l=pose((-8,0,-82),s=1.25),arm_r=pose((-8,0,82),s=1.25),mend=pose((0,0,0),(0,9,0),1.19))
    c.key(32,mend=pose((0,0,6),(0,12,0),.9))
    c.key(38,mend=pose((0,0,-8),(0,16,0),0),arm_l=bend(-7,0,-16),arm_r=bend(-7,0,16))
    c = f.clip("heart_toss",41,release=21)
    c.key(7,body=pose((0,6,4),(0,-.25,0),(1.03,.94,1)),arm_r=bend(-22,0,32),gift=pose(p=(19,21,5),s=0))
    c.key(14,body=bend(-5,-10,8),arm_l=bend(-7,0,-38),arm_r=pose((-10,-15,84),s=1.3),
          gift=pose((0,0,9),(15,34,5),.95))
    c.key(21,"in",body=pose((5,8,-7),(0,.38,0),1),arm_l=bend(0,0,13),arm_r=bend(-21,0,64),
          gift=pose((0,0,-16),(26,26,6),1.07))
    c.key(22,"step",gift=size(0))
    c.key(27,"out",body=bend(4,2,-4),arm_r=bend(-2,0,12))
    blink(stagger(f),1)
    fall(f)
    return f


def diamond():
    f = Figure("suit_diamond","A cut orange diamond. Side facets deflect shots, the narrow crown stays exposed.",.85)
    body = f.part("body",(0,9,0))
    edge = 17.35-A-abs(Y-25)*.784
    face = 4.77+np.maximum(0,1.25-.11*A-.082*abs(Y-25))
    body.add("H",(edge>=0)&(abs(Z)<=np.minimum(face,1.86+edge*.8)))
    body.paint("b",Z<0)
    body.paint("!",(Z>0)&(X>=0)&(Y>25))
    body.paint("c",(Z>0)&(X<0)&(Y>25))
    body.paint("a",(Z>0)&(X>=0)&(Y<=25)&(edge<4.3))
    body.paint("L",(Z>0)&(X<0)&(edge<4.3))
    body.paint("v",(Z>0)&(edge<1.53)&(Y>25))
    body.paint("0",(Z>0)&(edge<1.53)&(Y<=25))
    eyes(f,0,32,6.16)
    pips(f,21,6)
    legs(f,4.77,"a","L",10.5)
    for s,k in SIDES:
        arm = f.part("arm_"+k,(s*12,24,0),"body")
        arm.tube("a",(s*12,23,0,2.13),(s*16,16,1,2.26))
        cut = 4.58-abs(X-s*16.2)-abs(Y-17)*.61
        arm.add("L",(cut>=0)&(abs(Z-1.7)<=np.minimum(3.3,cut+1.48)))
        arm.paint("b",(s*X<16)&(Z>=0))
        arm.paint("d",(s*X>16)&(Z>=0)&(Y>17))
        arm.paint("0",cut<1.32)
        flare = f.part("flare_"+k,(s*16,24,4),"body",True)
        flare.tube("W",(s*11,24,4,1.1),(s*16,24,4,1.78),(s*21,24,4,1))
        flare.tube("W",(s*16,16,4,1.1),(s*16,24,4,1.8),(s*16,32,4,1))
    c = f.clip("idle",101,True)
    c.key(23,body=bend(-2,9,2),arm_l=bend(0,0,11),arm_r=bend(0,0,21))
    c.key(35,body=bend(1,-7,-3),arm_l=bend(0,0,-22),arm_r=bend(0,0,-10))
    c.key(46,body=bend(),arm_l=bend(),arm_r=bend())
    c.key(73,body=bend(0,2,2))
    blink(c,56)
    steps(f,28,8,2.6,31,2)
    c = f.clip("diamond_dash",39,release=20)
    c.key(8,body=pose((-3,-11,7),(0,-.6,0),(1.04,.83,1)),root=rise(),
          arm_l=bend(0,0,-28),arm_r=bend(0,0,-16),foot_l=bend(),foot_r=bend())
    c.key(14,"out",root=rise(4),body=pose((0,-4,-12),(0,0,0),(.98,1.03,1)),
          arm_r=bend(0,0,40),foot_l=bend(-18,0,-12),foot_r=bend(-6,0,-9))
    c.key(20,"in",root=rise(6,x=3),body=pose((5,3,-24),(0,0,0),(.96,1.08,.97)),
          arm_l=bend(-8,0,-38),arm_r=bend(-8,0,84),flare_r=size(.72))
    c.key(24,root=rise(4,x=3),body=bend(4,0,-18),flare_r=size(0),foot_l=bend(),foot_r=bend())
    c.key(29,"in",root=rise(),body=pose((3,0,-3),(0,-.6,0),(1.06,.88,1)),arm_l=bend(),arm_r=bend())
    c = f.clip("diamond_glint",32,release=13)
    c.key(6,body=bend(-3,-12,7),arm_r=bend(0,0,51),arm_l=bend(0,0,11))
    c.key(9,flare_l=size(0),flare_r=size(0))
    c.key(13,"out",body=pose((0,4,-2),(0,-.23,0),(1.08,.98,1)),
          arm_r=bend(0,0,64),arm_l=bend(0,0,-14),flare_l=size(.31),flare_r=size(1.32))
    c.key(18,flare_l=size(0),flare_r=pose((0,0,-11),(4,6,0),.76))
    c.key(23,flare_l=size(0),flare_r=size(0),body=pose((0,-3,0),(0,.2,0),1))
    blink(stagger(f),1)
    fall(f)
    return f


class ThreeBlows(Motion):
    def __init__(self):
        super().__init__("club_swing",54,False,None,16)

    def encode(self, figure):
        for row in super().encode(figure):
            yield row
            if row.startswith("event release "):
                yield "event release 26"
                yield "event release 36"


def clover_head(f,key,x,y,joint):
    p = f.part(key,joint,"body")
    p.orb("u",x,y,0,9.06,9.01,3.65)
    p.paint("q", (Z<0)|(Y<y-3.2))
    p.paint("~", (Y>y+6.7)&(Z>0))
    eyes(f,x,y+(3.24 if x else 1.4),3.9,key,key+"_",True)


def club():
    f = Figure("suit_club","A three-headed club. The leaves strike left, right, then centre.",.81)
    body = f.part("body",(0,8,0))
    width = np.interp(Y,[5,10,13,17,21,25,29],[9.34,4.61,6.36,9.46,9,6,4])
    plate(body,np.minimum(width-A,np.minimum(Y-5,29-Y)),"q","u","o",4)
    clover_head(f,"crown",0,34.5,(0,28,0))
    clover_head(f,"west",-10,23,(-6,21,0))
    clover_head(f,"east",10,23,(6,21,0))
    pips(f,18,4)
    legs(f,4.82,"o","u")
    mittens(f,(10,18),(17.4,12.5),"q","~")

    c = f.clip("idle",105,True)
    for start,part,s in [(0,"east",1),(30,"west",-1),(62,"crown",1)]:
        c.key(start,**{part:bend()})
        c.key(start+10,**{part:bend(-5,s*12,s*13)})
        c.key(start+18,**{part:bend(5,-s*5,-s*6)})
        c.key(start+27,**{part:bend()})
        blink(c,start+12,part+"_")
    c.key(32,arm_l=bend(-17,0,-19))
    c.key(54,arm_l=bend(),arm_r=bend(-16,0,21))
    c.key(79,arm_r=bend())
    c = steps(f,32,8,2.33,24,3.4)
    for t,s in [(0,0),(8,1),(16,0),(24,-1)]:
        c.key(t,west=bend(0,-6*s,-13*s),east=bend(0,6*s,13*s),crown=bend(0,7*s,-9*s))
    c = ThreeBlows()
    f.clips.append(c)
    for t,h,s in [(16,"west",-1),(26,"east",1),(36,"crown",0)]:
        c.key(t-8,body=pose((-3,s*5,s*2),(0,.3,0),(.99,1.04,1)),
              **{h:pose((-4,s*8,s*9),(0,1,0),1)})
        c.key(t-4,arm_l=bend(-6,0,-26),arm_r=bend(-7,0,26),
              **{h:pose((-7,s*15,s*31),(2*s,2,-1),1.04)})
        c.key(t,"in",body=pose((7,-4*s,-6*s),(0,-.2,0),(1.04,.86 if s else .67,1)),
              arm_l=bend(9,0,6),arm_r=bend(7,0,-6),
              **{h:pose((26,-s*5,-s*36),(4*s,-2.4 if s else -1,7),1.21)})
        c.key(t+5,"out",**{h:pose((-4,0,s*4),(.5*s,.4,0),1)})
        blink(c,t-1,h+"_")
    c.key(42,body=pose((-4,6,1),(0,.33,0),(.98,1.05,1)))
    c = stagger(f)
    c.key(4,west=bend(0,5,18),east=bend(0,3,-22),crown=bend(-16,0,-24))
    for i,k in enumerate(("west","crown","east")):
        blink(c,1+i,k+"_")
    c = f.clip("down",36,release=18)
    c.key(8,body=pose((0,0,0),(0,-.47,0),(1.05,.79,1)))
    c.key(14,"out",body=size((1,1.07,1)),arm_l=bend(-14,0,-46),arm_r=bend(-14,0,46))
    c.key(18,body=rise(),root=size(1))
    for k,s in [("west",-1),("east",1),("crown",0)]:
        c.key(12,**{k:rise()})
        c.key(18,"out",**{k:pose((0,s*10,-s*23),(7*s,3 if s else 7,2),1)})
        c.key(24,**{k:pose((0,s*24,-s*61),(14*s,9 if s else 15,3),0)})
    c.key(25,"in",root=size((1,.52,1)))
    c.key(36,"in",root=size(0))
    return f


def leaf():
    f = Figure("club_leaf","One cloverlet, a hopping leaf with two mittens and a twisted stalk.",.51)
    body = f.part("body",(0,15,0))
    body.orb("u",0,15,0,10.2,10.41,6.5)
    body.paint("q",(Y<10)|(Z<0))
    body.paint("~",(Y>21)&(Z>0))
    body.tube("q",(-1,23,0,2.2),(2,27,-1,1.63),(6,28,-1,1.25))
    eyes(f,0,16.3,6.35)
    body.tube("o",(-2.44,11.6,6,1.24),(0,10.6,6,1.21),(2.44,11.6,6,1.24))
    legs(f,4.15,"o","u")
    mittens(f,(8.62,15),(11.8,11.85),"q","~")
    c = f.clip("idle",76,True)
    c.key(11,body=pose((0,4,6),(0,-1,0),(1.05,.91,1)),root=rise())
    c.key(19,"out",root=rise(1.82),body=pose((0,-5,-4),(0,0,0),(.97,1.05,1)),
          arm_l=bend(0,0,-44),arm_r=bend(0,0,44))
    c.key(28,"in",root=rise(),body=size((1.1,.89,1)),arm_l=bend(),arm_r=bend())
    c.key(36,body=pose((0,0,0),(0,0,0),1))
    blink(c,53)
    steps(f,20,6,2.7,38,8)
    c = f.clip("leaf_spin",35,release=18)
    c.key(8,root=rise(),body=pose((0,-22,5),(0,-.66,0),(1.08,.83,1)),
          arm_l=bend(-4,0,-29),arm_r=bend(-4,0,29))
    c.key(12,"in",root=rise(2.41),body=pose((0,80,3),(0,0,0),1))
    c.key(15,"linear",body=bend(0,207,-3))
    c.key(18,"linear",root=rise(2.78,x=1.8),body=bend(0,342,-7),
          arm_l=bend(-6,0,-61),arm_r=bend(-6,0,61))
    c.key(21,"out",body=bend(0,391,-3))
    c.key(25,"in",root=rise(),body=pose((0,347,4),(0,-.34,0),(1.04,.89,1)))
    c.key(35,body=bend(0,360,0))
    blink(stagger(f),1)
    fall(f)
    return f


def counter():
    f = Figure("card_pip","A loose golden pip. Place its origin on the felt and drive roll by distance.",.21)
    body = f.part("body",(0,10,0))
    disk = X*X+(Y-10)**2
    # The outermost tangent cells keep all 24 roll samples above the felt.
    body.add("z",(disk<=90.5)&(abs(Z)<2.9))
    body.paint("L",(disk<86)|(Y>10))
    body.add("X",(disk<54)&(abs(Z)<4))
    body.paint("W",((X+3)**2+(Y-13)**2<6.4)&(abs(Z)>2))
    c = f.clip("idle",80,True)
    c.key(28,body=bend(0,11,0))
    c.key(54,body=bend(0,-9,0))
    c = f.clip("drop",30,release=14)
    c.key(0,body=bend(0,0,208),root=rise(9))
    c.key(4,"out",root=rise(10))
    c.key(14,"in",root=rise(),body=bend(0,0,90))
    c.key(19,"out",root=rise(2.4),body=bend(0,17,53))
    c.key(24,"in",root=rise(),body=bend(0,0,0))
    c.key(27,"out",root=rise(.45))
    c = f.clip("roll",24,True,20*pi)
    c.key(0,"linear",body=bend())
    c.key(24,"linear",body=bend(0,0,-360))
    return f


if __name__ == "__main__":
    output = Path(sys.argv[1]) if len(sys.argv)>1 else Path(ASSETS)
    (output/"anim").mkdir(parents=True,exist_ok=True)
    for make in (spade,heart,diamond,club,leaf,counter):
        make().save(output)
