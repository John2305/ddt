"""A fishing village tucked behind a breakwater, just before sunrise."""
from math import cos, sin, tau
import numpy as np
from forms import Form, COORD, save

X,Y,Z=COORD
R=np.hypot(X,Z)


def prop(name,f):
    save("port_"+name,[f])


def headland():
    f=Form()
    for x,h,b in [(-22,12,12),(-11,21,13),(8,25,16),(22,10,9),(1,17,16)]:
        f.orb("e",(x,1,0),(b,h,b*.64),2.5)
        f.orb("q",(x,h*.86,0),(b*.79,h*.19,b*.55),2.6)
        for u in [-.45,.21,.4]:
            f.line("g",(x+u*b,h*.8,0),(x+u*b,h*(1.1+u*.44),0),b*.18,.9)
    f.mark("7",Y<6,paint=True)
    f.grid[:,:40]=0
    prop("isle",f)
    f=Form()
    f.mark("v",(Y>0)&(Y<=31)&(R<8-Y*.112))
    f.mark("P",((Y>19)&(Y<26))|((Y>5)&(Y<12)),paint=True)
    f.ring("8",(0,2,0),7,1.7,1)
    f.orb("l",(0,4,7),(2.1,3.8,1.9),3)
    f.orb("G",(0,16,5.83),(1.45,2.32,1.4),3)
    f.ring("j",(0,31,0),6,2,1)
    f.mark("y",(R<5.55)&(Y>31)&(Y<41))
    f.orb("X",(0,36.5,5.15),(3.2,3.2,1.8))
    for s in (-1,1):
        f.line("m",(s*4.25,32,3),(s*4.25,41,3),1.17)
    f.mark("m",(Y>=40)&(Y<47)&(R<8-(Y-40)*1.05))
    f.ring("P",(0,41,0),6,1.3,1)
    f.line("y",(0,46,0),(0,50,0),1.14)
    prop("beacon",f)
    f=Form()
    for x,y,s in [(-13,4,.67),(1,6,.9),(16,4,.68)]:
        f.orb("v",(x,y,0),(8.5*s,y,7*s),8)
        f.line("p",(x+3,y*1.46,0),(x+3,y*2+6*s,0),1.55)
        for a in (-1,1):
            for z in (-4,0,4):
                f.line("m" if x!=1 else "g",(x+9*a*s,y*1.8,z*s),(x,y*2.55,z*s),2.27)
            f.orb("G",(x+3.4*a*s,y,6.5*s),(1.53,2,1.55),4)
    f.orb("e",(0,1,0),(25,2,7.1),4)
    prop("huts",f)


def flotilla():
    f=Form()
    f.line("D",(-2,2,0),(-2,37,0),1.23)
    f.path("e",[(-20,9,0),(-14,5,0),(3,4,0),(14,5,0),(21,10,0)],
           [1.25,4.31,4.9,4,1.45])
    f.path("G",[(-20,9,0),(-9,8,4),(3,7.6,4.5),(14,8,4),(21,10,0)],1.32)
    f.mark("v",(Y>10)&(Y<34)&(X<-3.6)&(X>-20+(Y-10)*.68)&(abs(Z-2*np.sin(Y/9))<1.4))
    f.mark("I",(Y>10)&(Y<31)&(X>-.45)&(X<17-(Y-10)*.82)&(abs(Z-1.5*np.sin(X/6))<1.32))
    f.mark("P",(X<-4)&(Y>14)&(Y<18),paint=True)
    f.path("H",[(-2,36,0),(4,36,0),(10,34,0)],[1.59,2.13,1.12])
    prop("skiff",f)
    f=Form()
    for u,h in ((-10,18),(10,16)):
        f.line("E",(u,2,0),(u,h,0),2.6)
        f.ring("G",(u,h-4,0),2.65,1.21,1)
        f.orb("F",(u,h,0),(3,1.2,3))
    f.path("G",[(-10,14,1),(-5,10,1),(0,9,1),(5,9.5,1),(10,12,1)],1.18)
    f.ring("w",(1,6,2),4.45,1.64)
    f.mark("H",(Z>1.5)&((abs(X-1)<1.65)|(abs(Y-6)<1.6)),paint=True)
    prop("rail",f)
    f=Form()
    f.mark("e",(R<4.9)&(Y>=0)&(Y<9))
    f.ring("G",(0,7,0),4.76,1.16,1)
    f.ring("h",(0,4,0),4.76,1.23,1)
    f.orb("H",(0,11,0),(5,4.13,5))
    f.ring("v",(0,11,0),4.21,1.25,1)
    f.line("e",(0,14,0),(0,19,0),1.21)
    f.line("P",(0,19,0),(7,18,0),2,1.2)
    prop("float",f)
    f=Form()
    for x,y,w in [(-12,1,19),(3,4,22),(3,8,10),(28,2,9),(-24,7,10)]:
        f.line("I" if y%2 else "h",(x-w,y,0),(x+w,y,0),1.16)
    prop("ripple",f)


def foreshore():
    f=Form()
    for s in [-1,1]:
        f.path("u",[(0,1,0),(s*3,7,0),(s*7,9,0)],[1.6,2,1.19])
        f.line("g",(0,1,0),(s*8,4,3),2.25,1.27)
    f.line("h",(0,1,0),(-1,13,-1),2,1.08)
    prop("eelgrass",f)
    f=Form()
    for i in range(5):
        dx,dy=cos(i*tau/5+1.57),sin(i*tau/5+1.57)
        f.line("p",(0,8,0),(dx*9,8+dy*9,0),4.43,1.07)
        f.orb("d",(dx*5,8+dy*5,2.5),1.39)
    f.orb("H",(0,8,2.3),(3.6,3.6,2))
    prop("starfish",f)
    f=Form()
    f.orb("x",(0,6,0),(9,6,5),2.61)
    f.ring("v",(0,5,1),4.2,2.1)
    f.line("G",(-6,10,0),(6,10,0),1.09)
    f.orb("G",(0,6,4.65),(5,3,1.2))
    f.path("e",[(-4,8,6),(0,5,6),(4,8,6)],1)
    prop("mail",f)
    f=Form()
    f.line("u",(-6,2,0),(2,3,0),2,1.6)
    f.orb("T",(3,3,1),(3.6,2.9,3))
    prop("limpet",f)
    f=Form()
    f.orb("K",(0,3,0),(2.56,2.93,2.37))
    f.orb("w",(-1,4,1),1.13)
    prop("spray",f)
    f=Form()
    for s in [-1,1]:
        f.path("S",[(0,0,0),(s*5,4,1),(s*11,3,0)],[1.13,1.7,1.03])
    prop("gull",f)


if __name__=="__main__":
    headland()
    flotilla()
    foreshore()
