"""A double act with identical joints. The loose red nose survives both masks."""
from math import sin, cos, tau
import numpy as np

from forms import Form, COORD, PAL, save
from forest import pose, size, bend, rise
from timepieces import Rig, SIDES


def paint_nose(f):
    f.orb("V",(0,0,0),3.65)
    f.orb("t",(-1.2,1.4,2.85),1.13)
    f.orb("w",(-1.2,1.6,3.42),.87)


def bell(f,x,y,z):
    f.orb("y",(x,y,z),2.58)
    f.line("H",(x-1.67,y-1,z+1),(x+1.67,y-1,z+1),1.02)
    f.orb("L",(x,y-2.18,z),1.25)
    f.orb("0",(x-1,y+.85,z+1.8),1.13)


def puppet(a):
    x,y,z=COORD
    suit=a.form("coat",0,20,0)
    suit.orb("N",(0,17.3,0),(7.8,9.21,6.5),2.36)
    suit.mark("P",(x>0)^(y>16.2),paint=True)
    suit.mark("n",(y>15.5)&(y<17.5),paint=True)
    suit.orb("y",(0,16,6.4),(2.65,3.4,1.25),1.22)
    suit.orb("q",(0,16,7.8),(1.41,2.1,1.15),1.19)
    suit.orb("y",(0,20,6.2),1.41)
    suit.orb("w",(0,24.5,0),(11.9,2.9,8.6))
    # Pleated collar under the porcelain mask.
    for i in range(12):
        th=tau*i/12
        suit.line("S" if i%2 else "w",(3*cos(th),25,3*sin(th)),
                  (10*cos(th),22.5+1.35*cos(2*th),7.4*sin(th)),1.6,2.61)
    mask=a.form("mask",0,29,0,"coat")
    mask.orb("w",(0,34,0),(11.08,10.7,9.68),2.12)
    mask.mark("v",(z<-3)|(y>40),paint=True)
    mask.path("r",[(-4.9,30.1,7.57),(-3,28.8,8.26),(0,28.3,8.19),
                   (3,28.8,8.26),(4.9,30.1,7.57)],[1.19,1.23,1.31,1.23,1.19])
    mask.orb("M",(0,27.8,8.79),(1.91,.94,1.04))
    mask.orb("N",(0,42,0),(12.4,5.75,10.27))
    mask.mark("u",(x>0)&(y>40),paint=True)
    mask.orb("y",(0,40.4,0),(11.9,2.04,10.5))
    mask.orb("0",(0,40.4,10),(2.4,2.71,1.55),1.27)
    for s,n in SIDES:
        left=s<0
        ink="N" if left else "u"
        trim="^" if left else "@"
        # Curl back at one tip, dip the other forward.
        cap=a.form("cap_"+n,s*4,43,-1,"mask")
        knots=[(s*4,43,-1),(s*8,48,-1),(s*12,49+2*s,0),
               (s*15,46+3*s,1),(s*16,41+3*s,3)]
        cap.path(ink,knots,[5.73,5,3.97,2.5,1.21])
        cap.line(trim,(s*5,45,4),(s*9,49,3),1.24,1.02)
        tip=a.form("bell_"+n,*knots[-1],"cap_"+n)
        tip.line("y",knots[-1],(s*16,38+3*s,3),1.18)
        bell(tip,s*16,38+3*s,3)
        eye=a.form("eye_"+n,s*4.4,35,9,"mask")
        eye.orb(ink,(s*4.32,35,8.95),(3.19,5.09,2.31),1.19)
        eye.orb("j",(s*4.36,35,9.8),(1.84,3.13,1.39))
        eye.orb("w",(s*4.36-.45,36.2,11.16),.93)
        mask.orb("t",(s*7.33,32.65,7.08),(1.83,1.32,1.19))
        arm=a.form("arm_"+n,s*7,21,0,"coat")
        arm.line(ink,(s*7,21,0),(s*12,16,2),2.91,2.18)
        arm.orb("y",(s*12,16,2),(3.08,2.13,2.95))
        arm.orb("S",(s*13,13.5,3),(3.11,3.42,3.34))
        arm.orb("w",(s*11.83,14,5.39),1.65)
        foot=a.form("boot_"+n,s*4.2,11,0,"coat")
        foot.line("n",(s*4,11,0),(s*5,5,.7),2.47)
        foot.orb("y",(s*5,6,1),(3.05,1.43,2.97))
        foot.path(ink,[(s*5,4,1),(s*7,3,3),(s*10,3.5,5),(s*11,5.2,5.7)],
                  [3.23,2.89,1.71,1.18])
        foot.orb("0",(s*11,5.7,6),1.38)
    nose=a.form("nose",0,32.5,11,"mask")
    nose.orb("V",(0,32.5,11),3.65).orb("t",(-1.18,34,13.89),1.15)
    nose.orb("w",(-1.17,34.22,14.42),.96)
    paint_nose(a.form("last",0,0,0,None,True))
    for i,ink in enumerate(("M","y","u")):
        ball=a.form("ball_"+str(i),0,0,0,None,True)
        ball.orb(ink,(0,0,0),4.15)
        ball.mark("w",abs(y-x*.62)<.93,paint=True)
        ball.orb("w",(-1,1.4,2.54),1.02)
    plaque=a.form("law",0,0,0,None,True)
    plaque.orb("y",(0,0,0),(7.37,10.6,1.3),9)
    plaque.orb("w",(0,0,.89),(6.12,9.26,1.17),8)
    plaque.orb("m",(0,0,-.87),(6.12,9.26,1.17),8)
    plaque.orb("0",(0,0,-1.93),(4.03,6.37,1.17),1.11)
    plaque.path("N",[(-3,3,2),(-2,5,2),(2,5,2),(3,2,2),(0,-.8,2),(0,-2,2)],1.34)
    plaque.orb("M",(0,-6,2),1.58)
    for i in (-1,1):
        spark=a.form("ray_"+("l" if i<0 else "r"),0,0,0,None,True)
        spark.cross("0",(0,0,0),4.83,1.14)


def build():
    a=Rig("joker_color",1.31)
    puppet(a)
    play(a)
    a.save()
    a.name="joker_plain"
    # Print the same geometry in six greys. Only the final detached nose
    # retains pigment. The warning UI is drawn separately.
    convert=np.zeros(len(PAL)+1,np.uint8)
    for ink,base in [(":","jn"),("=","NmPqr"),("?","MVu"),("*","HL"),
                     ("[","y^@tv"),("]","0Sw")]:
        for p in base:
            convert[PAL.index[p]]=PAL.index[ink]
    for n,f in a.parts.items():
        if n!="last":
            gray=convert[f.grid]
            assert np.array_equal(f.grid!=0,gray!=0),n
            f.grid=gray
    a.save()
    nose=Form()
    paint_nose(nose)
    save("red_nose",[nose],"Pin the centre to the last surviving colour.")


def wink(c,t,side):
    for off,h in [(-4,1),(0,.14),(4,1)]:
        c.key(t+off,**{"eye_"+side:size((1,h,1))})


def point(c,t,left,right):
    c.key(t,arm_l=bend(0,0,-left),arm_r=bend(0,0,right))


def gleam(c,t,span,r,x=0,y=30):
    for s,n in SIDES:
        c.key(t,**{"ray_"+n:pose((0,0,s*span*3),(x+s*span,y,16),r)})


def play(a):
    for action,d in [("idle",112),("walk",44),("rage",56)]:
        c=a.clip(action,d,True)
        for j in range(9):
            t=d*j//8
            phase=tau*j/8
            b=sin(phase)
            u=1-cos(phase*2)
            if action=="walk":
                c.key(t,coat=pose((0,12+b*4,-6+b*3),(0,8+u*1.5,0)),
                      mask=bend(2*b,7,7*b))
                point(c,t,-14+26*b,18-26*b)
                c.key(t,boot_l=bend(0,0,-15+b*25),boot_r=bend(0,0,15-b*25))
            elif action=="rage":
                c.key(t,coat=rise(1+u*1.63),mask=bend(-3,5*b,12*b),
                      nose=size(1+u*.19))
                point(c,t,113+22*b,113-22*b)
                gleam(c,t,18+b*2,.54+u*.15,y=32+4*b)
            else:
                c.key(t,coat=rise(.53*u),mask=bend(0,4*b,6*b))
                point(c,t,6*b,4-6*b)
            for s,n in SIDES:
                c.key(t,**{"cap_"+n:bend(0,4*b,s*5*sin(phase*2)),
                           "bell_"+n:bend(0,0,-s*16*cos(phase*2))})
        wink(c,d//2,"l")
        if action!="idle":
            wink(c,d//2,"r")
    c=a.clip("spawn",61)
    for t,h,r,k in [(0,17,-270,0),(14,27,-150,.64),(26,19,-25,1),
                    (34,-3,0,(1.17,.79,1)),(43,6,4,1.06),(52,2,0,1)]:
        c.key(t,coat=pose((0,r,r*.38),(0,h,0),k))
    point(c,27,121,121)
    point(c,43,58,58)
    c.key(34,mask=bend(18),cap_l=bend(0,0,16),cap_r=bend(0,0,-16))
    wink(c,36,"r")
    wink(c,36,"l")
    c=a.clip("hurt",25)
    c.key(5,"out",coat=pose((-10,-8,3),(0,5,-3)),mask=bend(-10,0,11),
          nose=size((1.29,.8,.63)))
    c.key(12,mask=bend(6),nose=size(.86))
    point(c,5,79,80)
    wink(c,6,"l")
    wink(c,6,"r")
    c=a.clip("joker_rule",62,release=31)
    c.key(12,coat=rise(2),mask=bend(0,14,-11))
    point(c,9,26,-37)
    point(c,23,7,80)
    point(c,31,58,88)
    point(c,46,34,82)
    for t,x,y,roll,yaw,r in [(3,10,16,-15,180,0),(12,15,21,23,180,.79),
                              (21,22,33,-8,180,1),(25,22,35,0,90,1),
                              (31,22,32,0,0,1.19),(37,22,33,0,0,1),
                              (46,22,33,0,0,1),(55,15,22,-32,0,0)]:
        c.key(t,law=pose((0,yaw,roll),(x,y,14),r))
    gleam(c,27,5,0,x=22,y=39)
    gleam(c,32,10,1,x=22,y=40)
    gleam(c,43,16,0,x=22,y=42)
    c.key(32,mask=bend(0,12,9))
    wink(c,36,"l")
    c=a.clip("joker_juggle",67,release=28)
    # The cascade alternates hands. The loose balls leave on beats 28, 36, 44.
    for i in range(3):
        side=(-1)**i
        for t in range(0,26,2):
            u=t/24
            h=25+4*43*u*(1-u)
            c.key(4+i*8+t,"linear",**{"ball_"+str(i):pose((0,0,side*360*u),
                  (side*20*(u*2-1),h,17),min(1,t*.38))})
        c.key(29+i*8,"step",**{"ball_"+str(i):size(0)})
    for t in range(4,47,4):
        q=cos((t-4)*tau/16)
        point(c,t,65+22*q,65-22*q)
        c.key(t,coat=rise(2+.7*q),mask=bend(-11,12*q,-5*q))
    point(c,52,21,43)
    c=a.clip("joker_wild",76,release=27)
    point(c,9,93,93)
    point(c,20,-39,-39)
    for t,roll,h,k in [(9,-9,4,1),(17,38,10,.82),(24,145,12,.25),
                       (27,180,13,0),(56,180,13,0),(67,336,9,1.07),(76,360,0,1)]:
        c.key(t,coat=pose((0,roll,roll),(0,h,0),k))
    gleam(c,12,18,0)
    gleam(c,26,4,1.76)
    gleam(c,42,20,.88)
    gleam(c,65,25,0)
    c=a.clip("joker_swap",48,release=24)
    point(c,12,124,15)
    point(c,37,15,124)
    for t,u,h in [(8,-.17,3),(16,.47,9),(23,1,13),(25,1,13),(32,.47,9),(40,-.17,3)]:
        c.key(t,coat=pose((0,90*u,-16*u),(0,h,0),(1-u,1+.43*u,1-u)))
    c=a.clip("joker_last",55,release=26)
    c.key(10,coat=rise(4),mask=bend(-7),nose=size(1.23))
    point(c,12,122,122)
    for t,x,y,r in [(16,0,36,0),(24,0,35,0),(26,0,34,1.36),(33,0,38,1.72),
                    (43,0,29,1.21),(51,0,31,1.5),(55,0,31,1.5)]:
        c.key(t,last=pose(p=(x,y,14),s=r))
    c.key(25,nose=size(1.36))
    c.key(26,"step",nose=size(0))
    c.key(55,nose=size(0))
    c.key(26,coat=pose((0,0,0),(0,2,0),1))
    c.key(39,coat=pose((0,168,18),(0,11,0),0))
    c.key(55,coat=size(0))
    c=a.clip("down",56,release=15)
    for t,r in [(0,1.5),(8,1.13),(14,2.5),(17,0)]:
        c.key(t,coat=size(0),last=pose(p=(0,31,14),s=r))
    gleam(c,10,0,0)
    gleam(c,16,8,2.35)
    gleam(c,35,26,.87)
    gleam(c,49,37,0)
    for i in range(3):
        for t in range(14,55,4):
            u=(t-14)/40
            c.key(t,"linear",**{"ball_"+str(i):pose((0,0,360*u),
                  ((i-1)*31*u,31+4*(14-6*(i%2))*u*(1-u)-26*u*u,15),
                  min(1,u*13,(1-u)*3))})


if __name__=="__main__":
    build()
