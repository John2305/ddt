"""Cheerful orchard wardens. The ball turns clockwise for rightward travel."""
from math import tau, sin

from forms import BASE, COORD
from timepieces import Rig, SIDES
from forest import bend, pose, rise, size


def face(a,parent,h,z):
    eyes=a.form("eyes",0,h,z,parent)
    grin=a.form("grin",0,h-5,z,parent)
    frown=a.form("frown",0,h,z,parent,True)
    for s,_ in SIDES:
        eyes.orb("j",(s*5,h,z),(2.22,2.91,1.74))
        eyes.orb("w",(s*5-.73,h+1.15,z+1.2),1.19)
        eyes.orb("t",(s*8,h-3,z-1.4),(2.46,1.32,1.69))
        frown.line("r",(s*9,h+3,z),(s*3,h,z+1),2.4)
        frown.line("X",(s*7,h+1.6,z+2),(s*3.5,h,z+2),1.29)
    grin.path("D",[(-2.5,h-4,z+1.1),(0,h-5,z+1.5),(2.5,h-4,z+1.1)],1.15)
    frown.orb("r",(0,h-5,z+.4),(6.25,3.4,2.2),2.6)
    for x in (-4,0,4):
        frown.line("w",(x,h-3,z+2),(x,h-5.5,z+2.6),1.56,.82)


def temper(c,start,end):
    for t,r in [(start-2,0),(start,1),(end,1),(end+4,0)]:
        c.key(t,eyes=size(1-r),grin=size(1-r),frown=size(r))


def crown():
    a=Rig("crown",2.48)
    trunk=a.form("trunk",0,0,0)
    trunk.path("E",[(0,6,0),(-1,16,0),(2,26,0),(0,35,0)],[7,5.1,6.7,4])
    trunk.path("F",[(-2,3,4),(-3,11,4),(1,23,4),(-1,30,4)],[2.5,1.5,2.2,1.1])
    for s,n in SIDES:
        trunk.path("E",[(0,9,1),(s*6,4,1),(s*12,2,6)],[5,4,2])
        trunk.path("F",[(0,9,-1),(s*6,3,-3),(s*11,2,-7)],[4,3,2])
        trunk.path("F",[(0,7,2),(s*4,3,6),(s*5,1.7,9)],[4,3,1.7])
        branch=a.form("bough_"+n,0,17,0,"trunk")
        branch.path("E",[(0,17,0),(s*9,19,0),(s*15,23,0),(s*16,26,0)],[4,3.45,2.25,1.7])
        branch.line("B",(s*13,22,0),(s*18,19,1),2.8,1)
        branch.line("C",(s*14,23,1),(s*12,26,2),2.2,1.2)
    trunk.grid[:, :-BASE[1]] = 0
    top=a.form("top",0,26,0,"trunk")
    top.orb("B",(0,36,0),(15,13,12),2.32)
    top.orb("C",(0,43,-2),(10,8,9))
    for s,_ in SIDES:
        top.orb("B",(s*10,35,0),(9.3,9.2,10.35))
        top.orb("C",(s*11,41,-1),(7.2,6.4,6.8))
        top.orb("A",(s*9,30,-2),(9.1,5.3,8.2))
    x,y,z=COORD
    top.mark("A",y<26+.18*abs(x),paint=True)
    top.line("E",(0,49,0),(3,55,0),2.25,1.3)
    top.path("C",[(2,52,0),(-4,54,1),(-10,52,1)],[1.7,2.85,1.12])
    top.orb("R",(-10,41,8),(3.1,2.2,1.5))
    face(a,"top",36,11.4)
    for j,x in enumerate((-13,0,13)):
        y=37 if x else 46
        g=a.form("fruit_"+str(j),x,y,9,"top")
        g.orb("H",(x,y,9),(3.8,3.8,3.6))
        g.orb("d",(x-1,y+1,12),1.67)
        g.line("D",(x,y+2,9),(x+1,y+5,9),1.21)
        g.line("C",(x+1,y+4,9),(x+4,y+4,10),1.68,1)
    for label,d,r in (("idle",112,1),("walk",64,1.5),("rage",52,2.1)):
        c=a.clip(label,d,True)
        for t in range(0,d+1,d//4):
            q=sin(t/d*tau)
            c.key(t,top=pose((3*q*r,6*q*r,-4*q*r),(0,q*r,0)),
                  bough_l=bend(2,0,9*q*r),bough_r=bend(-3,0,6*q*r),
                  trunk=bend())
            for j in range(3):
                c.key(t,**{"fruit_"+str(j):rise(q*r*(1 if j!=1 else -1))})
        for dt,k in [(-4,1),(0,.13),(4,1)]:
            c.key(d//2+dt,eyes=size((1,k,1)))
        if label=="rage":
            temper(c,8,38)
    c=a.clip("spawn",62)
    c.key(0,trunk=size((.6,.06,.6)),top=size(.2))
    c.key(24,"out",trunk=size((.84,1.15,.84)),top=size(.91))
    c.key(37,trunk=size((1.08,.89,1.08)),top=size(1.17))
    c.key(49,top=size(.94))
    c=a.clip("hurt",20)
    c.key(4,"out",top=bend(8,-18,12),trunk=size((1,.86,1)),eyes=size((1,.15,1)))
    c.key(9,top=bend(-4,11,-9),trunk=size((.95,1.05,1)))
    c=a.clip("down",58)
    c.key(9,top=bend(13,-15,20),eyes=size((1,.15,1)))
    c.key(23,trunk=size((1.2,.63,1.2)),top=bend(-13,23,-18))
    c.key(34,"in",trunk=size((1.25,.33,1.25)),top=bend(17,-20,13))
    c.key(40,trunk=size((1,.46,1)))
    c.key(58,trunk=size((.86,.08,.86)))
    for label in ("drop","rise"):
        up=label=="rise"
        c=a.clip(label,68,release=29)
        # Lift branches for the downward rain. Press them close to the soil
        # when the fruit is going to spring out of the ground.
        for t,v in [(8,-.3),(21,.99),(26,1),(30,-.7),(40,.32),(53,-.12)]:
            c.key(t,top=pose((-14*v,0,4*v),(0,(-3 if up else 3)*v,0)),
                  trunk=size((1+.08*v,1+(-.13 if up else .05)*v,1)),
                  bough_l=bend(0,0,(52 if up else -42)*v),
                  bough_r=bend(0,0,(-52 if up else 42)*v))
        temper(c,25,43)
        for j,x in enumerate((-13,0,13)):
            y=37 if x else 46
            part="fruit_"+str(j)
            if up:
                steps=[(0,0,1),(9,-1,.06),(14,-y+4,.01),(25,-y+4,1.12),(29,-y+8,1.15),
                       (39,4,1.1),(46,9,.01),(50,0,.01),(62,0,1)]
            else:
                steps=[(0,0,1),(21,2,1.18),(29,5,1.37),(39,12-y,1.21),
                       (44,4-y,1),(48,3-y,.01),(50,0,.01),(60,0,1)]
            for t,h,k in steps:
                forward=11 if (14 if up else 29)<=t<=48 else 0
                c.key(t,**{part:pose((.72*h,0,h),(0,h,forward),k)})
    a.save()


def roller():
    a=Rig("roller",2)
    ball=a.form("ball",0,16,0)
    ball.orb("c",(0,16,0),16)
    x,y,z=COORD
    ball.mark("b",y<10+.19*x,paint=True)
    ball.mark("H",y>=24+.27*x,paint=True)
    ball.orb("v",(-7,25,11),(2.5,1.7,1.8))
    face(a,"ball",18,14.7)
    leaf=a.form("leaf",0,30,0,"ball")
    leaf.line("E",(0,29,0),(3,33,0),1.9,1.3)
    leaf.path("B",[(2,32,2),(-5,32,4),(-12,29,2)],[1.7,2.55,1.24])
    leaf.line("C",(-2,32,6),(-8,31,4),1.36)
    alarm=a.form("alarm",0,13,15,"ball",True)
    alarm.orb("D",(0,13,15.5),(3.14,3.4,1.62))
    alarm.orb("t",(0,11.5,16.8),(1.9,1.4,1.12))
    alarm.line("K",(9,22,12),(10,19,12),1.16,1.92)
    for s,n in SIDES:
        # A peel rib opens like a jettisoned armour plate when the fruit is wedged.
        plate=a.form("plate_"+n,12*s,16,0,"ball")
        plate.mark("F",((x*x+(y-16)**2+z*z)<=16.15**2) & (s*x>11) & (abs(y-16)<10))
        plate.mark("E",(z>3)&(s*x>12),paint=True)
        plate.mark("G",((abs(y-16)>7)|(s*x<13))&(z>0),paint=True)
        plate.path("F",[(9*s,24,9),(12*s,19,9),(12*s,13,9),(9*s,8,9)],1.5)
        plate.orb("L",(s*12,16,10),1.95)
        for j in (0,1):
            h=22 if j else 11
            hand=a.form("hand_"+n+str(j),s*10,h,5,"ball",True)
            hand.line("q",(s*10,h,5),(s*18,h,8),2.8,2.25)
            hand.orb("u",(s*16,h,8),(2.4,3.5,3.5),3)
            hand.orb("e",(s*18,h,9),(1.42,3.5,3.55),4)
            hand.orb("v",(s*21,h,9),(3.4,2.9,2.5),3)
            hand.orb("w",(s*21,h,10),(3.32,2.89,2.3),3)
            hand.line("w",(s*20,h+1,10),(s*19,h+4.5,11),1.65,1.48)
            for dy in (-2.3,0,2.1):
                tip=26.3 if dy==0 else 24.6
                hand.line("w",(s*22,h+dy,10),(s*tip,h+dy*1.38,10),1.55,1.46)
    for label,d in (("idle",96),("rage",48)):
        c=a.clip(label,d,True)
        for t in range(0,d+1,d//4):
            q=sin(t/d*tau)
            c.key(t,ball=pose((q*4,q*12,q*2),(0,-abs(q),0),(1+.04*abs(q),1-abs(q)/16,1)),
                  leaf=bend(7*q,6*q,q*17))
        for dt,k in [(-4,1),(0,.08),(4,1)]:
            c.key(d//2+dt,eyes=size((1,k,1)))
        if label=="rage":
            temper(c,11,36)
    c=a.clip("walk",48,True)
    c.stride=16*tau
    c.key(0,leaf=size(.05),eyes=size(0),grin=size(0),frown=size(1))
    c.key(48,"linear",ball=bend(0,0,-360))
    c=a.clip("roll",84,release=18)
    c.key(8,ball=pose((0,0,12),(0,-1.9,0),(1.08,.875,1)))
    c.key(18,ball=pose((0,0,0),(0,0,0),1))
    c.key(66,"linear",ball=pose((0,0,-360),(0,0,0),1))
    c.key(71,ball=pose((0,0,-371),(0,-1.15,0),(1.07,.925,1)))
    c.key(84,ball=bend(0,0,-360))
    for t,r in [(11,1),(17,.05),(66,.05),(76,1.23)]:
        c.key(t,leaf=size(r))
    temper(c,15,70)
    c=a.clip("hurt",22)
    c.key(4,"out",ball=pose((5,-8,-12),(0,-1.6,0),(1.1,.9,1)),eyes=size((1,.13,1)))
    c.key(10,ball=bend(0,7,8),leaf=bend(0,11,24))
    c=a.clip("spawn",58)
    c.key(0,ball=pose((0,0,270),(0,24,0),.22))
    c.key(22,"in",ball=pose((0,0,-4),(0,-4,0),(1.14,.75,1)))
    c.key(32,"out",ball=pose((0,0,-15),(0,8,0),1))
    c.key(43,"in",ball=pose((0,0,4),(0,-1.8,0),(1.12,.89,1)))
    c=a.clip("down",56)
    c.key(6,ball=pose((0,-12,11),(0,3,0)))
    c.key(16,ball=pose((0,13,-8),(0,-4.87,0),(1.16,.69,1)),eyes=size((1,.09,1)))
    c.key(24,ball=pose((0,-7,12),(0,1,0)))
    c.key(40,"in",ball=pose((0,14,-2),(0,-12,0),(1.2,.25,1)))
    c.key(56,ball=pose((0,0,-3),(0,-15,0),.05))
    for s,n in SIDES:
        c.key(29,**{"plate_"+n:pose((2,16,-s*43),(s*3,3,4))})
        c.key(47,**{"plate_"+n:size(0)})
    c=a.clip("stuck",48,True,release=8)
    for t in range(0,49,3):
        phase=t*tau/48
        wobble=sin(phase*2)
        c.key(t,ball=pose((0,4*wobble,7*wobble),(0,1+wobble,0),(1.04,.96,1)),
              leaf=bend(0,0,-18*wobble),grin=size(0),eyes=size((1,1+.15*wobble,1)),
              alarm=size((1,1+.16*wobble,1)))
        for s,n in SIDES:
            c.key(t,**{"plate_"+n:size(.1)})
            for j in (0,1):
                q=sin(phase*3+(.85 if s<0 else 0)+j*1.15)
                angle=s*((34 if j else -11)+30*q)
                c.key(t,**{"hand_"+n+str(j):pose((q*14,-s*15,angle),(0,2,2),1.04)})
    c=a.clip("escape",56,release=24)
    c.key(0,alarm=size(1),grin=size(0))
    c.key(20,alarm=size(1),grin=size(0))
    c.key(29,alarm=size(0),grin=size(1))
    for t,y,k,r in [(0,1,.96,0),(9,1,.97,-9),(16,-3,.82,4),(24,10,1.09,11),
                    (31,16,1,-9),(42,-2,.88,3),(49,1,1.02,0)]:
        c.key(t,ball=pose((0,-r,r),(0,y,0),(2-k,k,1)))
        for s,n in SIDES:
            c.key(t,**{"plate_"+n:size(.1 if t<=24 else 1)})
            for j in (0,1):
                c.key(t,**{"hand_"+n+str(j):pose((0,-s*15,s*(j*42-18+r*1.75)),
                                                (0,2,2),1 if t<=31 else 0)})
    # Seat the smoothed rim and peel on the floor, keeping a constant centre
    # through a revolution even when the two armoured ribs touch down.
    for c in a.actions:
        c.key(0,root=rise(.39))
        c.key(c.end,root=rise(.39))
    a.save()


if __name__=="__main__":
    crown()
    roller()
