"""The first four letter encounters. Keep the written face towards +Z.
Walks counter-translate along X. Sample backwards for westbound travel.
"""
import math
from pathlib import Path
from forest import ASSETS, Y, Z, SIDES, Figure, pose, bend, rise, size


def stroke(part, ink, radius, *points):
    part.tube(ink, *((a,b,0,radius) for a,b in points))


def eyes(f, parent, x, y, z, gap=3):
    for s,k in SIDES:
        a=x+s*gap
        eye=f.part("eye_"+k,(a,y,z),parent)
        eye.orb("w",a,y,z,2.9,3.55,2.25)
        eye.orb("j",a+.45,y,z+1.85,1.72,2.42,1.4)
        eye.orb("w",a-.25,y+1.28,z+2.95,1.05,1.08,.97)


def blink(c,t):
    for k,h in [(t,1),(t+3,.12),(t+6,1)]:
        c.key(k,eye_l=size((1,h,1)),eye_r=size((1,h,1)))


def shoes(f,gap,y,ink,parent=None):
    for s,k in SIDES:
        a=s*gap
        foot=f.part("foot_"+k,(a,y+2,0),parent)
        foot.orb(ink,a,y+2,1,3.6,2.22,4.1,2.6)
        foot.orb(ink,a,y+3.6,0,2.2,2.12,2.16)
        foot.orb("G",a,y+2.3,3.2,3.34,1.74,2.6,2.3)
        foot.paint("D",Y<y+1)


def gait(c,stride,lift):
    half=c.end//2
    for j,(_,k) in enumerate(SIDES):
        for tick in range(c.end+1):
            phase=(tick+j*half)%c.end
            if 0<phase<half:
                continue
            a=math.pi*(phase-half)/half
            x=-stride*.25*math.cos(a)
            y=lift*max(0,math.sin(a))
            c.key(tick,"linear",**{"foot_"+k:rise(y,x=x)})


def recoil(f):
    c=f.clip("hurt",22)
    c.key(4,"out",body=pose((11,-13,14),(-1.4,-.6,0),(1.09,.8,.88)))
    c.key(12,body=pose((-3,8,-5),(.3,.2,0),(.94,1.07,1.04)))
    blink(c,1)
    c=f.clip("down",38)
    c.key(9,"out",root=pose((0,0,-8),(0,3,0),(.9,1.12,1)),eye_l=size((1,.12,1)),eye_r=size((1,.12,1)))
    c.key(19,"in",root=pose((0,0,0),(0,0,0),(1.12,.25,1.1)))
    c.key(23,"out",root=size((1,.34,1)))
    c.key(29,root=size((.88,.24,.95)))
    c.key(38,"in",root=size(0))


def teeth(f,parent,x,y,z):
    lip=f.part("jaw",(x,y,z),parent,True)
    lip.orb("r",x,y,z,6,3.7,1.7)
    lip.orb("j",x,y+.4,z+1,5,3,1.6)
    lip.orb("M",x,y-1.3,z+1.6,3.6,1.45,1.3)
    for s,_ in SIDES:
        a=x+s*3
        lip.tube("w",(a,y+2.6,z+2.1,1.8),(a-s*.4,y-1.55,z+2.6,1.06))


def bat():
    f=Figure("bat","Velvet B with paired round counters. Hovers even at rest.",.62)
    p=f.part("body",(0,21,0))
    stroke(p,"N",3.52,(-10,10),(-10,35),(3,35),(8,33),(10,29),(9,25),(4,23),(-10,23))
    stroke(p,"N",3.55,(2,23),(9,21),(12,17),(11,13),(6,10),(-10,10))
    p.paint("m",(Z<-.5)&(Y<30))
    eyes(f,"body",-4,23,3.7)
    teeth(f,"body",-3,17.7,3.5)
    shoes(f,6,3,"N","body")
    for s,k in SIDES:
        a=10*s
        wing=f.part("fin_"+k,(a,24,0),"body")
        wing.tube("m",(a,24,-1,2.6),(s*15,24,-2,3.3),(s*19,29,-3,1.3))
        wing.tube("N",(s*13,23,-2,2.5),(s*17,21,-2,1.45))
        wing.paint("N",Y>24)

    def flap(a):
        return {"fin_"+k:bend(0,0,s*a) for s,k in SIDES}
    c=f.clip("idle",72,True)
    for t in range(0,72,12):
        lift=2.1*math.sin(math.tau*t/72)
        c.key(t,body=pose((0,0,lift*.84),(0,lift,0)),**flap(34 if t%24 else -32))
    blink(c,40)
    c=f.clip("walk",28,True,18)
    for t,h,a in [(0,0,-4),(7,7,6),(14,0,-2),(21,-.15,-6)]:
        c.key(t,body=pose((3,4,a),(0,h,0)),foot_l=bend(0,0,12-a),foot_r=bend(0,0,-12+a))
    for t in range(0,28,7):
        c.key(t,**flap(-47 if t%14==0 else 38))
    c=f.clip("bite",40,release=21)
    c.key(9,body=pose((-8,0,9),(-1,4,0)),jaw=size(.24),**flap(34))
    c.key(16,body=pose((-8,11,4),(-.6,5,0)),jaw=size(1.35),**flap(43))
    c.key(21,"in",body=pose((6,10,-7),(3,-1,2),(1.08,.9,1)),jaw=size((1.2,.78,1)),**flap(-38))
    c.key(24,"out",jaw=size((1.15,.24,1)),body=pose((4,6,-5),(2,-1,2)))
    c.key(29,jaw=size(0),**flap(-12))
    recoil(f)
    return f


def snake():
    f=Figure("snake","An acid-green S. Both end strokes flex around the diagonal.",.65)
    body=f.part("body",(0,16,0))
    stroke(body,"C",3.1,(-18,20),(-15,18),(-5,17),(9,15),(15,14),(18,12))
    top=f.part("hood",(-18,20,0),"body")
    stroke(top,"C",3.1,(-18,20),(-18,23),(-14,26),(-8,27),(9,27),(14,25),(15,24))
    heel=f.part("heel",(18,12,0),"body")
    stroke(heel,"C",3.1,(18,12),(18,9),(13,6),(4,5),(-9,5),(-14,7),(-15,8))
    for p in (top,body,heel):
        p.paint("B",Z<-.5)
    eyes(f,"body",0,16,3)
    shoes(f,7,0,"B")
    fork=f.part("tongue",(15,24,0),"hood",True)
    for s,_ in SIDES:
        fork.tube("M",(15,24,0,1.7),(20,23,0,1.55),(24,23+2*s,0,1))
    for v,k in SIDES:
        tooth=f.part("tooth_"+k,(14+2*v,23,1),"hood",True)
        tooth.tube("v",(14+2*v,23,1,1.6),(14+1.65*v,19,1,1))
    c=f.clip("idle",89,True)
    c.key(18,hood=bend(0,6,3),body=bend(0,-4,1.5),heel=bend(0,4,1))
    c.key(42,hood=bend(0,-4,-2),body=bend(0,3,-1.5),heel=bend(0,-3,-2))
    c.key(52,tongue=size(0))
    c.key(59,tongue=pose((0,0,7),s=1))
    c.key(64,tongue=pose((0,0,-5),s=.75))
    c.key(68,tongue=size(0))
    blink(c,23)
    c=f.clip("walk",24,True,8)
    gait(c,8,1.4)
    for t,a in [(0,0),(6,1),(12,0),(18,-1)]:
        c.key(t,body=pose((0,-9*a,3*a),(1.7*a,0,0)),hood=bend(0,19*a,4*a),heel=bend(0,14*a,-2*a))
    c=f.clip("bite",33,release=17)
    c.key(7,body=pose((0,-14,2),(-2,.2,0)),hood=bend(0,-6,5),tongue=size(.98))
    c.key(12,tongue=size(.5),hood=bend(0,-3,7),tooth_l=size(1),tooth_r=size(1))
    c.key(16,tongue=size(0))
    c.key(17,"in",body=pose((0,4,-7),(2.4,.5,0)),hood=bend(0,6,-5),tooth_l=size(1.22),tooth_r=size(1.22))
    c.key(21,"out",hood=bend(0,0,-4),tooth_l=size(.6),tooth_r=size(.6))
    c.key(25,tooth_l=size(0),tooth_r=size(0))
    recoil(f)
    return f


def hob():
    f=Figure("hob","A load-bearing H with two copper-banded pile drivers.")
    bridge=f.part("body",(0,20,0))
    stroke(bridge,"h",3.9,(-10,20),(10,20))
    eyes(f,"body",0,21,4)
    shoes(f,10,0,"g")
    for s,k in SIDES:
        a=s*10
        post=f.part("post_"+k,(a,20,0),"body")
        stroke(post,"h",4,(a,7),(a,32))
        post.orb("g",a,7.5,0,4.4,4.6,4.6,3.7)
        post.orb("L",a,11,0,4.7,1.9,4.7,3.5)
        post.orb("u",a,32,0,4,4,4,3.4)
        post.paint("h",(Y>31)&(Z>0))
        # A recessed telescopic piston keeps the striker connected to the boot.
        rod=f.part("rod_"+k,(a,1.5,0),"foot_"+k)
        rod.tube("g",(a,3,0,1.85),(a,8,0,1.75))
        rod.paint("y",Y>6)
    c=f.clip("idle",100,True)
    c.key(14,post_l=rise(3),body=bend(0,-3,3))
    c.key(23,post_l=rise(-.8),body=rise(-.5))
    c.key(33,post_l=rise(.3),body=rise())
    c.key(53,post_r=rise(3),body=bend(0,3,-3))
    c.key(64,post_r=rise(-.8),body=rise(-.5))
    c.key(79,post_r=rise(.3),body=rise())
    blink(c,43)
    c=f.clip("walk",32,True,12)
    gait(c,12,3)
    for t,h,a in [(0,0,0),(8,1.7,5),(16,0,0),(24,1.7,-5)]:
        c.key(t,body=pose((0,0,a),(0,h,0)),post_l=rise(-.25*a),post_r=rise(.25*a))
    c=f.clip("smash",55,release=29)
    for t,d in [(9,.96),(16,2.34),(24,2.65),(29,.74),(39,1.15)]:
        c.key(t,"in" if t==29 else "smooth",rod_l=size((1,d,1)),rod_r=size((1,d,1)))
    c.key(9,body=pose(s=(1.09,.83,1)),post_l=rise(-2),post_r=rise(-2))
    c.key(16,body=pose((0,-8,4),(0,3,0),(1,1.01,1)),post_l=rise(3),post_r=rise(3))
    c.key(24,body=pose((0,-4,0),(0,4,0),(1,1.02,1)),post_l=rise(5,3),post_r=rise(5,3))
    c.key(29,"in",body=pose((0,0,0),(0,-2,1),(1.05,.83,1)),post_l=rise(-4.3,4),post_r=rise(-4.3,4))
    c.key(33,"out",body=rise(-1.5,1),post_l=rise(-1.3,4),post_r=rise(-1.3,4))
    c.key(39,post_l=rise(.6),post_r=rise(.6))
    blink(c,27)
    recoil(f)
    return f


def mimic():
    f=Figure("mimic","A hidden X. Use the still healing box until reveal starts.",.72)
    p=f.part("body",(0,16,0))
    for s,k in SIDES:
        stroke(p,"N",3.7,(s*10,6),(0,16))
        arm=f.part("prong_"+k,(0,16,0),"body")
        stroke(arm,"N",3.7,(0,16),(s*10,27))
        arm.paint("O",Z>0)
    p.paint("O",Z>0)
    eyes(f,"body",0,17,4)
    shoes(f,9,0,"N")
    teeth(f,"body",0,11.5,3)
    c=f.clip("idle",88,True)
    c.key(18,prong_l=bend(0,0,-12),prong_r=bend(0,0,4),body=bend(0,0,2))
    c.key(24,prong_l=bend(0,0,2))
    c.key(53,prong_r=bend(0,0,14),body=bend(0,0,-2))
    c.key(61,prong_r=bend(0,0,-3))
    blink(c,39)
    c=f.clip("walk",20,True,9)
    gait(c,9,2.6)
    for t,a in [(0,0),(5,1),(10,0),(15,-1)]:
        c.key(t,body=pose((0,-8*a,6*a),(0,abs(a)*.8,0)),prong_l=bend(0,0,13*a),prong_r=bend(0,0,-13*a))
    c=f.clip("reveal",42)
    c.key(0,root=pose((0,0,0),(0,7,0),0))
    c.key(6,root=pose((0,0,0),(0,7,0),0),prong_l=bend(0,0,21),prong_r=bend(0,0,-21))
    c.key(13,"out",root=pose((0,0,-7),(0,9,0),(.94,1.05,1)),jaw=size(1.32))
    c.key(19,root=pose((0,0,6),(0,10,0),(1.06,1,1)),prong_l=bend(0,0,-10),prong_r=bend(0,0,10))
    c.key(26,"in",root=pose((0,0,0),(0,0,0),(1.14,.76,1)),jaw=size(.2))
    c.key(33,"out",root=size((.97,1.08,1)),jaw=size(0))
    c=f.clip("bite",34,release=16)
    c.key(8,body=pose((-4,0,4),(0,-1,0),(1.08,.9,1)),jaw=size(.5))
    c.key(12,body=pose((-6,0,-1),(0,1,0),(.97,1.04,1)),jaw=size(1.22),
          prong_l=bend(0,0,13),prong_r=bend(0,0,-13))
    c.key(16,"in",body=pose((10,7,-5),(2,-.8,1),(1.08,.9,1)),jaw=size((1.25,.9,1)),
          prong_l=bend(0,0,-13),prong_r=bend(0,0,13))
    c.key(19,"out",jaw=size((1,.25,1)))
    c.key(25,jaw=size(0))
    recoil(f)
    return f


if __name__=="__main__":
    for build in (bat,snake,hob,mimic):
        build().save(Path(ASSETS))
