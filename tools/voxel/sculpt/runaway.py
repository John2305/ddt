"""The door on running shoes and two pennants blowing in opposite directions."""
import math
from forms import Form, COORD, clip, save, tr


def door():
    x,y,z=COORD
    frame=Form("frame")
    arch=x*x+(y-25)**2
    frame.mark("F",((abs(x)<14)&(y<25)&(y>0)|(arch<14**2))&(abs(z)<4))
    frame.mark("G",(abs(z)>2.1)&(y>2),paint=True)
    frame.mark("E",(abs(x)<11)&((y<25)|(arch<11**2))&(z>0),paint=True)
    frame.mark("q",(abs(x)<10)&((y<25)|(arch<10**2))&(z>0)&(y>1),paint=True)
    frame.orb("g",(0,8,4),(8,5,1.4),5)
    frame.orb("u",(0,8,5),(6.8,4,1.2),4)
    frame.orb("g",(0,25,4),(8,8.2,1.4))
    frame.ring("L",(0,25,5),6.6,1.2)
    frame.mark("W",(abs(x)+abs(y-25)<5.5)&(z>4)&(z<7))
    frame.orb("E",(7,15,4),(2.8,4,1.4))
    frame.orb("y",(7,16,6),2.56)
    frame.orb("W",(6,17,7),1.21)
    for j in [6,19]:
        frame.orb("z",(-11,j,4),(2.5,1.34,1.38),5)
    face=Form("surprise",(0,24,7),"frame",True)
    for s in (-1,1):
        face.orb("w",(s*4,24,7),(4.2,5.5,2.4))
        face.orb("j",(s*4+1,24,9),(2,3.2,1.85))
    face.orb("r",(0,16,6),(2.33,2.9,1.55))
    parts=[frame,face]
    for k in ("near","far"):
        foot=Form(k,(0,3,0),hidden=True)
        foot.orb("a",(2,1.4,0),(6,1.45,3.1),5)
        foot.orb("c",(2,3,0),(6,2.25,3.35),3)
        foot.orb("v",(5,3,0),(2.95,2.12,3.35),3)
        foot.orb("L",(0,5,0),(3.13,1.28,3.1),4)
        sock=Form(k+"_sock",hidden=True)
        sock.line("w",(0,0,0),(0,8,0),1.81)
        parts.extend([foot,sock])
    idle=[(0,{"frame":tr(scale=1)}),(48,{"frame":tr(scale=(1,1.018,1))}),(96,{"frame":tr(scale=1)})]
    hurt=[(0,{"frame":tr((0,0,0),(0,0,0),1)}),(5,{"frame":tr((0,2,0),(0,-12,6),(.98,.8,1))}),
          (12,{"frame":tr((0,1,0),(0,7,-3),(1,1.08,1))}),(23,{"frame":tr((0,0,0),(0,0,0),1)})]
    down=[(0,{"frame":tr((0,0,0),(0,0,0),1)}),(8,{"frame":tr((0,2,0),(-14,0,0))}),
          (21,{"frame":tr((0,4,0),(-66,0,0))},"in"),
          (25,{"frame":tr((0,4,0),(-90,0,0))},"linear"),
          (32,{"frame":tr((0,4,0),(-76,0,0))}),(43,{"frame":tr((0,4,0),(-90,0,0))})]
    def race(t):
        # Two four-tick contacts per 40 cubes of travel. The other foot tucks up,
        # whips forward and touches down again before the second contact.
        lift=[10,9,12,16][(t//2)%4]
        p={"frame":tr((0,lift,0),(0,8,-10+4*math.cos(t*math.pi/8))),
           "surprise":tr(scale=1)}
        for j,k in enumerate(("near","far")):
            dx,h,r=[(5,0,0),(0,0,0),(-5,0,0),(-10,4,-22),(-12,10,-49),
                    (-3,6,-24),(8,7,10),(10,4,17)][(t//2+j*4)%8]
            p[k]=tr((dx,h,3-6*j),(0,0,r),1)
            dh=lift-h-2
            p[k+"_sock"]=tr((dx,h+4,3-6*j),(0,0,math.degrees(math.atan2(dx,dh))),
                            (1,math.hypot(dx,dh)/8,1))
        return p
    def prep(h,s=1,roll=0,stretch=1):
        p={"frame":tr((0,h,0),(0,0,roll),(1,stretch,1)),"surprise":tr(scale=s)}
        for j,k in enumerate(("near","far")):
            p[k]=tr((5-17*j,9*j,3-6*j),(0,0,-49*j),s)
            p[k+"_sock"]=tr((5-17*j,3+9*j,3-6*j),(0,0,27-89*j),s)
        return p
    walk=[(t,race(t),"linear") for t in range(0,17,2)]
    run=[(0,prep(0,0)),(7,prep(0,0,0,.89)),(12,prep(5,.77,11,1.08))]
    leap=prep(16,1,6)
    leap.update(near=tr((10,5,3),(0,0,13),1),near_sock=tr((10,8,3),(0,0,43),1.84),
                far=tr((-15,6,-3),(0,0,-19),1),far_sock=tr((-15,9,-3),(0,0,-58),2.17))
    run.append((16,leap))
    run.extend((20+t,race(t),"linear") for t in range(0,65,2))
    run.extend([(90,prep(10,1,18)),(96,prep(3,.38,-6,.82)),(100,prep(0,0,0,1.08)),(107,prep(0,0))])
    save("door",parts,"Face +Z. Travel four units right from 20 through 84.",[
        clip("idle",96,idle,True),clip("walk",16,walk,True,stride=40),
        clip("hurt",23,hurt),clip("down",43,down),clip("run",107,run,release=20)])


def pennant(fake):
    s=-1 if fake else 1
    base=Form("base")
    base.orb("z",(0,2,0),(4.8,2.1,4.8),4)
    base.orb("L",(0,5,0),(3,2.2,3))
    pole=Form("pole",(0,5,0))
    pole.line("H",(0,5,0),(0,37,0),1.63)
    pole.orb("y",(0,37,0),(3.42,3.42,3.42))
    pole.orb("W",(-1,38,2),1.36)
    x,y,z=COORD
    a=x*s
    b=abs(y-25)
    cloth=Form("cloth",(0,25,0),"pole")
    cloth.mark("u",(a>1)&(a<18)&(b<8.5-.064*a)&(abs(z)<2))
    cloth.mark("q",(b>5.4)|(a<4),paint=True)
    for i in range(5):
        t=math.tau*i/5
        cloth.line("w",(10*s,25,2),(s*(10+4.6*math.sin(t)),25+4.6*math.cos(t),2),2.61,1.16)
    tip=Form("tip",(16*s,25,0),"cloth")
    tip.mark("u",(a>16)&(a<21+b*.88)&(b<8.5-.064*a)&(abs(z)<2))
    tip.mark("q",b>5.4,paint=True)
    parts=[base,pole,cloth,tip]
    def pose(w=0,bend=0,squash=1,open_angle=0,show=0):
        p={"pole":tr(rot=(0,0,s*bend),scale=(1,squash,1)),
           "cloth":tr(rot=(0,s*w*17,s*(4*w+open_angle))),
           "tip":tr(rot=(0,-s*w*34,-s*w*9))}
        if bend>30:
            # The loose fabric folds over the pole as it falls.
            p["cloth"]=tr(rot=(0,s*w*17,-s*(bend-9)),scale=(.8,.58,1))
            p["tip"]=tr(rot=(0,-s*w*24,-s*19))
        if fake:
            p["teeth"]=tr(scale=(1,show,1))
            p["jaw"]=tr(rot=(0,0,open_angle),scale=show)
        return p
    idle=[(t,pose(v)) for t,v in [(0,.4),(12,1),(26,-.7),(37,.5),(53,-1),(66,.4)]]
    actions=[clip("idle",66,idle,True),
             clip("hurt",24,[(0,pose()),(4,pose(-1,18,.7),"out"),(12,pose(1,-6,1.08)),(24,pose())]),
             clip("down",40,[(0,pose()),(8,pose(-.75,-13)),(23,pose(1,81,.95),"in"),
                              (29,pose(-.6,64,.83)),(40,pose(0,81,.83))])]
    if fake:
        top=Form("teeth",(-12,18,0),"cloth",True)
        jaw=Form("jaw",(-1,18,0),"pole",True)
        jaw.line("r",(-1,18,0),(-24,18,0),2.45)
        jaw.line("M",(-3,18,2),(-22,18,2),1.28)
        for k in range(4):
            u=-4-6*k
            top.line("w",(u,19,0),(u,13,0),2.32,.94)
            jaw.line("w",(u-2,19,0),(u-2,24,0),2.31,.91)
        parts.extend([top,jaw])
        actions.append(clip("bite",52,[(0,pose()),(9,pose(.25,11,.9,4,.38)),
            (18,pose(0,-7,1,29,1)),(23,pose(0,-7,1,29,1)),
            (28,pose(0,12,.88,11,1),"in"),(33,pose(0,6,1,18,1)),
            (37,pose(0,11,.92,10,1)),(45,pose(.5,0,1,4,.55)),(52,pose())],release=28))
    save("flag_false" if fake else "flag",parts,"Pole at ground origin. Face +Z.",actions)


if __name__=="__main__":
    door()
    pennant(False)
    pennant(True)
