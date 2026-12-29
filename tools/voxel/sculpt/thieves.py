"""The crypt's two pickpockets, rolling guard and rooted trap. Face +Z throughout."""
from pathlib import Path
import math

import numpy as np

from forest import ASSETS, X, Y, Z, SIDES, Figure, pose, bend, rise, size


def eyes(f,x,y,z):
    for s,k in SIDES:
        a=x+2.6*s
        p=f.part("eye_"+k,(a,y,z),"letter")
        p.orb("w",a,y,z,2.55,3.35,2.02)
        p.orb("j",a+.28,y-.15,z+1.54,1.56,2.3,1.41)
        p.paint("S",(X<a+.18)&(Y>y+.55)&(Z>z+1.51))


def blink(c,t):
    for k,a in [(t,1),(t+3,.13),(t+6,1)]:
        c.key(k,eye_l=size((1,a,1)),eye_r=size((1,a,1)))


def shoes(f,places,ink,sole,tip=False):
    for x,side in zip(places,("l","r")):
        p=f.part("foot_"+side,(x,2,0))
        if tip:
            p.tube(ink,(x,4,-1,2.4),(x,2.2,2,2.17))
            p.tube(ink,(x,4,-1,2.1),(x,5.8,-1,1.65))
            p.orb(ink,x,2.3,2,2.8,2.3,2.45)
        else:
            p.orb(ink,x,2.7,1.5,3.55,2.75,4.3,2.52)
        p.paint(sole,Y<1.15)


def finish(f):
    c=f.clip("hurt",21)
    c.key(4,"out",letter=pose((5,-7,12),(0,-1,0),(1.11,.89,1)))
    c.key(11,letter=pose((-3,2,-6),(0,1,0),(.95,1.06,1)))
    blink(c,1)
    c=f.clip("down",40)
    c.key(5,letter=bend(-7,-6,-9))
    c.key(12,letter=bend(0,4,5),root=pose(p=(0,2,0),s=(.92,1.04,.94)))
    c.key(22,"in",letter=bend(),root=pose(p=(0,0,0),s=(1.12,.2,1.08)))
    c.key(27,"out",root=size((1.04,.32,1.03)))
    c.key(31,root=size((1,.22,1)))
    c.key(40,"in",root=size(0))


def quickstep(c,stride,tiptoe):
    # Ease only the airborne half. The planted foot cancels world displacement.
    period=c.end
    for offset,foot in [(0,"foot_l"),(period//2,"foot_r")]:
        for t in range(period+1):
            p=((t+offset)%period)/(period/2)
            if 0<p<1:
                continue
            a=(p-1)*math.pi
            x=-(stride/4)*math.cos(a)
            y=max(0,math.sin(a))*(3.4 if tiptoe else 2.5)
            c.key(t,"linear",**{foot:pose((y*5,0,0),(x,y,0))})
    for t in [period//4,3*period//4]:
        s=1 if t<period/2 else -1
        c.key(t,letter=pose((0,6*s,s*3),(s*.9,1.1 if tiptoe else .7,0)))
    c.key(period//2,letter=pose((0,0,0),(0,0,0)))


def thief(tiptoe):
    name="nymph" if tiptoe else "leprechaun"
    f=Figure(name,"The tiptoeing N lifts a star." if tiptoe else "The hurried L takes a bolt of stamina.")
    body=f.part("letter",(0,6,0))
    if tiptoe:
        body.tube("L",(-8.5,7,0,3.4),(-8.5,32,0,3.4),(8.5,7,0,3.4),(8.5,32,0,3.4))
        body.paint("x",Z<-1.3)
        body.paint("H",Y<11)
        body.paint("d",(X<-8)&(Y>28))
        eyes(f,0,19.5,3.4)
        shoes(f,(-8,8),"p","D",True)
    else:
        body.tube("y",(-6,25,0,3.8),(-6,7,0,3.8),(7,7,0,3.8))
        body.paint("z",Z<-1.3)
        body.paint("H",Y<7)
        eyes(f,-5.5,20,3.5)
        shoes(f,(-6,6),"H","E")
    hand=f.part("glove",(0,0,0),hidden=True)
    hand.orb("m",0,0,0,4.8,2.3,2.52,2.45)
    hand.tube("i",(-3,.5,0,1.8),(-4,3.1,0,1.5))
    for a in (0,3):
        hand.orb("f",a,1.3,1,1.57,2.12,1.6)
    prize=f.part("prize",(0,0,0),hidden=True)
    if tiptoe:
        for j in range(5):
            a=j*math.tau/5
            prize.tube("X",(0,0,0,3.55),(5*math.sin(a),5*math.cos(a),0,1.2))
        prize.orb("W",0,0,2.8,2.2,2.2,1.65)
    else:
        prize.tube("K",(3,6,0,1.5),(-4,0,0,1.85),(4,0,0,1.85),(-3,-6,0,1.27))
        prize.paint("S",Y>3)
    bag=f.part("sack",(0,0,0),hidden=True)
    bag.orb("E",0,0,0,5.6,5,3.9,3)
    bag.tube("H",(-4,3,2,1.5),(4,3,2,1.5))
    bag.orb("y",0,0,3.5,1.6,1.6,1.2)
    c=f.clip("idle",91 if tiptoe else 79,True)
    if tiptoe:
        c.key(19,letter=pose((0,-13,3),(0,.4,0)),eye_l=rise(x=-.63),eye_r=rise(x=-.63))
        c.key(32,letter=bend(0,-9,2))
        c.key(47,letter=pose((0,11,-4),(0,.8,0)),eye_l=rise(x=.7),eye_r=rise(x=.7))
        c.key(54,letter=pose((0,8,-2),(0,.32,0)))
        c.key(72,letter=pose((0,2,1),(0,-.5,0)))
        blink(c,31)
    else:
        c.key(12,letter=bend(0,6,-5),foot_r=bend(-27))
        c.key(19,letter=bend(0,9,-5),foot_r=bend())
        c.key(28,foot_r=bend(-24))
        c.key(34,foot_r=bend())
        c.key(45,letter=bend(0,-8,6))
        blink(c,40)
    c=f.clip("walk",24 if tiptoe else 16,True,stride=8 if tiptoe else 12)
    quickstep(c,c.stride,tiptoe)
    c=f.clip("steal",53,release=26)
    dx=18 if tiptoe else 14
    c.key(9,letter=bend(0,2,6),glove=pose(p=(1,10,4),s=0))
    c.key(17,letter=bend(0,7,4),glove=pose((0,0,-24),(6,11,7),.83))
    c.key(12,prize=pose(p=(dx+5,19,6),s=0),sack=pose(p=(-8,7,5),s=0))
    c.key(18,prize=pose(p=(dx+5,19,6),s=1))
    c.key(22,"in",letter=bend(0,6,-10),glove=pose((0,0,8),(dx,13,7),1),
          prize=pose(p=(dx+5,19,6),s=1),sack=pose(p=(-9,7,6),s=.83))
    c.key(26,"out",prize=pose((0,0,9),(dx,20,7),1),glove=rise(14,7,dx))
    c.key(34,"out",letter=bend(0,-6,6),glove=pose((0,0,0),(4,11,7),1),
          prize=pose((0,0,-6),(4,16.5,8),1))
    c.key(39,prize=pose((0,0,-14),(-8,14,8),.88))
    c.key(43,letter=bend(0,-3,2),glove=pose(p=(3,9,7),s=.1),prize=pose(p=(-9,7,6),s=0),
          sack=pose(p=(-9,7,6),s=1.18))
    c.key(49,sack=pose(p=(-9,7,6),s=.86))
    c.key(46,glove=size(0))
    c=f.clip("escape",42,release=24)
    c.key(6,letter=bend(0,-17,4),prize=pose(p=(3,13,6),s=.91))
    c.key(14,root=size((1.13,.74,1)),letter=bend(0,1,-7),prize=rise(16,7,6))
    c.key(21,"out",root=pose((0,0,-9),(1,3,0),(.86,.99,1)),foot_r=rise(3,0,2),
          foot_l=rise(1,0,-2),prize=size(.8))
    c.key(24,root=pose((0,0,-14),(4,5,0),(.92,.94,1)))
    c.key(30,"in",root=pose((0,0,-7),(10,3,0),(.74,.68,.68)),prize=size(.6))
    c.key(36,root=pose((0,0,-2),(15,1,0),.28),prize=size(.3))
    c.key(40,root=pose((0,0,0),(18,0,0),0),prize=size(0))
    c.key(42,root=size(0))
    # The glove stays tethered as it snatches and retracts the prize.
    wrist=f.part("wrist",(2,11,6),hidden=True)
    wrist.tube("e",(2,11,6,1.55),(12,11,6,1.55))
    steal=next(c for c in f.clips if c.name=="steal")
    for t,x,h in ((9,2,11),(17,6,11),(22,dx,13),(26,dx,14),(34,4,11),(43,2,11)):
        d=x-2
        angle=math.degrees(math.atan2(h-11,d))
        width=math.hypot(d,h-11)/10
        steal.key(t,"in" if t==22 else "out" if t in (26,34) else "smooth",
                  wrist=pose((0,0,angle),s=(width,min(1,3*width),min(1,3*width))))
    finish(f)
    return f


def guard():
    f=Figure("orc","O rolls one revolution for every circumference covered.")
    rim=f.part("letter",(0,19,0))
    rim.add("J",(np.hypot(X,Y-19)-12)**2+Z*Z<=4.15**2)
    rim.paint("m",Z<-1.75)
    rim.paint("P",(Y<14)&(Z<2))
    rim.paint("I",(X<-6)&(Y>25))
    rim.paint("y",(X>8)&(abs(Y-17)<1.8))
    eyes(f,0,31,3.8)
    shoes(f,(-6,6),"P","n")
    hammer=f.part("maul",(0,0,0),hidden=True)
    hammer.tube("E",(0,-2,0,1.74),(0,14,0,1.74))
    hammer.orb("B",0,12,0,8.8,4.18,4.1,4.8)
    hammer.paint("y",(abs(X)>4)&(abs(X)<6))
    hammer.paint("C",Y>14)
    c=f.clip("idle",87,True)
    c.key(16,letter=bend(0,0,14))
    c.key(39,letter=bend(0,0,-10))
    c.key(54,letter=bend(0,0,4))
    c.key(71,letter=bend(0,0,-4))
    blink(c,19)
    # Retract both shoes and seat the radius-16 rim on the ground before rolling.
    c=f.clip("walk",48,True,stride=math.tau*16)
    for t in range(0,49,6):
        c.key(t,"linear",letter=pose((0,0,-360*t/48),(0,-3,0)),foot_l=size(0),foot_r=size(0))
    c=f.clip("smash",57,release=27)
    c.key(8,letter=bend(0,0,12),maul=pose((0,0,72),(-5,11,6),0))
    c.key(18,letter=bend(0,0,21),maul=pose((0,0,29),(-3,18,8),1))
    c.key(23,letter=bend(0,0,7),maul=pose((0,0,-13),(2,17,8),1))
    c.key(27,"in",letter=pose((0,0,-18),(0,-2,0),(1.07,.88,1)),maul=pose((0,0,-90),(4,9,8),1))
    c.key(30,"out",letter=bend(0,0,-14),maul=pose((0,0,-79),(4,11,8),1))
    c.key(36,letter=bend(0,0,-6),maul=bend(0,0,-85))
    c.key(45,maul=pose((0,0,-78),(1,9,4),0))
    finish(f)
    return f


def trap():
    f=Figure("flytrap","F sinks its taproots and closes the two green crossbars like jaws.")
    stem=f.part("letter",(-10,5,0))
    stem.tube("q",(-10,6,0,4.3),(-10,31,0,4.3))
    stem.paint("u",Z>1)
    for s,k in SIDES:
        h=31 if s==1 else 18
        w=11 if s==1 else 7
        arm=f.part("jaw_"+k,(-10,h,0),"letter")
        arm.tube("q",(-10,h,0,4),(w,h,0,4))
        arm.paint("u",(Z>0)|(Y>h+1))
        for a in (w-1,w-7):
            arm.tube("v",(a,h-s*2,1,1.6),(a,h-s*5,1,1.15))
    eyes(f,-8,19,4.2)
    shoes(f,(-11,-4),"B","A")
    foot=f.part("vine",(-10,2,0))
    foot.tube("B",(-10,3,0,2.8),(-4,3,0,2.42))
    foot.tube("C",(-3,3,0,1.7),(1,6,-2,1.8),(2,9,-2,1.2))
    c=f.clip("idle",92,True)
    c.key(18,jaw_r=bend(0,0,5),vine=bend(0,0,4))
    c.key(35,jaw_r=bend(0,0,-2),jaw_l=bend(0,0,3))
    c.key(47,jaw_l=bend(0,0,-3),vine=bend(0,0,-4))
    c.key(68,jaw_r=bend(0,0,4),jaw_l=bend(0,0,1))
    blink(c,56)
    c=f.clip("walk",38,True)
    c.key(10,letter=bend(0,0,-5),jaw_r=bend(0,0,4),vine=bend(0,0,5))
    c.key(28,letter=bend(0,0,4),vine=bend(0,0,-5))
    c=f.clip("bite",43,release=21)
    c.key(11,letter=bend(0,0,6),jaw_r=bend(0,0,14),jaw_l=bend(0,0,-14),vine=bend(0,0,8))
    c.key(17,letter=bend(0,0,3),jaw_r=bend(0,0,10),jaw_l=bend(0,0,-10))
    c.key(21,"in",letter=bend(0,0,-12),jaw_r=bend(0,0,-5),jaw_l=bend(0,0,7))
    c.key(26,"out",letter=bend(0,0,-9),jaw_r=bend(0,0,-3),jaw_l=bend(0,0,5))
    c.key(32,letter=bend(0,0,-5),jaw_r=bend(0,0,1),jaw_l=bend(0,0,2))
    finish(f)
    return f


if __name__=="__main__":
    for actor in (thief(True),thief(False),guard(),trap()):
        actor.save(Path(ASSETS))
