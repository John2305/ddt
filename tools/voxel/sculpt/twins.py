"""Paired temple guardians. The ochre twin raises a weight, the blue one a lock."""

from pathlib import Path
import numpy as np

from forest import (A, X, Y, Z, ASSETS, SIDES, Figure, gait, bend, pose, rise, size)


def emblem(p, old, h, z, large):
    """Inlaid lead arrow or a separate loop, brass body and dark keyhole."""
    if old:
        if large:
            p.tube("X",(0,h+9,z,2.7),(0,h-4,z,2.7))
            p.add("X",(A<6)&(Y<=h-1)&(A<(Y-h+11)*.76)&(abs(Z-z)<2))
        else:
            p.tube("y",(0,h+3.75,z,1.2),(0,h-.25,z,1.2))
            p.add("y",(A<4)&(Y<=h)&(A<(Y-h+5)*1.08)&(abs(Z-z)<1.55))
        return
    if large:
        p.add("I",(np.hypot(X,Y-h-4)-4.8)**2+(Z-z)**2<1.8**2)
        p.orb("y",0,h-4,z+.5,7,5.9,2.7,5)
        p.orb("j",0,h-3,z+3,2.4,2.4,1.4)
        p.tube("j",(0,h-3,z+3,1.3),(0,h-7,z+3,1.3))
    else:
        p.add("K",(np.hypot(X,Y-h-1.5)-2.25)**2+(Z-z)**2<1.26**2)
        p.orb("y",0,h-1.7,z+.4,3.7,2.75,1.8,4)
        p.orb("j",0,h-1.5,z+2,1.1,1.65,1.2)


def guardian(old):
    name="elder" if old else "younger"
    f=Figure(name,"Twin guardian. Present at 52 degrees and reflect for leftward travel.",1.5)
    stone,shade,light,metal,lining=("8","7","9","y","z") if old else ("f","e","i","K","P")
    shoulder,cheek,half,arm = (21,32,11,12) if old else (18,28,10,10)
    body=f.part("body",(0,8,0))
    body.orb(shade,0,11,0,half-1.5,4.8,6.2,3.6)
    body.paint(lining,(Y>=10)&(Y<12))
    body.orb(stone,0,shoulder-3,0,half,7 if old else 6,7.5,4)
    body.paint(light,Y>shoulder)
    body.orb(shade,0,shoulder-3,6.5,5.5,5.1,2.4,4)
    emblem(body,old,shoulder-3,9,False)
    head=f.part("head",(0,cheek-8,0),"body")
    head.orb(stone,0,cheek,0,half,9.7 if old else 9,8.1,4.3)
    head.paint(light,Y>cheek+7)
    head.orb(shade,0,cheek-1.5,7,half-1,4.2,2.7,4)
    head.tube("4" if old else "T",(-3.6,cheek-6,8,1.2),(3.6,cheek-6,8,1.2))
    head.add(metal,(A+abs(Y-cheek-6)<4.85)&(abs(Z-8)<2))
    head.add("g",(A+abs(Y-cheek-6)<2.7)&(abs(Z-10)<1))
    gaze=f.part("gaze",(0,cheek-2,9),"head")
    feet=[]
    for s,k in SIDES:
        head.tube("9",(s*5,cheek+6,0,3.7),(s*(half-2),cheek+9,-1,2.65),
                  (s*half,cheek+(12 if old else 11),-1,1.2))
        head.orb(metal,s*(half-.4),cheek-1,-.5,2.5,4.2,4.5,3)
        head.tube(metal,(s*2.4,cheek+.1,10,1.25),(s*7.7,cheek+2.2,9.7,1.44))
        gaze.orb(metal,s*4.5,cheek-2,10.7,2.37,2.22,1.7)
        gaze.orb("w",s*4.5-.4,cheek-1.5,12,1.1,1.05,1.2)
        foot="foot_"+k
        feet.append((s,foot))
        leg=f.part(foot,(s*5,6,0))
        leg.orb(shade,s*5,6,0,3.6,5,4,3)
        leg.orb(stone,s*5,3.45,1.2,4.45,3.45,6.1,4)
        leg.paint(shade,Y<1.8)
        leg.orb(lining,s*5,5,6.5,2.5,1.05,1.1)
        hand=f.part("arm_"+k,(s*arm,shoulder,0),"body")
        hand.orb(shade,s*arm,shoulder-3,0,3.1,6,3.2)
        hand.orb(stone,s*arm,shoulder,0,4.7 if old else 4,4.1,5,3.3)
        hand.paint(light,Y>shoulder+2)
        hand.tube(metal,(s*(arm-2),shoulder-1,4,1.2),(s*(arm+2),shoulder+1,4,1.2))
        if old:
            hand.orb(shade,s*(arm+1),shoulder+.5,0,5,3,6,3)
            hand.orb("G",s*(arm+1),shoulder+1,0,5.35,1.1,6.1,3)
        y=shoulder-(10 if old else 9)
        hand.orb(stone,s*(arm+1),y,1,5 if old else 4.2,5,5.45,4)
        hand.paint(lining,(Y>y+1)&(Y<y+4))
        hand.paint(metal,(Y>y+2)&(Y<y+4))
        hand.orb(light,s*(arm-2),y+.5,5.1,1.9,2.6,1.7)
        for j in [-1,1]:
            hand.orb(shade,s*(arm+1)+j*1.85,y-.6,6,1.35,2,1)
    if old:
        b=f.part("boulder",(0,0,0),hidden=True)
        b.orb("7",0,0,0,6.9,6.25,6.5,3)
        b.paint("8",Y>2)
        b.add("G",(abs(np.hypot(X,Y)-6.8)<1.15)&(abs(Z)<1.5))
        b.tube("T",(-4,1,5,1.15),(-3,3,5,1.18),(1,3,5,1.13))
        b.tube("D",(4,3,5.8,1.1),(2,0,6,1.1),(4,-2,6,1.05))
    else:
        for i in range(3):
            b=f.part("pebble_"+str(i),(0,0,0),hidden=True)
            b.orb("8",0,0,0,3.45,3.3,3.25,3)
            b.paint("T",Y>1.5)
            b.tube("7",(1,2,2,1.05),(0,0,3,1.1),(1,-2,2,1.05))
    ward=f.part("ward",(0,0,0),hidden=True)
    ward.orb(shade,0,0,0,5.3,6.2,2.8,4)
    for s,k in SIDES:
        ward.orb(metal,0,6*s,0,6.8,1.5,3.7,4)
    emblem(ward,old,0,3,False)
    aid=f.part("aid",(0,0,0),hidden=True)
    aid.add("R",((A<2)&(abs(Y)<7)|(A<7)&(abs(Y)<2))&(abs(Z)<2))
    aid.paint("Q",Z>0)
    motions(f,feet,old)
    return f


def motions(f,feet,old):
    c=f.clip("idle",117 if old else 93,True)
    if old:
        # One heavy knuckle taps the opposite palm, followed by a watchful turn.
        c.key(24,body=rise(.55),head=bend(-3),arm_l=bend(-14),arm_r=bend(-11))
        c.key(41,arm_l=bend(-52,43),arm_r=bend(-60,-43),head=bend(6))
        c.key(48,arm_l=bend(-63,48),arm_r=bend(-66,-48),body=rise(-.65))
        c.key(56,arm_l=bend(-52,43),arm_r=bend(-60,-43),head=bend(5))
        c.key(63,arm_l=bend(-63,48),arm_r=bend(-66,-48),body=rise(-.75))
        c.key(80,arm_l=bend(2),arm_r=bend(4),head=bend(-3,-16),body=rise(.35))
    else:
        c.key(18,head=bend(2,7,-9),body=bend(0,4,-3),arm_l=bend(-21),arm_r=bend(-3))
        c.key(34,head=bend(-1,-16,5),body=bend(0,-6,3),arm_l=bend(-1),arm_r=bend(-17))
        c.key(52,head=bend(11,-12,8),arm_l=bend(-86,9,-9),arm_r=bend(8,0,8))
        c.key(61,head=bend(8,-12,3),arm_l=bend(-70,24,-11),arm_r=bend(2))
        c.key(77,head=bend(-2),arm_l=bend(7),arm_r=bend(-11))
    c.key(24,gaze=size(1))
    c.key(27,gaze=size((1,.12,1)))
    c.key(30,gaze=size(1))
    n=36 if old else 28
    c=f.clip("walk",n,True,12)
    gait(c,feet,12,2.7)
    for i in range(5):
        side=[1,0,-1,0,1][i]
        c.key(n*i//4,body=pose((3,5*side,-3*side),(0,(1-side*side)*1.1,0)),
              head=bend(-3,-4*side,2*side),arm_l=bend(22*side-5),arm_r=bend(-22*side-5))
    if old:
        c=f.clip("rock",67,release=36)
        c.key(9,body=pose((18,0,0),(0,-3,0)),head=bend(4),arm_l=bend(-16,29),arm_r=bend(-16,-29),
              boulder=pose((0,0,0),(0,6,12),0))
        c.key(17,body=pose((12,0,0),(0,-2,0)),head=bend(-11),arm_l=bend(-54,36),arm_r=bend(-54,-36),
              boulder=pose((-36,-21,0),(0,16,14),1))
        c.key(29,body=bend(-11),head=bend(-3),arm_l=bend(-113,34),arm_r=bend(-113,-34),
              boulder=pose((-69,-33,0),(0,29,10),1.05))
        c.key(35,"in",body=bend(4),head=bend(-13),arm_l=bend(-88,23),arm_r=bend(-88,-23),
              boulder=pose((-103,-49,0),(0,27,17),1))
        c.key(36,"step",boulder=size(0))
        c.key(41,"out",body=bend(15),arm_l=bend(-62,11,-8),arm_r=bend(-62,-11,8),head=bend(-7))
        c.key(53,body=bend(-3),head=bend(5),arm_l=bend(7),arm_r=bend(7))
    else:
        c=f.clip("triple",62,release=21)
        c.key(10,body=bend(-8,-8,-5),arm_l=bend(-94,-11),arm_r=bend(-77,-22),head=bend(-7,5))
        for i in range(3):
            part="pebble_"+str(i)
            c.key(6+i,**{part:pose((0,0,0),(-10+i*7,14,8),0)})
            # A suspended, staggered fan clears both forearms before the volley.
            c.key(15,**{part:pose((-30,0,0),((1,7,-1)[i],31-i*8,16),1)})
            t=21+9*i
            s=(-1)**i
            c.key(t-3,arm_l=bend(-108 if s>0 else -72,18),arm_r=bend(-72 if s>0 else -108,-18),
                  body=bend(-3,10*s,2*s),head=bend(-5,-7*s),**{part:pose((-58,0,0),(2,29 if i==0 else 24,17),1)})
            c.key(t-1,"in",**{part:pose((-116,0,0),(3,28,21),1)})
            c.key(t,"step",**{part:size(0)})
            c.key(t+2,"out",arm_l=bend(-72 if s>0 else -88,18),arm_r=bend(-88 if s>0 else -72,-18),
                  body=bend(8,-10*s,-4*s),head=bend(-11,6*s))
        c.key(50,body=bend(1),arm_l=bend(5),arm_r=bend(4),head=bend(2))

    c=f.clip("totem",62,release=34)
    c.key(9,body=rise(-1.8),head=bend(14),arm_l=bend(-46,34),arm_r=bend(-46,-34),
          ward=pose((0,-52,0),(0,14,10),0))
    c.key(23,body=bend(-7),head=bend(-4),arm_l=bend(-96,24),arm_r=bend(-96,-24),
          ward=pose((0,-52,0),(0,24,13),1.14))
    c.key(28,body=bend(-10),head=bend(-6),arm_l=bend(-121,12),arm_r=bend(-121,-12),
          ward=pose((0,-52,0),(0,29,13),1.15))
    c.key(34,"in",body=pose((16,0,0),(0,-3,0)),head=bend(-4),arm_l=bend(-40,17),
          arm_r=bend(-40,-17),ward=pose((0,-52,0),(1,8,16),1))
    c.key(38,"out",ward=pose((0,-52,0),(1,0,16),0),head=bend(-12),body=rise(-.9))
    c.key(49,body=bend(-4),head=bend(-6),arm_l=bend(-6),arm_r=bend(-6))
    c=f.clip("revive",73,release=41)
    c.key(12,body=pose((11,0,0),(0,-2,0)),head=bend(10),arm_l=bend(-40,36),arm_r=bend(-40,-36),
          aid=pose((0,-52,0),(0,10,11),0))
    c.key(23,body=bend(5),head=bend(-6),arm_l=bend(-71,32),arm_r=bend(-71,-32),
          aid=pose((0,-52,0),(0,18,14),.9))
    c.key(35,body=bend(-5),head=bend(-8),arm_l=bend(-100,16,-24),arm_r=bend(-100,-16,24),
          aid=pose((0,-52,0),(0,29,15),1.42))
    c.key(41,body=bend(-8),head=bend(-13),arm_l=bend(-111,-8,-37),arm_r=bend(-111,8,37),
          aid=pose((0,-52,0),(2,34,18),1.42))
    c.key(52,"out",body=bend(-5),head=bend(-8),arm_l=bend(-77,-11,-18),arm_r=bend(-77,11,18),
          aid=pose((0,-52,0),(6,43,24),0))
    c.key(65,body=bend(2),head=bend(4),arm_l=bend(9),arm_r=bend(9))
    c=f.clip("hurt",24)
    c.key(5,"out",body=bend(-12,-8,7),head=bend(-12,-9,4),arm_l=bend(-36),arm_r=bend(-44),gaze=size((1,.23,1)))
    c.key(12,body=bend(5,3,-3),head=bend(1),arm_l=bend(8),arm_r=bend(8),gaze=size(1))
    fallen=dict(body=pose((0,0,0),(0,-3,0),(1,.55,1)),head=pose((17,0,9),(0,-3,2),(1,1.7,1)),
                arm_l=pose((-27,-24,-29),(0,0,0),(1,1.36,1)),
                arm_r=pose((-26,24,28),(0,0,0),(1,1.36,1)),gaze=size((1,.08,1)))
    c=f.clip("down",52)
    c.key(10,"out",body=bend(-7),head=bend(-15),arm_l=bend(-42),arm_r=bend(-56),gaze=size((1,.55,1)))
    c.key(26,"in",**fallen)
    c.key(32,body=pose((0,0,-3),(0,-2,0),(1,.61,1)),head=pose((5,0,4),(0,-2,1),(1,1.53,1)))
    c.key(43,**fallen)
    c=f.clip("recover",56)
    c.key(0,**fallen)
    c.key(11,gaze=size(1.17),head=pose((-5,0,2),(0,-3,1),(1,1.7,1)))
    c.key(25,"in",body=pose((6,0,0),(0,-2,0),(1,.75,1)),head=bend(4),arm_l=bend(-57),arm_r=bend(-57))
    c.key(37,"out",body=rise(1.2),head=bend(-12),arm_l=bend(-91,0,-20),arm_r=bend(-91,0,20),gaze=size(1))
    c.key(46,body=rise(-1),head=bend(12),arm_l=bend(8),arm_r=bend(8))
    c=f.clip("spawn",60)
    c.key(0,root=size((1,.001,1)),arm_l=bend(-33),arm_r=bend(-33),head=bend(18))
    c.key(26,"out",root=size((1,1.04,1)),arm_l=bend(-51),arm_r=bend(-51),head=bend(-13),body=rise(.6))
    c.key(33,"in",root=size(1),body=rise(-2.3),head=bend(12),arm_l=bend(7),arm_r=bend(7))
    c.key(48,body=rise(.5),head=bend(-6),arm_l=bend(-25),arm_r=bend(-25))
    c=f.clip("rage",48 if old else 36,True)
    for i in range(4):
        s=[1,0,-1,0][i]
        c.key(i*c.end//4,body=pose((5+s,5*s,0),(0,-.55-.75*s,0)),head=bend(3+5*s,-6*s),
              gaze=size((1.27,1.2+.22*s,1.23)),arm_l=bend(-49+14*s,21),arm_r=bend(-49-14*s,-21))


def pillar(old):
    name="totem_heavy" if old else "totem_lock"
    f=Figure(name,"Face forward. Keep the rune lit through the active turn.")
    ink="G" if old else "P"
    foot=f.part("plinth",(0,0,0))
    foot.orb("7",0,3,0,10.4,3,7.5,5)
    foot.paint(ink,Y>2)
    shaft=f.part("shaft",(0,5,0))
    shaft.orb("7",0,23.5,0,7.5,18.5,5.5,5)
    shaft.paint("8",(A>5)|(Y>37))
    for h in [9,38]:
        shaft.orb("v",0,h,0,8.45,1.5,6.2,5)
    crown=f.part("crown",(0,41,0))
    crown.orb(ink,0,43,0,10.4,3.7,7.7,5)
    crown.paint("L" if old else "I",Y>45)
    rune=f.part("rune",(0,24,6))
    emblem(rune,old,24,6.5,True)
    for s,k in SIDES:
        side=f.part("wing_"+k,(s*9,41,0))
        if old:
            side.tube("L",(s*9,41,0,1.4),(s*10,19,0,1.5))
            side.orb("H",s*10,19,0,3,4.5,4,4)
            side.paint("G",Y<18)
        else:
            side.tube("P",(s*7,41,0,1.6),(s*10,36,0,1.55),(s*10,11,0,1.55),(s*7,6,0,1.55))
            for dy in (-1,1):
                side.tube("K",(s*6,24+dy*6,0,1.7),(s*11.5,24+dy*13,0,1.35))
    c=f.clip("enter",32)
    c.key(0,root=size((.2,.001,.2)),rune=size(0))
    c.key(6,root=size((1.15,.17,1.15)),rune=size(0))
    c.key(17,"out",root=size((1,1.06,1)),rune=size(.45),wing_l=bend(0,0,-10),wing_r=bend(0,0,10))
    c.key(23,root=size((1,.97,1)),rune=size(1.18))
    c=f.clip("idle",85,True)
    c.key(24,rune=rise(1.4 if old else .45),wing_l=bend(0,0,-4),wing_r=bend(0,0,4))
    c.key(38,"in",rune=pose(p=(0,-1.6 if old else -.35,0),s=1.06),wing_l=bend(0,0,2),wing_r=bend(0,0,-2))
    c.key(47,"out",rune=rise(.1),wing_l=bend(0,0,-2),wing_r=bend(0,0,2))
    c=f.clip("break",36)
    c.key(8,shaft=bend(0,0,-5),rune=size(1.18),crown=rise(3),wing_l=bend(0,0,-9),wing_r=bend(0,0,9))
    c.key(15,rune=size(.001),shaft=bend(0,0,7),crown=pose((0,0,19),(3,1,0)),
          wing_l=pose((0,0,-12),(-4,-5,0)),wing_r=pose((0,0,12),(4,-5,0)))
    c.key(21,root=size(1),rune=size(0))
    c.key(31,root=size((.8,.15,.8)),shaft=bend(0,0,23),crown=pose((0,0,57),(13,-9,0)))
    c.key(36,root=size(0),rune=size(0))
    return f


if __name__=="__main__":
    for maker in (guardian,pillar):
        for old in (True,False):
            maker(old).save(Path(ASSETS))
