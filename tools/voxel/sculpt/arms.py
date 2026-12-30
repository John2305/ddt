"""A crossbar with two cudgels, a furnace with a pulse and a listing Z."""
from pathlib import Path
import sys

from forest import ASSETS, SIDES, A, X, Y, Z, Figure, pose, bend, rise, size
from typeset import blink, gait


def gaze(f, parent, x, y, z, colour, gap=3):
    for s,k in SIDES:
        a = x+s*gap
        p = f.part("eye_"+k, (a,y,z), parent)
        p.orb("j", a,y,z,3.24,3.68,2.82)
        p.orb(colour, a,y,z+1.18,2.64,2.96,2.29)
        p.orb("j", a+.48,y-.16,z+2.89,1.46,2.15,1.3)
        p.orb("W", a-.29,y+1.23,z+3.64,1.05,1.05,.95)


def soles(f, gap, ink, trim, radius=3.92):
    for s,k in SIDES:
        x = s*gap
        p = f.part("foot_"+k, (x,4,0))
        p.orb(ink, x,2.58,1,radius,2.64,4.25,3.34)
        p.tube(ink, (x,3.72,-.55,2.35), (x-s*1.77,7.7,-.36,2.27))
        p.paint(trim, (Z>2)&(Y>1))
        p.paint("j",Y<1)


def t():
    f = Figure("exp_t", "A gilded T. Twin sliding cudgels form its crossbar.", .82)
    p = f.part("body", (0,8,0))
    p.tube("h", (0,8,0,4.49), (0,30,0,4.65), (0,36,0,4.12))
    p.paint("g", Z<0)
    p.orb("u", 0,9,0,5.61,4.38,4.6,3.21)
    p.paint("L", (Y<12)&(Y>8))
    p.orb("g", 0,17,4,2.81,3.17,1.72)
    p.orb("0", 0,17,5,1.77,2.15,1.34)
    p.orb("g", 0,30,0,6.64,5.92,5.23)
    p.orb("j", 0,29,3.8,6.29,4.45,2.32)
    p.orb("L", 0,35.5,0,5.2,5.09,5.31,3.1)
    p.paint("0", (Y>33)&(Z>1))
    p.orb("g", 0,35.5,5.09,2.39,2.51,1.27)
    p.orb("@", 0,35.5,6,1.46,1.59,1.32)
    gaze(f,"body",0,29,5.16,"w")
    soles(f,4.82,"g","L",3.13)
    for s,k in SIDES:
        x = s*13
        arm = f.part("arm_"+k,(s*1.55,36,0),"body")
        arm.tube("h", (s*2,36,0,4.16), (s*9,36,0,4.33))
        arm.paint("g", Z<-1)
        arm.paint("0", (A<8)&(A>5.4))
        arm.orb("g", s*9,36,0,2.05,4.68,4.65,3.27)
        club = f.part("club_"+k,(x,36,0),"arm_"+k)
        club.tube("L", (s*1,36,0,2.46), (x,36,0,2.64))
        club.orb("h", x,36,0,4.58,6.03,5.61,3.18)
        club.paint("g", ((Y<33)|(Y>39))&(A>8))
        club.paint("0", ((Y<32)|(Y>40))&(A>9))
        club.orb("0", s*16,36,0,2.51,3.97,4.4,3.56)
        for u in (-1,1):
            club.orb("L", x,36+u*2,5.2,1.31,1.22,1.34)

    c = f.clip("idle",96,True)
    for t1,d,k in ((14,-1,"l"),(55,1,"r")):
        c.key(t1,body=bend(0,d*5,-d*2),**{"arm_"+k:bend(0,d*6,d*9)})
        c.key(t1+6,**{"club_"+k:rise(x=d*2.26),"arm_"+k:bend(0,d*-9,d*4)})
        c.key(t1+11,"in",body=rise(-.68),**{"club_"+k:rise(),"arm_"+k:bend(0,d*-7,d*-5)})
        c.key(t1+18,body=pose((0,0,0),(0,0,0)),**{"arm_"+k:bend()})
    blink(c,37)
    c = f.clip("walk",32,True,7)
    gait(c,7,2.7)
    for tick,a in ((0,0),(8,1),(16,0),(24,-1)):
        c.key(tick,body=pose((0,6*a,3*a),(0,abs(a)*.81,0)),
              arm_l=bend(0,14*a,4*a),arm_r=bend(0,14*a,4*a))
    c = f.clip("club",46,release=24)
    c.key(7,body=pose((0,-7,4),(0,-.4,0),(1.03,.94,1)),
          arm_r=bend(0,28,14),arm_l=bend(0,17,19))
    c.key(14,body=pose((-4,-15,10),(0,1,0),(1,1.03,1)),
          arm_r=bend(0,26,59),arm_l=bend(0,27,35),club_r=rise(x=3.8))
    c.key(19,body=pose((-6,-10,7),(0,1,0)),arm_r=bend(0,19,70),club_r=rise(x=7.65))
    c.key(22,"in",body=bend(-2,4,-5),arm_r=bend(0,-12,16),arm_l=bend(0,-8,-5))
    c.key(24,"linear",body=pose((4,11,-16),(1,-.33,0),(1.03,.88,1)),
          arm_r=bend(0,-16,-40),club_r=rise(x=11.3),arm_l=bend(0,-12,-15))
    c.key(27,"out",body=pose((5,8,-12),(.4,-.1,0),(1.03,.91,1)),
          arm_r=bend(0,-14,-46),club_r=rise(x=10))
    c.key(35,arm_r=bend(0,-8,-8),club_r=rise(x=.5),arm_l=bend(0,4,5))
    c.key(39,body=pose((0,-2,3),(0,.38,0),(1,1.01,1)))
    blink(c,23)
    c = f.clip("hurt",24)
    c.key(4,"out",body=pose((4,-14,10),(0,-.2,0),(1.06,.88,.88)),
          arm_l=bend(0,19,-31),arm_r=bend(0,-12,16),club_l=rise(x=-3))
    c.key(12,body=pose((-2,4,-3),(0,.6,0),(1,1.03,1)),arm_l=bend(0,-6,9),arm_r=bend(0,4,-5))
    blink(c,1)
    c = f.clip("down",42)
    c.key(9,"out",body=pose((-6,5,0),(0,.75,0),(1,1.06,1)),
          eye_l=size((1,.1,1)),eye_r=size((1,.1,1)),arm_l=bend(0,-6,-25),arm_r=bend(0,7,25))
    c.key(19,"in",body=pose((6,0,-3),(0,-1,0),(1.17,.36,1.1)),
          arm_l=bend(0,18,55),arm_r=bend(0,-17,-55))
    c.key(24,"out",body=size((1,.48,1)),arm_l=bend(0,4,17),arm_r=bend(0,-4,-17))
    c.key(32,root=size((1,.45,1)),arm_l=bend(),arm_r=bend())
    c.key(42,"in",root=size(0))
    return f


def d():
    f = Figure("exp_d", "Bellows D. The bowl inflates as the pilot light feeds the side vent.", .83)
    spine = f.part("body", (0,8,0))
    spine.tube("!", (-11.4,8,0,4.2), (-11.4,36,0,4.2))
    spine.paint("r", Z<-1)
    for y in (15,20,25):
        spine.orb("a", -12,y,0,4.95,1.57,4.8,3.44)
        spine.paint("L", (Y>y-1.5)&(Y<y+1.4)&(Z>1))
    belly = f.part("belly", (-11,22,0), "body")
    belly.tube("!", (-11,36,0,4.2), (-1,36,0,4.22), (5,34,0,4.25),
               (10,29,0,4.3), (11.4,23,0,4.54), (11,18,0,4.55),
               (8,12.3,0,4.3), (2,8.7,0,4.26), (-3,8,0,4.27), (-11,8,0,4.2))
    belly.paint("a", Z<-1.3)
    belly.paint("d", (Y<7)&(Z>0))
    # A dark lip over the round stroke opens into an incandescent throat.
    vent = f.part("vent", (11,22,2), "belly")
    vent.orb("a", 12,22,2.2,5.05,6.47,4.29)
    vent.orb("L", 13,22,4.33,4.45,5.72,3.31)
    vent.orb("r", 14,22,5.6,3.55,4.21,2.66)
    vent.orb("j", 14.5,22,6.5,2.9,3.5,2.09)
    pilot = f.part("pilot", (14,22,8), "vent")
    pilot.orb("Y", 14.9,22,8.25,1.88,2.22,1.63)
    pilot.orb("X", 15.1,22,9.4,1.36,1.35,1.08)
    for s,k in SIDES:
        x = -5.6+4.5*s
        spout = f.part("spout_"+k,(x,36,0),"body")
        spout.tube("a", (x,36,-.5,2.83), (x+s*2.3,43,-1.8,1.92))
        spout.orb("L",x+s*2.42,43,-1.95,2.8,1.85,2.4)
        spout.orb("r",x+s*2.44,44,-1.96,1.75,1.13,1.62)
    gaze(f,"body",-6,33.25,4.1,"0")
    soles(f,5.65,"a","d",3.58)
    coal = f.part("coal", (-.6,19,-1), "belly", True)
    coal.orb("Y", -.6,19,-1,4.98,5.31,4.15)
    coal.tube("Y", (-1.6,20,-1,3.89), (-3.92,27,-1,1.08))
    coal.tube("X", (-2,19,2,2.76), (.6,25,1,1.24))
    coal.orb("W", .1,18,3.41,2.61,2.89,1.35)
    flash = f.part("flash", (14.5,22,8), "vent", True)
    flash.tube("Y", (14.7,22,8,2.13), (20.4,22.1,10.2,3.88), (24.8,23,10.6,1.27))
    flash.orb("X", 21.3,22.1,12,3.15,3.1,2.25)
    flash.orb("W", 21.6,22.2,13.3,1.94,1.88,1.33)

    c = f.clip("idle",94,True)
    for tick,puff,light in [(19,1.06,1.18),(37,.98,.75),(47,1.03,1.3),
                            (54,.93,.65),(59,1.04,1.22),(66,.98,1),(77,1.05,.85)]:
        c.key(tick,belly=size((puff,1,puff)),pilot=size(light),
              vent=size((2-puff,puff,1)),spout_l=bend(0,0,(puff-1)*110),
              spout_r=bend(0,0,(1-puff)*110))
    blink(c,50)
    c = f.clip("walk",28,True,8)
    gait(c,8,2.02)
    for tick,direction in [(0,0),(7,1),(14,0),(21,-1)]:
        c.key(tick,body=pose((0,direction*7,2.8*direction),(0,abs(direction)*.76,0)),
              belly=size((1-direction*.042,1,1)),vent=bend(0,direction*8,0))
    c = f.clip("toss",50,release=26)
    c.key(6,body=pose((0,-2,2),(0,-.55,0),(.98,.93,1)),belly=size((.91,1,.93)),
          vent=size(.86),pilot=size(.6))
    c.key(14,body=pose((-4,-9,5),(0,.87,0),(1,1.02,1)),belly=size((1.13,1.02,1.31)),
          vent=bend(-2,-7),coal=size(.76),pilot=size(1.17),spout_l=bend(-12,0,18),spout_r=bend(-12,0,-18))
    c.key(20,body=pose((-7,-12,4),(0,.74,0),(1,1.03,1)),belly=size((1.24,1.04,1.46)),
          vent=size(1.18),pilot=size(1.74),coal=pose((0,0,-16),s=1.32))
    c.key(23,coal=pose((0,0,-59),(4,1,1),.98),flash=size(0))
    c.key(26,"in",body=pose((3,8,-5),(0,-.35,0),(1.03,.95,1)),belly=size((.97,.98,.92)),
          vent=pose((0,8,2),s=1.05),pilot=size(1.36),coal=pose(p=(11,3,3),s=0),flash=size(1.12))
    c.key(29,"out",body=pose((2,-6,7),(-.65,.35,0)),belly=size((.86,1,.93)),
          vent=size(.78),pilot=size(.27),flash=size(0))
    c.key(34,spout_l=bend(0,0,-11),spout_r=bend(0,0,11))
    c.key(39,body=pose((0,3,-2),(0,.1,0)),belly=size((1.06,1,1)),vent=size(1.13),pilot=size(1.16))
    blink(c,26)
    c = f.clip("hurt",23)
    c.key(5,"out",body=pose((5,-13,7),(-1,.49,0),(.97,.91,.89)),
          belly=size((.87,1.02,.9)),pilot=size(.19),vent=bend(0,-24))
    c.key(13,body=pose((0,8,-2),(0,.1,0)),belly=size((1.11,1,1)),pilot=size(1.52))
    blink(c,2)
    c = f.clip("down",41)
    c.key(8,"out",body=pose((-3,2,3),(0,1.35,0)),belly=size((1.24,1.05,1.43)),
          eye_l=size((1,.1,1)),eye_r=size((1,.1,1)),pilot=size(1.35))
    c.key(11,foot_r=rise())
    c.key(18,"in",root=size((1,.77,1)),body=rise(),belly=size((.74,.94,.76)),pilot=size(0),
          vent=size(.54),foot_r=rise(.31,x=-3.15))
    c.key(24,"in",root=size((1.16,.22,1.1)),belly=size((1.01,1,.7)),foot_r=rise())
    c.key(28,"out",root=size((1,.28,1)))
    c.key(33,root=size((1,.18,1)))
    c.key(41,"in",root=size(0))
    return f


def z():
    f = Figure("exp_z", "A listing Z. It drags an iron boot until the leap, then lands heel first.", .86)
    body = f.part("body", (0,8,0))
    body.tube("%", (13.4,8,0,3.93), (-12.3,8,0,4.04), (12,34.3,0,4.24))
    body.paint("J", Z<-.55)
    body.paint("T", (Y<12)&(X>5)&(X<9))
    body.paint("v", (Y>11)&(abs(X+Y-37)<3.25))
    body.paint("v", (Y>11)&(abs(X+Y-18)<2.41))
    for x,y in ((-4.9,17),(-1.6,20.4)):
        body.tube("j", (x-1.78,y+1.2,3.42,1.12), (x+1.7,y-1.45,3.57,1.19))
    brow = f.part("brow", (12,34.3,0), "body")
    brow.tube("%", (12,34.3,0,4.26), (1,35.2,0,4.42), (-14,37.2,-1,4.16))
    brow.paint("J",Z<-.5)
    brow.paint("v",abs(X-.26*(Y-36)+10)<2.26)
    brow.orb("j", 3.5,35.6,3.6,7.3,4.27,2.21)
    gaze(f,"brow",3.5,35.6,5,"@")
    brow.tube("v", (-3,39.4,5.2,1.72), (5,38.7,6.71,1.61), (11,37.4,4.25,1.83))
    flap = f.part("rag", (-10,36,-1), "brow")
    flap.tube("v", (-10,36,-1,1.89), (-13,32,-1.6,2.08),
              (-12.5,29,-.3,2.13), (-15,26,.3,1.14))
    flap.paint("G",Y<29)
    # The looped cuff is part of the trailing boot. Keep the roots of both
    # shoes independent so the limp does not disturb the planted half-stride.
    left = f.part("foot_l", (-11,4,0))
    left.orb("m", -11.25,3.37,1.05,5.87,3.41,5.45,3.38)
    left.orb("i", -11,6.22,0,5.33,2.36,4.62,3.76)
    left.paint("n",Y<1.5)
    left.orb("0", -11,5,5,2.23,2.29,1.61)
    left.orb("j", -11,5.25,6.17,1.11,1.23,1.13)
    right = f.part("foot_r", (9,4,0))
    right.orb("J", 9,4.64,0,2.54,3.76,2.61)
    right.orb("T", 9.4,2.56,1,4,2.63,4.52,2.84)
    right.paint("j",Y<1.21)

    c = f.clip("idle",96,True)
    c.key(18,body=bend(0,-4,-3),brow=bend(0,6,4),rag=bend(8,-5,14))
    c.key(29,body=pose((0,1,2),(0,-.55,0),(1,.94,1)),brow=bend(0,-3,13),
          eye_l=size((1,.24,1)),rag=bend(0,-5,-23))
    c.key(35,body=bend(0,4,1),eye_r=size((1,.21,1)),rag=bend(0,0,9))
    c.key(43,body=pose((0,-3,0),(0,.4,0),(1,1.02,1)),brow=bend(0,3,-6),
          eye_l=size(1),eye_r=size(1),rag=bend(0,0,-9))
    c.key(55,body=pose((0,2,1),(0,0,0),1),brow=bend(),rag=bend())
    c.key(72,body=bend(0,-4,-3),brow=bend(0,0,5))
    c = f.clip("walk",40,True,12)
    gait(c,12,2.9)
    # The iron sole slides on the ground for the entire return stroke.
    for tick in range(21,40):
        c.key(tick,"linear",foot_l=rise(x=-3+6*((tick-20)/20)**2))
    for t1,h,lean,nod,a in [(0,0,-3,2,-4),(8,.7,-6,8,14),(17,.28,-2,4,-7),
                           (21,-.55,3,-2,-19),(30,-.61,4,6,9),(36,-.3,1,10,5)]:
        c.key(t1,body=pose((0,lean,lean),(0,h,0)),brow=bend(-2,0,nod),rag=bend(0,0,a))
    c = f.clip("smash",52,release=28)
    c.key(8,root=rise(),body=pose((0,-9,-4),(0,-1,0),(1.08,.74,1)),
          foot_l=pose((0,0,0),(0,0,0)),foot_r=pose((0,0,0),(0,0,0)),brow=bend(-2,6,11),rag=bend(0,0,-8))
    c.key(13,"out",root=rise(5),body=pose((0,4,3),(0,.3,0),(.92,1.07,.9)),
          foot_l=rise(.35),foot_r=rise(.79),brow=bend(0,-7,-7),rag=bend(0,0,-28))
    c.key(20,"out",root=rise(11.5),body=pose((-6,6,-11),(0,0,0),(.98,1.02,1)),
          foot_l=pose((-16,-7,-14),(.2,2,1)),foot_r=pose((5,0,-8),(0,-1,0)),
          brow=bend(-7,-9,-6),rag=bend(0,0,28))
    c.key(24,root=rise(10),body=bend(-3,3,3),
          foot_l=pose((0,-10,4),(0,-1,1)),foot_r=rise(1.5),rag=bend(0,0,8))
    c.key(28,"in",root=rise(),body=pose((0,0,10),(0,.6,0),(1,.8,1)),
          foot_l=pose((0,0,0),(0,0,0)),foot_r=pose((0,0,0),(0,2.55,0)),brow=bend(0,0,4),rag=bend(0,0,-35))
    c.key(31,"out",body=pose((0,0,0),(0,-.8,0),(1.09,.53,1.08)),
          foot_r=rise(),brow=bend(0,0,9),rag=bend(0,0,-13))
    c.key(38,"out",body=pose((0,-3,-4),(0,.28,0),(.96,1.05,1)),brow=bend(0,0,-4),rag=bend(0,0,11))
    c.key(43,body=pose((0,0,2),(0,0,0),(1,.97,1)),rag=bend(0,0,-5))
    blink(c,28)
    c = f.clip("hurt",25)
    c.key(5,"out",body=pose((4,-7,9),(-.2,.35,0),(.99,.93,1)),
          brow=bend(-6,13,13),rag=bend(0,0,27))
    c.key(14,body=bend(-3,2,-3),brow=bend(3,-7,-6),rag=bend(0,0,-27))
    c.key(21,rag=bend(0,0,6))
    blink(c,2)
    c = f.clip("down",40)
    c.key(7,"out",body=pose((3,5,-3),(0,.6,0),(.95,1.04,1)),brow=bend(-1,7,-8),
          eye_l=size((1,.1,1)),eye_r=size((1,.1,1)),rag=bend(0,0,11))
    c.key(17,"in",body=pose((0,0,4),(0,-.7,0),(1.05,.22,1)),
          brow=bend(0,0,8),rag=bend(0,0,-21))
    c.key(22,"out",body=size((1,.35,1)),brow=bend(),rag=bend(0,0,7))
    c.key(29,body=size((1,.18,1)),root=size((1,.69,1)),rag=bend())
    c.key(40,"in",root=size(0))
    return f


if __name__ == "__main__":
    output = Path(sys.argv[1]) if len(sys.argv)>1 else Path(ASSETS)
    (output/"anim").mkdir(parents=True,exist_ok=True)
    for make in (t,d,z):
        make().save(output)
