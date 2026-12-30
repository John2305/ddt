"""The last watch at the harbor. All creatures look to screen right."""
from math import sin, cos, tau

from forms import COORD
from timepieces import Rig, SIDES
from forest import pose, size, bend, rise


def whale():
    a=Rig("fog_whale",2.27)
    x,y,z=COORD
    back=a.form("mantle",3,15,0)
    back.orb("P",(10,17,0),(21,14,12.4),2.36)
    back.line("P",(-2,16,0),(-18,15,0),10,4.2)
    back.mark("h",(y>23+.1*x)&(x<16),paint=True)
    back.mark("J",(y>26+.1*x),paint=True)
    back.mark("I",(y<11.5+.12*x),paint=True)
    back.mark("e",(y<10+.034*x)&(x>8),paint=True)
    back.path("h",[(-3,24,0),(-9,27,0),(-14,27,0)],[4.28,3,1.21])
    back.ring("G",(7,30,0),3.4,1.25,1)
    back.orb("e",(7,30,0),(2.43,1,2.43))
    jaw=a.form("jaw",2,10,0,"mantle")
    jaw.orb("v",(10,9,0),(19.52,6.86,10.1),2.5)
    jaw.mark("S",x>0,paint=True)
    for k in range(4):
        jaw.mark("T",(abs(x-8-5*k-.03*(y-10)**2)<.83)&(y<11),paint=True)
    jaw.mark("r",y>11,paint=True)
    lip=a.form("lip",8,11,0,"mantle")
    for s,n in SIDES:
        lip.path("l",[(12,11,s*11.5),(20,11.6,s*10.9),(27,12.3,s*8.9),(30,13,0)],
                 [1.34,1.1,1.14,1.4])
        eye=a.form("eye_"+n,13,17,s*12,"mantle")
        eye.orb("d",(13,17,s*11.7),(3.65,3.93,1.69))
        eye.orb("j",(13.2,17.1,s*12.6),(2.96,3.49,1.63))
        eye.orb("w",(14,18.3,s*13.87),(1.32,1.44,1.31))
        back.orb("t",(9.4,13.6,s*12.3),(2.37,1.45,1.31))
        back.path("I",[(8,22.8,s*11.5),(12,24,s*11.24),(16,24.2,s*10.6)],
                  [1.11,1.36,1])
        fin=a.form("paddle_"+n,3,13,s*10,"mantle")
        fin.path("m",[(3,13,10*s),(-2,11,14*s),(-7,6,17*s),(-11,6,19*s)],
                 [3.15,4.18,2.65,1.17])
        fin.path("h",[(3,14,12*s),(-2,13,16*s),(-7,7.6,18*s)],
                 [2.13,2.29,1.14])
        for dx,dy,dz,r in [(-6,17,9.6,1.55),(-1.64,21.1,10.65,1.85),(-10,21,5.35,1.15)]:
            back.orb("I",(dx,dy,s*dz),r)
        crest=a.form("brow_"+n,13,21,s*11.5,"mantle",True)
        crest.line("X",(8,23,s*11.91),(16.2,20,s*13.11),1.24,1.55)
    tail=a.form("stock",-13,15,0,"mantle")
    tail.path("P",[(-11,15,0),(-20,16,0),(-24,21,0),(-24,23,0)],
              [5.6,4.35,3.25,3])
    tail.mark("T",(y<12)|((x<-22)&(y<18)),paint=True)
    fluke=a.form("fluke",-24,22,0,"stock")
    for s,n in SIDES:
        fluke.path("h",[(-24,22,0),(-24+s*4,24,s*2),(-24+s*7,28,s*4),
                        (-24+s*9,31,s*5)],[2.56,3.75,2.83,1.07])
        fluke.line("I",(-24+s*4,24,s*2+2),(-24+s*9,31,s*5),1.69,1.15)
    geyser=a.form("spout",7,30,0,"mantle")
    geyser.line("I",(7,30,0),(7,35,0),1.82,1.33)
    for s,n in SIDES:
        geyser.path("I",[(7,34,0),(7+s*3,37,s),(7+s*6,37,s),(7+s*8,35,s)],
                    [1.6,1.42,1.55,1.02])
        geyser.orb("S",(7+s*7,36.4,s+1),1.59)
        a.form("drop_"+n,7+s*9,34,s,"mantle").orb("K",(7+s*9,34,s),1.67)
    for i in range(4):
        f=a.form("fog_"+str(i),29,11,0,"mantle",True)
        f.orb("J",(29,11,0),(5.4,4.7,3))
        f.orb("T",(32,12,0),(3.92,4.9,4))
        f.orb("I",(26,11,0),3.4)
    for i in range(3):
        f=a.form("wake_"+str(i),0,0,0,None,True)
        f.path("J",[(-6,1,0),(1,2,0),(5,6,0),(6,11,0),(2,15,0)],
               [2.75,3.04,4.14,3,1.26])
        f.path("K",[(2,13,2),(5,13.5,2),(8,10,2),(10,4,2)],[1.77,2.55,2,1.73])
        f.orb("w",(0,15,2.4),1.86)
    whale_motion(a)
    a.save()


def blink(c,t):
    for i,h in [(t-4,1),(t,.13),(t+4,1)]:
        c.key(i,eye_l=size((1,h,1)),eye_r=size((1,h,1)))


def whale_motion(a):
    for label,d,k in [("idle",120,1),("walk",56,1.43),("rage",72,1.26)]:
        c=a.clip(label,d,True)
        for t in range(0,d+1,d//8):
            q=t/d*tau
            b=sin(q)
            c.key(t,mantle=pose((2*b,0,3*b*k),(0,(1-cos(q))*k,0)),
                  stock=bend(0,0,-14*k*sin(q-.7)),fluke=bend(8*b,0,-13*k*sin(q-1.7)),
                  paddle_l=bend(4*b,5*b,11*k*cos(q)),paddle_r=bend(-8*b,6*b,13*k*sin(q+.7)),
                  spout=size((1-.22*b,1+.3*b*k,1)))
            for s,n in SIDES:
                c.key(t,**{"drop_"+n:pose(p=(s*cos(q),3*sin(q+s),0),s=.88+.31*cos(q+s))})
        blink(c,d//2+6)
        if label=="rage":
            c.key(0,brow_l=size(1),brow_r=size(1))
            c.key(d//2,jaw=bend(0,0,-9))
    c=a.clip("spawn",70)
    c.key(0,mantle=pose((0,0,19),(0,-7,0),.1),stock=bend(0,0,-30))
    c.key(23,"out",mantle=pose((0,0,8),(0,10,0),1.07),fluke=bend(0,0,21))
    c.key(38,"in",mantle=pose((0,0,-7),(0,0,0),(1.06,.88,1)),stock=bend(0,0,20))
    c.key(52,mantle=rise(3),stock=bend(0,0,-16),spout=size((1,1.95,1)))
    c=a.clip("hurt",26)
    c.key(6,"out",mantle=pose((3,-4,4),(-2,1,0),(.86,1.04,1)),
          stock=bend(0,0,15),spout=size(.18))
    c.key(14,mantle=pose((0,0,-2),(1,1,0),(1.06,.91,1)),fluke=bend(0,0,-18))
    blink(c,6)
    c=a.clip("mist_breath",79,release=36)
    c.key(18,mantle=pose((0,0,7),(-3,4,0),(.91,1.1,1.05)),jaw=bend(0,0,-12),
          paddle_r=bend(0,-10,34),paddle_l=bend(0,10,34),stock=bend(0,0,16))
    c.key(29,mantle=pose((0,0,12),(-4,6,0),(.92,1.15,1.12)),
          jaw=bend(0,0,-19),spout=size(.35),fluke=bend(12,-19,22))
    c.key(36,"out",mantle=pose((0,0,3),(1,4,0),(1.09,.93,.99)),
          jaw=bend(0,0,-18),paddle_r=bend(0,10,-19),paddle_l=bend(0,-10,-19))
    c.key(51,mantle=rise(3),jaw=bend(0,0,-12),stock=bend(0,0,-7))
    c.key(62,jaw=bend())
    for i in range(4):
        k="fog_"+str(i)
        d=32+4*i
        for t,x,y,r in [(d,0,0,0),(d+5,6,0,.97),(d+14,14,2*(-1)**i,1.39),
                        (d+24,23,3+2*(-1)**i,0)]:
            c.key(t,"linear",**{k:pose((0,0,4*(t-d)),(x,y,i-2),r)})
    c=a.clip("tail_wave",84,release=39)
    c.key(15,mantle=pose((0,0,-6),(3,4,0)),stock=bend(0,0,-34),
          fluke=bend(0,0,-15),paddle_r=bend(0,0,35))
    c.key(29,mantle=pose((0,-9,-11),(4,5,0)),stock=bend(0,0,-53),
          fluke=bend(0,0,-27))
    c.key(39,"in",mantle=pose((0,0,7),(1,4,0)),stock=bend(0,0,59),
          fluke=bend(0,0,6),paddle_r=bend(0,0,-27))
    c.key(52,mantle=pose((0,0,5),(0,4,0)),stock=bend(0,0,-12),fluke=bend(0,0,21))
    c.key(63,mantle=rise(1),stock=bend(0,0,15),fluke=bend(0,0,-16))
    for i in range(3):
        k="wake_"+str(i)
        d=39+4*i
        for t,x,r in [(d,-26,0),(d+5,-17,.88),(d+18,16,1.36),(d+24,29,1.21),
                      (d+32,49,0)]:
            c.key(t,"linear",**{k:pose(p=(x,2*r,18),s=r)})
    c=a.clip("down",62)
    c.key(6,mantle=bend(0,0,9),eye_l=size((1,.15,1)),eye_r=size((1,.15,1)))
    c.key(18,mantle=pose((0,0,-8),(0,2,0)),stock=bend(0,0,-21),spout=size(0),
          drop_l=size(0),drop_r=size(0))
    c.key(33,mantle=pose((0,0,3),(0,-6,0),(1.04,.64,1)),stock=bend(0,0,22))
    c.key(45,mantle=rise(-1))
    c.key(62,mantle=pose((0,0,0),(0,-14,0),.05))


def lamp():
    a=Rig("harbor_lamp",1.88)
    x,y,z=COORD
    r=(x*x+z*z)**.5
    f=a.form("base",0,0,0)
    f.mark("e",(r<6.5)&(y>=0)&(y<4))
    f.mark("g",(r<4.65-.1*y)&(y>=2)&(y<21))
    f.ring("y",(0,4,0),4.83,1.18,1)
    f.ring("H",(0,10,0),3.44,1.12,1)
    f.ring("y",(0,16,0),3.11,1.22,1)
    housing=a.form("basket",0,19,0,"base")
    housing.orb("e",(0,20,0),(7.52,2,7))
    housing.ring("y",(0,21,0),6,1.17,1)
    housing.orb("i",(0,26,0),(5.51,5.36,5.51),3)
    housing.mark("m",(y>=31)&(y<37)&(r<8-(y-31)*.99))
    housing.ring("H",(0,31,0),6.45,1.27,1)
    housing.ring("y",(0,37,0),2.51,1.11)
    for s,_ in SIDES:
        housing.line("e",(s*5.5,21,2.7),(s*5.5,31,2.7),1.18)
        housing.line("G",(s*5.6,21,4),(s*5.6,31,4),.98)
    light=a.form("beam",0,26,0,"basket",True)
    light.orb("X",(0,26,0),(5.46,4.69,6.35),3)
    light.orb("W",(0,26,5),(2.25,3.36,1.86))
    glow=a.form("crest",0,26,0,"basket",True)
    for s,_ in SIDES:
        glow.line("X",(s*8.7,26,0),(s*12,26,0),1.41,.98)
        for u in (-1,1):
            glow.line("y",(s*8,26+u*3,0),(s*10,26+u*5,0),1.22,.89)
    c=a.clip("idle",102,True)
    c.key(25,basket=bend(0,0,3))
    c.key(75,basket=bend(0,0,-3))
    c=a.clip("lit",60,True)
    for t in (0,30,60):
        q=1 if t==30 else 0
        c.key(t,beam=size(1+.06*q),crest=size(.84+.16*q),
              basket=bend(0,0,2*q-1))
    for name,up in [("ignite",True),("fade",False)]:
        c=a.clip(name,32,release=14)
        for t,s in [(0,0),(8,.08),(14,1),(19,1.13),(26,1),(32,1)]:
            c.key(t if up else 32-t,beam=size(s),crest=size(s),basket=bend(0,0,10*(1-s) if t==8 else 0))
    c=a.clip("hurt",22)
    c.key(5,"out",base=bend(0,0,-7),basket=bend(0,0,-6))
    c.key(13,base=bend(0,0,4),basket=bend(0,0,5))
    c=a.clip("down",36)
    c.key(10,base=size((1.1,.8,1.1)),basket=bend(0,0,18))
    c.key(20,basket=bend(0,0,-16))
    c.key(36,base=size((.76,.12,.76)),basket=size(.48))
    a.save()


def puff():
    a=Rig("ink_puff",1.48)
    f=a.form("bubble",0,14,0)
    f.orb("m",(0,14,0),(11.5,10.35,9.5))
    x,y,z=COORD
    f.mark("N",(y<12+.26*x),paint=True)
    f.orb("i",(-5,21,5),(3.09,1.91,1.65))
    f.orb("S",(-6,21.3,6),1.41)
    f.orb("I",(-1.5,22,5.1),1.24)
    for s,n in SIDES:
        eye=a.form("eye_"+n,s*4.5,15,8,"bubble")
        eye.orb("G",(s*4.5,15,8),(2.35,3.2,1.85))
        eye.orb("k",(s*4.42,14.6,9),(1.7,2.36,1.66))
        eye.orb("w",(s*4.6,15.45,10),1.02)
        g=a.form("curl_"+n,s*5,8,0,"bubble")
        g.path("N",[(s*5,8,0),(s*9,5,1),(s*12,6,1),(s*12,10,1)],
               [2.58,2.07,1.9,1.03])
        g.orb("t",(s*11.5,8,2),1.32)
        f.line("N",(s*7,19,0),(s*11,21,0),2.58,1.15)
    nose=a.form("nozzle",.6,10,7,"bubble")
    nose.orb("j",(1,10,9),(3,3,4))
    nose.ring("M",(1,10,12),2.9,1.32)
    for i in range(3):
        q=a.form("ink_"+str(i),1,10,12,"bubble",True)
        q.orb("m",(1,10,12),3.65)
        q.orb("N",(1,9,14),2.09)
        q.orb("I",(.2,12,14),1.27)
    for name,d,v in [("idle",84,1),("walk",40,1.46)]:
        c=a.clip(name,d,True)
        for t in range(0,d+1,d//4):
            q=t/d*tau
            k=sin(q)*v
            c.key(t,bubble=pose((0,k*6,-5*k),(0,k*1.37,0),(1-.04*k,1+.09*k,1)),
                  curl_l=bend(0,0,22*k),curl_r=bend(0,0,-22*k),
                  nozzle=size(1+.16*cos(q)))
        blink(c,d//2+5)
    c=a.clip("ink_splash",52,release=23)
    c.key(12,bubble=pose((0,19,2),(-2,2,0),(1.14,1.2,1.14)),
          curl_l=bend(0,0,-21),curl_r=bend(0,0,21),nozzle=size(.64))
    c.key(19,bubble=pose((0,41,12),(-2,2,0),1.13),nozzle=size(1.09))
    c.key(23,"out",bubble=pose((0,55,0),(1,1,0),(.81,.88,1)),nozzle=size(1.29))
    c.key(35,bubble=pose((0,27,8),(-2,2,0)),nozzle=size(.66))
    for i in range(3):
        k="ink_"+str(i)
        t=21+3*i
        c.key(t,**{k:size(0)})
        c.key(t+4,**{k:pose(p=(0,2.5,5.3),s=.91)})
        c.key(t+11,**{k:pose(p=(8,5+3*i,8),s=.89)})
        c.key(t+18,**{k:pose(p=(16,2+2*i,10),s=0)})
    c=a.clip("hurt",23)
    c.key(6,"out",bubble=pose((0,-18,14),(-3,0,0),(.71,1.21,1)))
    c.key(14,bubble=pose((0,7,-6),(1,1,0),(1.1,.81,1)))
    blink(c,5)
    c=a.clip("down",38)
    c.key(10,bubble=pose((0,0,12),(0,1,0),1.17))
    c.key(17,"out",bubble=pose((0,0,0),(0,-10,0),(1.29,.26,1.2)))
    c.key(23,bubble=pose((0,0,0),(0,-4,0),(.7,.56,.7)))
    c.key(38,bubble=pose((0,0,0),(0,-13,0),.05))
    a.save()


if __name__=="__main__":
    whale()
    lamp()
    puff()
