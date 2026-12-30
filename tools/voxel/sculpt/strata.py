"""Buried finds and the brass wayfinder for the expedition atlas."""
from math import cos, sin, tau
import numpy as np
from forms import Form, COORD, save


def layers():
    x,y,z=COORD
    f=Form()
    for i,(u,v,h,w) in enumerate([(-4,2,1.8,11),(4,5.3,2.1,12),(-7,9,1.7,9),(5,12.2,1.66,7)]):
        f.orb(["7","i","8","f"][i],(u,v,0),(w,h,3),4)
        f.line("9",(u-w*.72,v+.6,2.7),(u+w*.19,v+.75,2.7),.86)
    save("exp_shale",[f])

    f=Form()
    f.orb("G",(10,7,0),(6.7,5.9,3.45),2.51)
    f.orb("v",(10,8,.52),(6.49,5,3.45),2.35)
    f.orb("4",(9,8,3),(2.6,2.46,1.51))
    f.line("G",(12,5,1),(17,6,2),1.18)
    f.line("v",(7,7,0),(-13,7,0),1.51)
    for u in (-8,-4,0,4):
        size=4.46+.16*u
        f.path("v",[(u-2,7+size,0),(u,7,0),(u-2,7-size,0)],1.24)
    for s in (-1,1):
        f.line("v",(-11,7,0),(-17,7+5*s,0),1.84,1.26)
    save("exp_fossil",[f])

    f=Form()
    f.orb("e",(-3,6,0),(14,6,4),2.66)
    f.orb("7",(9,4,0),(8,4,3.5),2.5)
    f.path("H",[(-14,4,2),(-9,6,4),(-5,6,4),(-1,9,4),(3,6,4),(9,6,3),(12,3,3)],1.8)
    f.path("0",[(-9,6,5),(-4,6,5),(-2,4,5),(-2,2,4)],1.15)
    f.orb("y",(7,8,3),(2.74,2.32,1.98))
    save("exp_vein",[f])

    f=Form()
    for u,v,h,r in [(-2,-1,25,5),(-6,2,16,4),(6,1,13,4)]:
        # Facets run from a broad foot to a pointed termination.
        cx=u*(1+y/h*.88)
        d=abs(x-cx)+abs(z-v)
        f.mark("J",(d<r)&(y>0)&(y<h-d*1.5))
        f.mark("@",(d<r)&(z>=v)&(x>=cx)&(y>0)&(y<h-d*1.5))
        f.mark("K",(d<r)&(y>h*.72-.48*(x-cx))&(y<h-d*1.5))
        f.mark("S",(d<r)&(z>=v)&(x<cx)&(y>h*.84)&(y<h-d*1.5))
    for u in (-10,-3,3,10):
        f.orb("e",(u,2,3),(4.5,2,2.26))
    save("exp_quartz",[f])


def wayfinder():
    f=Form()
    x,y,z=COORD
    r=np.hypot(x,y)
    f.ring("z",(0,34,-1),6,2.25)
    f.line("H",(0,26,0),(0,30,0),3.5)
    f.mark("z",(r<29)&(abs(z)<4))
    f.ring("L",(0,0,3),28,1.84)
    f.ring("y",(0,0,4),25.5,1.06)
    f.mark("e",(r<24.5)&(z>=4)&(z<=6))
    for j in range(16):
        t=tau*j/16
        f.line("G",(cos(t)*22,sin(t)*22,6),(cos(t)*(17 if j%4==0 else 20),sin(t)*(17 if j%4==0 else 20),6),1.12)
    for j in range(4):
        t=tau*(j+.5)/4
        f.line("P",(0,0,6),(cos(t)*16,sin(t)*16,6),3.6,1)
    f.ring("h",(0,0,6),12,1.12)
    for s,c,b in [(1,"M","!"),(-1,"T","S")]:
        f.mark(c,(abs(z-8)<2.1)&(abs(x)+.29*abs(y)<6.7)&(y*s>0)&(abs(y)<22))
        f.mark(b,(abs(z-9)<2.1)&(abs(x)+.29*abs(y)<6.7)&(y*s>0)&(x*s<0)&(abs(y)<22))
    f.orb("y",(0,0,10),4.51).orb("W",(-1,1,13),1.44)
    save("exp_compass",[f])


if __name__=="__main__":
    layers()
    wayfinder()
