"""Temple escort. Use +90 degrees on the cart, zero on the gate and +52 on the cast."""
import math
from pathlib import Path
import sys

import numpy as np
from forest import ASSETS, X, Y, Z, A, SIDES, Figure, pose, bend, rise, size, gait


def cart():
    f = Figure("cart", "Three bound powder kegs ride on a copper-trimmed oak carriage.")
    plank = f.part("chassis", (0, 10, 0))
    plank.orb("D", 0, 9, 0, 6.75, 2.4, 22.8, 6)
    plank.orb("F", 0, 11, 0, 7.45, 2.25, 23.9, 7)
    plank.paint("G", Y > 12)
    plank.paint("z", abs(Z) > 19)
    for v in [-1,1]:
        plank.tube("E", (-7,8,v*14,1.6), (7,8,v*14,1.6))
        plank.tube("z", (-7,9,v*21,1.8), (-7,16,v*21,1.8))
        plank.orb("y",-8,12,v*21,1.5,1.5,1.5)
    for i in range(3):
        k = (i-1)*13
        p = f.part("keg_"+str(i), (0,12,k), "chassis")
        p.orb("x", 0,21,k,4.8,9,6.25,4)
        p.paint("p", ((Z-k>1)&(Z-k<4))|((Z-k<-2)&(Z-k>-5)))
        p.orb("D", 0,29,k,4.5,1.55,5.7,3.8)
        for y in [16,26]:
            p.orb("e",0,y,k,5.3,1.78,6.5,5)
            p.orb("y",-5.2,y,k,1.4,1.3,1.3)
        if i==1:
            p.tube("D",(0,29,0,1.9),(0,33,1,1.7),(0,34,5,1.4))
            p.tube("y",(-4.6,22,-2,1.4),(-4.6,20,0,1.4),(-4.6,22,2,1.4))
            p.tube("y",(-4.6,22,0,1.35),(-4.6,18,0,1.35))
    wick=f.part("wick",(0,34,6),"keg_1")
    wick.orb("Y",0,34,6,2.7,2.75,2.7)
    wick.orb("X",-.8,34.8,6,2.1,2.25,2.15)
    wick.tube("W",(-1.5,35,6,1.4),(-1.5,38,7,1.05))
    wheels=[]
    for v,side in SIDES:
        for j,t in enumerate([-14,14]):
            n="wheel_"+side+str(j)
            wheels.append(n)
            q=f.part(n,(v*7,6,t))
            q.add("D",(abs(X-v*7)<2.1)&(np.hypot(Y-6,Z-t)<=6.13))
            q.paint("7",np.hypot(Y-6,Z-t)>4.7)
            q.paint("H",(abs(Y-6)<1.3)|(abs(Z-t)<1.3))
            q.orb("z",v*9,6,t,1.7,3.2,3.2)
            q.orb("G",v*10,6,t,1.35,2,2)
            q.paint("y",(Y>8)&(abs(Z-t)<1.4))
            q.paint("9",(Y<3)&(abs(Z-t)<1.4))
    c=f.clip("idle",68,True)
    for t,r in [(8,1.25),(17,.85),(23,1.34),(39,.93),(48,1.18),(60,.82)]:
        c.key(t,wick=pose((r*55-56,0,0),s=(1,r,1)))
    c=f.clip("roll",48,True,12*math.pi)
    for t in range(0,49,12):
        c.key(t,"linear",**{k:bend(360*t/48) for k in wheels})
        c.key(t+5 if t<48 else 48,chassis=rise(.55 if t<48 else 0),wick=bend(-28 if t<48 else 0))
        if t<48:
            c.key(t+10,chassis=rise(-.23),wick=bend(14))
    c=f.clip("hurt",25)
    c.key(4,"out",chassis=bend(-8),keg_0=bend(-6),keg_1=bend(9),wick=size(1.6))
    c.key(10,chassis=bend(4),keg_2=bend(8),wick=size(.63))
    c.key(17,chassis=bend(-2))
    c=f.clip("down",39,release=13)
    c.key(6,wick=size(1.85),chassis=rise(-1.1))
    c.key(12,wick=size(2.3),chassis=pose(p=(0,1.5,0),s=1),keg_1=size(1),keg_0=bend(),keg_2=bend())
    c.key(15,"out",wick=size(0),chassis=rise(3),keg_1=size(0))
    for i,sign in [(0,-1),(2,1)]:
        k="keg_"+str(i)
        c.key(13,**{k:pose(p=(0,0,0),s=1)})
        c.key(21,"out",**{k:pose((sign*57,0,0),(0,7,sign*6),.74)})
        c.key(32,"in",**{k:pose((sign*140,0,0),(0,-6,sign*12),0)})
    c.key(14,**{k:size(1) for k in wheels})
    c.key(26,chassis=pose((12,0,0),(0,-4,0),(.65,.5,.75)))
    c.key(35,chassis=size(0),**{k:size(0) for k in wheels})
    return f


def gate():
    f=Figure("gate","Two stone seals. Break the upper course, then the lower one.",scale=2)
    for h,tag in [(0,"base"),(30,"top")]:
        wall=f.part(tag,(0,h+2,0))
        wall.orb("7",0,h+15,0,7.4,15,3.85,7)
        for i in range(3):
            wall.orb("8",0,h+6+8.5*i,0,7.2,4.05,4.2,6)
        for s,side in SIDES:
            wall.tube("7",(6*s,h+3,3,1.8),(6*s,h+26,3,1.8))
            wall.tube("9",(6*s,h+8,3.7,1.48),(6*s,h+21,3.7,1.48))
        for y in [2,27.5]:
            wall.orb("9",0,h+y,0,8.5,2.15,5.7,6)
            wall.paint("7",(Y>h+y-2)&(Y<h+y-1))
            wall.orb("z",0,h+y,4.8,3.7,1.7,1.5,4)
        wall.tube("D",(0,h+4,4,1.35),(0,h+24,4,1.35))
        wall.orb("D",0,h+15,4,5.5,6.4,2.1,3)
        wall.orb("z",0,h+15,5,4.9,5.9,2.4,2.2)
        wall.orb("g",0,h+15,6.5,3.85,4.5,1.4)
        gem=f.part(tag+"_seal",(0,h+15,7),tag)
        gem.add("y",(A+abs(Y-h-15)*.72<=3.6)&(abs(Z-7.5)<1.6))
        gem.orb("H",0,h+16,8.2,1.85,2,1.15)
        gem.tube("D",(0,h+16,8.6,1.65),(0,h+12.5,8.6,1.03))
    for t,tag in [(30,"upper"),(0,"lower")]:
        for v,side in SIDES:
            piece=f.part(tag+"_"+side,(v*4,t+13,2),hidden=True)
            piece.orb("7",v*4,t+13,2,3.9,9 if v<0 else 11,3.75,4)
            piece.orb("8",v*4,t+(5 if v<0 else 21),2,5.6,3.4,4.1,4)
            piece.paint("8",Z>3)
            piece.paint("9",(Y>t+21)|(Y<t+5))
            piece.orb("z",v*4,t+14,5,2.75,3.2,1.3)
    c=f.clip("idle",96,True)
    c.key(26,top_seal=size(.8))
    c.key(48,top_seal=size(1.1),base_seal=size(.8))
    c.key(72,base_seal=size(1.1))
    for old,tag,move in [("top","upper","crack"),("base","lower","down")]:
        if old=="base":
            c=f.clip("damaged",70,True)
            c.key(0,top=size(0))
            c.key(28,base_seal=size(1.14))
            c.key(52,base_seal=size(.86))
        c=f.clip(move,38,release=10)
        if old=="base":
            c.key(0,top=size(0))
        c.key(4,**{old:bend(-3,1,3),old+"_seal":size(1.26)})
        c.key(9,**{old:bend(1,-2,-3),old+"_seal":size(.8)})
        c.key(11,"in",**{old:size(0)})
        c.key(38,**{old:size(0)})
        for v,side in SIDES:
            p=tag+"_"+side
            c.key(9,**{p:size(0)})
            c.key(11,**{p:size(1)})
            c.key(19+v*2,"out",**{p:pose((v*21,10,-47*v+16),(v*4,2-v*3,1),.88)})
            c.key(34+v*2,"in",**{p:pose((v*46,32,v*-108),(v*8,-10,1.7),0)})

    return f


def eyes(f,head,y,z,spread,r):
    for v,side in SIDES:
        x=v*spread
        e=f.part("eye_"+side,(x,y,z),head)
        e.orb("j",x,y,z,r,1.28*r,.82*r)
        e.orb("w",x-.53,y+.91,z+r*.57,.84,.91,.73)


def legs(f,spread,width,height,depth,color):
    feet=[]
    for v,side in SIDES:
        limb="foot_"+side
        foot=f.part(limb,(v*spread,height*1.5,0))
        foot.orb(color,v*spread,height,.45,width,height,depth,2.45)
        foot.paint("D",Y<1)
        feet.append((v,limb))
    return feet


def blink(c,t):
    for dt,h in [(0,1),(4,.16),(8,1)]:
        c.key(t+dt,eye_l=size((1,h,1)),eye_r=size((1,h,1)))


def mudling():
    f=Figure("mudling","Soft red earth, a curling crown and big wet mitts.")
    b=f.part("body",(0,6,0))
    b.orb("x",0,11,0,8.25,8.7,7.7,2.45)
    b.paint("E",Y<7)
    b.orb("F",-3,17,-.3,5.25,4.3,5)
    b.orb("H",3,17.6,-1,4.45,3.8,5.7)
    b.orb("G",-5.3,18.4,2,1.8,1.3,1.6)
    b.orb("D",0,8.45,7.45,1.6,1.25,1)
    for v,side in SIDES:
        b.orb("H",v*5.5,9.7,5.15,1.9,1.7,1.8)
        p=f.part("hand_"+side,(v*6.4,11,1),"body")
        p.tube("x",(v*6,11,1,2.4),(v*8,7,3,2.25))
        p.orb("H",v*8.4,7,3.45,2.65,3,3.3)
        p.orb("G",v*7.4,8.4,5.7,1.5,1.55,1.5)
    tip=f.part("curl",(2,18,-1),"body")
    tip.tube("H",(2,18,-1,4.6),(4.8,21.25,0,3.15),(5,24.5,1,1.7),(2.6,25,1.5,1.15))
    tip.paint("d",Y>23)
    eyes(f,"body",12,7.5,3.5,1.85)
    feet=legs(f,4,3.2,2.6,3.7,"x")
    hot=f.part("flare",(0,8,5),"body",True)
    hot.orb("Z",0,8,5,3,3.7,3.45)
    hot.orb("X",0,8,7.4,1.7,2,2)
    c=f.clip("idle",98,True)
    c.key(22,body=pose((2,-6,0),s=(1.05,.91,1.04)),curl=bend(-25))
    c.key(43,body=bend(-4,6,0),hand_l=bend(-48),curl=bend(23))
    c.key(67,hand_l=bend(-8),curl=bend(-12))
    blink(c,53)
    c=f.clip("walk",20,True,10)
    gait(c,feet,10,2)
    for i,k in enumerate([5,10,15]):
        c.key(k,body=rise(.8 if k!=10 else 0),hand_l=bend((-1)**i*28),
              hand_r=bend(-(-1)**i*28),curl=bend(16 if i%2==0 else -12))
    c=f.clip("push",39,release=19)
    c.key(8,body=bend(-10),hand_l=bend(-46,-31,21),hand_r=bend(-46,31,-21))
    c.key(15,body=pose((-13,0,0),(0,0,-1.6)),hand_l=bend(-68,-35),hand_r=bend(-68,35),curl=bend(-30))
    c.key(19,"in",body=pose((12,0,0),(0,.6,3)),hand_l=pose((-76,12,0),(0,0,3.5)),
          hand_r=pose((-76,-12,0),(0,0,3.5)),curl=bend(-46))
    c.key(23,"out",body=bend(9),hand_l=bend(-66),hand_r=bend(-66),curl=bend(28))
    c.key(31,body=bend(-5),hand_l=bend(10),hand_r=bend(10))
    c=f.clip("explode",43,release=30)
    c.key(9,body=size((1.15,.78,1.1)),hand_l=bend(25,10,-35),hand_r=bend(25,-10,35),flare=size(.8))
    c.key(10,root=rise())
    c.key(17,"out",root=rise(4,1),body=bend(12),hand_l=bend(-71,-35),hand_r=bend(-71,35),flare=size(.6))
    c.key(23,root=rise(2,4),hand_l=bend(-82,42),hand_r=bend(-82,-42),flare=size(1.5))
    c.key(29,"in",root=pose(p=(0,2,4),s=1),body=size(1.15),flare=size(2.35))
    c.key(32,"out",root=pose(p=(0,9,4),s=0))
    c.key(43,root=size(0))
    c=f.clip("hurt",23)
    c.key(5,"out",body=pose((-8,0,18),s=(1.14,.78,1)),curl=bend(30),hand_l=bend(-66))
    c.key(13,body=bend(-6,0,-4),curl=bend(-18))
    blink(c,1)
    c=f.clip("down",42)
    c.key(8,body=bend(-16),curl=bend(-24),hand_l=bend(-43),hand_r=bend(-43))
    c.key(18,"in",root=size((1.16,.26,1.19)),curl=bend(49))
    c.key(24,"out",root=size((1.1,.37,1.08)))
    c.key(31,root=size((1.15,.25,1.13)))
    c.key(42,root=size(0))
    return f

def slinger():
    f=Figure("slinger","Straw shade, leather sash and a forked bow for firing river stones.")
    body=f.part("body",(0,6,0))
    body.orb("g",0,9,0,6,6,5.6,2.6)
    body.paint("E",(Y>=6)&(Y<=9))
    body.paint("F",abs(Y-10-X*.65)<1.45)
    body.orb("y",0,8,5.4,1.65,1.5,1.25)
    head=f.part("head",(0,13,0),"body")
    head.orb("A",0,18,-.25,8.3,7.5,7.45,2.3)
    head.paint("B",(Y>15)&(Z>.6))
    head.orb("G",0,12,3,6.1,2.1,3.75,3)
    head.orb("E",-3,11,5.75,2.4,2.7,1.8)
    head.orb("U",0,16,7.1,1.5,.98,.85)
    eyes(f,"head",18.6,6.8,3.5,1.82)
    hat=f.part("hat",(0,22,-.6),"head")
    hat.orb("H",0,23,-.6,12.1,1.9,11.8)
    hat.add("G",(Y>=23)&(Y<=32)&(np.hypot(X,Z+.6)<(33-Y)*1.11))
    hat.paint("E",(Y>24)&(Y<26))
    hat.paint("z",Y>29)
    hat.tube("y",(0,30,-1,1.8),(0,33,-1,1.3))
    for k in range(8):
        a=k*math.pi/4
        hat.tube("L",(2*math.cos(a),31,2*math.sin(a)-.6,1.05),
                 (10*math.cos(a),24,10*math.sin(a)-.6,1.1))
    feet=legs(f,3.7,3,2.9,3.5,"F")
    hand=f.part("shooting_arm",(-5,12,2),"body")
    hand.tube("A",(-5,12,2,2.1),(-6,12,7,1.95))
    hand.orb("H",-6,12,7,2.25,2.5,2.6)
    hand.tube("y",(-6,9,6,1.5),(-6,15,8,1.6),(-9.5,19,9,1.24))
    hand.tube("y",(-6,15,8,1.65),(-2.5,19,10,1.3))
    hand.orb("L",-10,19,9,1.45,1.56,1.67)
    hand.orb("L",-2.5,19,10,1.45,1.56,1.67)
    band=f.part("elastic",(-6,19,9.4),"shooting_arm")
    band.tube("E",(-10,19,9,1.05),(-6,19,5,1.1),(-2,19,10,1.05))
    pellet=f.part("pellet",(-6,19,5),"shooting_arm")
    pellet.orb("8",-6,19,5,2.25,2.2,2.25)
    pellet.paint("9",Y>19)
    arm=f.part("drawing_arm",(5,11,1),"body")
    arm.tube("B",(5,11,1,2.3),(5,9,4,2.15))
    arm.orb("H",4,9,5,2.5,2.3,2.6)
    c=f.clip("idle",108,True)
    c.key(24,head=bend(-3,-18,-5),hat=bend(-8),shooting_arm=bend(15))
    c.key(51,head=bend(3,9,4),hat=bend(6),drawing_arm=bend(-50))
    c.key(76,head=bend(-6,3),hat=bend(-6),shooting_arm=bend(30))
    blink(c,60)
    c=f.clip("walk",24,True,12)
    gait(c,feet,12,2.25)
    for t in [6,12,18]:
        c.key(t,body=pose((0,5 if t==6 else -5 if t==18 else 0,0),(0,.92 if t!=12 else 0,0)),
              hat=bend(-5 if t!=12 else 6),drawing_arm=bend(23 if t==6 else -23 if t==18 else 0))
    c=f.clip("shoot",56,release=30)
    c.key(10,body=bend(-4,13),head=bend(3,-15),hat=bend(-10),shooting_arm=rise(0,2),
          drawing_arm=pose((-47,0,0),(-3,4,1)))
    c.key(22,body=bend(-7,15),head=bend(6,-18),hat=bend(-15),
          shooting_arm=pose((5,0,0),(0,-1,4)),drawing_arm=pose((-54,0,0),(-6,4,-2)),
          elastic=size((1,1,2.75)),pellet=pose(p=(0,0,-7.7),s=1))
    c.key(27,body=bend(-7,15),head=bend(4,-13),hat=bend(-16),shooting_arm=pose((5,0,0),(0,-1,4.5)),
          drawing_arm=pose((-60,0,0),(-6,4,-2.5)),elastic=size((1,1,3)),pellet=pose(p=(0,0,-8.8),s=1))
    c.key(30,"in",shooting_arm=pose((2,0,0),(0,-.5,4.6)),elastic=size((1,1,.4)),
          drawing_arm=pose((-70,0,0),(-3,4,-3)),pellet=pose(p=(0,0,4),s=1))
    c.key(32,"linear",pellet=pose(p=(0,0,9),s=.85))
    c.key(34,"linear",pellet=pose(p=(0,0,12),s=0),elastic=size((1,1,1.15)))
    c.key(37,"out",shooting_arm=bend(-12),head=bend(-4,8),hat=bend(14),body=bend(-9,-7),
          drawing_arm=bend(-36),elastic=size((1,1,.85)))
    c.key(45,hat=bend(-4),shooting_arm=bend(12),body=bend(2),pellet=pose(p=(0,0,0),s=0))
    c=f.clip("hurt",26)
    c.key(5,"out",body=bend(-18,-8,8),head=bend(22,4),hat=pose((-10,12,7),(0,3,-1)),
          shooting_arm=bend(30),drawing_arm=bend(-48))
    c.key(12,body=bend(6),head=bend(-3),hat=bend(13))
    c.key(20,hat=bend(-3))
    blink(c,2)
    c=f.clip("down",44)
    c.key(10,hat=pose((-19,10,15),(0,6,-2)),body=bend(-9),shooting_arm=bend(35))
    c.key(17,root=size((1,.71,1)),hat=bend(11))
    c.key(23,root=size((1,.57,1)),hat=bend(24),body=bend(12))
    c.key(32,root=size((1,.37,1)))
    c.key(44,root=size(0))
    for m in f.clips:
        m.key(0,shooting_arm=bend(22))
        if m.name!="down":
            m.key(m.end,shooting_arm=bend(22))
    return f


def beetle():
    f=Figure("beetle","A bright leaf cutter. Its split wing cases imitate a folded leaf.")
    body=f.part("body",(0,5,-2))
    body.orb("U",0,6,-2,7.16,4.5,8)
    for s,side in SIDES:
        shell=f.part("wing_"+side,(.8*s,9,-1),"body")
        shell.orb("B",3.1*s,8,-3.7,4.65,5.4,7.6,2.3)
        shell.paint("C",Y>10)
        shell.paint("A",(abs(Z+3-(Y-8)*.7)<1.2)&(Z<0))
        shell.tube("C",(s*4,10,-8,2.8),(s*2,11,-11,1.25))
    head=f.part("head",(0,7,3),"body")
    head.orb("C",0,7.5,6,7.15,5.65,5.2,2.3)
    head.paint("B",Y>11)
    head.orb("U",0,5,10.5,3,2,1.5)
    eyes(f,"head",8.25,10.45,3.25,1.58)
    for s,side in SIDES:
        feel=f.part("feel_"+side,(s*2.6,11,6),"head")
        feel.tube("U",(s*2.6,11,6,1.25),(s*5.1,15.6,6.8,1.18))
        feel.orb("X",s*5.3,16.25,7,1.75,1.8,1.8)
        jaw=f.part("jaw_"+side,(s*3.6,5.7,9.5),"head")
        jaw.tube("v",(s*4.2,5.4,9.3,2.5),(s*3.6,3.2,11.4,2.2),(s*.9,3.8,13.2,1.15))
        jaw.paint("G",Y<3)
    feet=[]
    for j,z in enumerate([-6,0,5]):
        for s,side in SIDES:
            limb="leg_"+side+str(j)
            q=f.part(limb,(s*5,4,z))
            q.tube("A",(s*5,4,z,1.7),(s*7,3,z,1.8),(s*7.5,1.5,z,1.55))
            q.paint("g",Y<2)
            feet.append((s,limb))
    c=f.clip("idle",80,True)
    c.key(17,head=bend(-8),feel_l=bend(30),feel_r=bend(-16),jaw_l=bend(0,-11),jaw_r=bend(0,11))
    c.key(31,head=bend(3),feel_l=bend(-25),feel_r=bend(32),jaw_l=bend(0,6),jaw_r=bend(0,-6))
    c.key(51,wing_l=bend(0,0,-23),wing_r=bend(0,0,23),head=bend(-4))
    c.key(62,wing_l=bend(0,0,2),wing_r=bend(0,0,-2))
    blink(c,48)
    c=f.clip("walk",16,True,9)
    gait(c,feet,9,1.6)
    for t in [4,8,12]:
        c.key(t,body=rise(.5 if t!=8 else 0),head=bend(-5 if t!=8 else 5),
              feel_l=bend(24 if t==4 else -18),feel_r=bend(-21 if t==4 else 19))
    c=f.clip("bite",38,release=18)
    c.key(10,body=rise(.4,-1),head=bend(-23),jaw_l=bend(-16,-68),jaw_r=bend(-16,68),
          wing_l=bend(0,0,-42),wing_r=bend(0,0,42))
    c.key(15,head=bend(-12),jaw_l=bend(0,-39),jaw_r=bend(0,39))
    c.key(18,"in",body=rise(.5,2.6),head=pose((7,0,0),(0,0,2)),jaw_l=bend(4,22),jaw_r=bend(4,-22),
          feel_l=bend(54),feel_r=bend(54),wing_l=bend(),wing_r=bend())
    c.key(24,"out",body=rise(.1,1),head=bend(-5),jaw_l=bend(0,-9),jaw_r=bend(0,9))
    c.key(28,head=bend(5),jaw_l=bend(0,6),jaw_r=bend(0,-6))
    c=f.clip("hurt",21)
    c.key(5,"out",body=bend(4,-11,-14),head=bend(11,-12,5),feel_l=bend(-41),feel_r=bend(-39))
    c.key(12,body=bend(-2,4,5),head=bend(-6))
    blink(c,1)
    c=f.clip("down",42)
    c.key(6,root=rise(1),wing_l=bend(0,0,-44),wing_r=bend(0,0,44))
    c.key(12,"out",root=pose((0,0,74),(7,11,0)))
    c.key(18,"linear",root=pose((0,0,151),(4,16,0)),wing_l=bend(),wing_r=bend(),feel_l=bend(42),feel_r=bend(42))
    c.key(22,"in",root=pose((0,0,180),(0,14,0),1))
    c.key(27,"out",root=pose((0,0,172),(1,15,0),1))
    c.key(31,root=pose((0,0,180),(0,14,0),1))
    c.key(42,root=pose((0,0,180),(0,0,0),0))
    return f


if __name__=="__main__":
    folder=Path(sys.argv[1]) if len(sys.argv)>1 else Path(ASSETS)
    (folder/"anim").mkdir(parents=True,exist_ok=True)
    for make in (cart,gate,mudling,slinger,beetle):
        make().save(folder)
