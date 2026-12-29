"""Airmail shot, paired stars, trident, frost and healing seeds. +x is forward."""
import math
import numpy as np
from forms import Form, save, clip, tr


def polar(i,n,r,z=0,phase=0):
    a = i*math.tau/n + phase
    return np.array((r*math.cos(a),r*math.sin(a),z))


def projectile(kind):
    a = Form()
    if kind=="normal":
        a.orb("e",(0,0,0),5.4).ring("y",(1,0,0),4.95,1.25,0)
        a.orb("L",(4,0,0),(2.4,3.2,3.2)).orb("W",(-1,2.5,4),1.6)
        a.line("Y",(-4,0,0),(-11,0,0),3,.8).line("X",(-5,0,0),(-9,0,0),2,1)
    if kind=="double":
        for x,y in [(2,2.5),(-3,-2.5)]:
            a.line("Y",(x,y,0),(x-8,y,0),3.6,.9)
            a.orb("b",(x,y,0),3.7).ring("y",(x,y,0),3.3,1.1,0)
            a.orb("W",(x+1,y+1.6,2),1.6)
    if kind=="fork":
        a.line("m",(-6,0,0),(3,0,0),2.15)
        for sign in (-1,0,1):
            y=sign*5
            a.path("N",[(-5,0,0),(-2,y,0),(3-abs(sign),y,0)],1.6)
            a.line("O",(1-abs(sign),y,0),(8-abs(sign)*3,y,0),2.45,.9)
            a.orb("w",(2-abs(sign),y,1.6),1.3)
    if kind=="ice":
        for i in range(6):
            end = polar(i,6,10)
            a.line("I",(0,0,0),end,1.66,1.18)
            for j in (-1,1):
                a.line("K",end*.5,end*.76+polar(i,6,3.5,phase=j*math.pi/2),1.28)
        a.orb("J",(0,0,0),3.8).orb("W",(0,0,3),2.1)
    if kind=="heal":
        a.orb("q",(0,0,0),5.7).ring("R",(0,0,2),5.6,1.25)
        for j in [-1,1]:
            a.line("C",(-4,0,0),(-8,j*4,0),2.8,1.)
        a.cross("W",np.array([0,0,5]),4.6,1.4)
    r = .67 if kind=="ice" else 1
    keys=[(0,{"body":tr(rot=(0,0,0),scale=r)}),
          (12,{"body":tr(scale=1.09*r)}),
          (24,{"body":tr(rot=(0,0,360 if kind=="ice" else 0))},"linear")]
    save("shot_"+kind,[a],"Anchor at the flight point. Local x is the tangent.",[clip("idle",24,keys,True)])


def blast(kind):
    parts=[]
    start,mid,fall,end={},{},{},{}
    duration = {"fire":26,"smoke":44,"debris":34,"ice":32,"heal":42}[kind]
    n = {"fire":9,"smoke":6,"debris":11,"ice":10,"heal":6}[kind]
    if kind in ("fire","ice","heal"):
        hot = Form("core")
        if kind=="heal":
            hot.ring("R",(0,0,0),13,1.5).cross("w",np.zeros(3),8.5,2.6)
        elif kind=="ice":
            hot.ring("K",(0,0,0),11,1.7)
            for i in range(6):
                hot.line("w",(0,0,0),polar(i,6,10),2.35,1.)
        else:
            hot.orb("Y",(0,0,0),(11,10,8)).orb("X",(0,0,4),7)
            for i in range(7):
                hot.line("X",polar(i,7,6,5),polar(i,7,13,3),2.6,.8)
        parts.append(hot)
        start["core"]=tr(scale=.3)
        mid["core"]=tr(scale=1.24)
        fall["core"]=tr(scale=1.06 if kind=="heal" else .32)
        end["core"]=tr(scale=0)
    for i in range(n):
        name = "petal_"+str(i)
        f=Form(name)
        mult = 1-.22*(i%2)
        at=polar(i,n,15*mult,(i%3-1)*4,.22)
        spin = i*360/n+13
        if kind=="fire":
            f.path("Y",[(-4,0,0),(1,0,0),(8,2,0),(13,1,0)],[4.3,5.5,3,1])
            f.line("X",(-5,0,3),(7,.5,2.5),4,1)
            f.orb("W",(-4,0,5),2.3)
            f.orb("Z",(16,0,0),1.65)
        if kind=="smoke":
            f.orb("7",(0,0,0),6.5).orb("8",(-3,4,1),5.4).orb("9",(3,4,1),4)
            at[1] = at[1]*.45+7
            spin = (i-3)*12
        if kind=="debris":
            f.orb("F" if i%2 else "6",(0,0,0),(3.2,2.5,2.8),3)
            f.orb("G" if i%2 else "8",(0,1,1),(2.8,1.6,1.9))
            at[1] = abs(at[1])+4
        if kind=="ice":
            f.line("J",(-3,0,0),(10,0,0),3.6,.9)
            f.line("K",(-4,1,1),(10,.5,.5),2.4,.8)
            f.line("W",(-3,0,2),(6,0,1.6),1.2,.7)
            f.orb("I",(12,2,0),1.55)
        if kind=="heal":
            f.cross("R" if i%2 else "Q",np.zeros(3),5,1.45)
            f.orb("W",(-.5,.5,1),1.21)
            spin=0
        parts.append(f)
        start[name]=tr(at*.15,(0,0,spin),.03)
        mid[name]=tr(at*(1.42 if kind=="heal" else .75),(0,0,spin),mult)
        velocity = np.array([0,17,0]) if kind in ("smoke","heal") else np.zeros(3)
        if kind=="debris":
            velocity = np.array([0,-13,0])
        tilt = spin+(100*i if kind=="debris" else 8)
        fall[name]=tr(at*1.5+velocity*.47,(0,0,tilt),mult*(1.24 if kind=="smoke" else .72))
        end[name]=tr(at*1.95+velocity,(0,0,tilt+13),0)
    save("blast_"+kind,parts,"One burst at the impact point.",
         [clip("burst",duration,[(0,start),(7,mid,"out"),(duration-9,fall),(duration,end,"in")])])


def scorch():
    ash=Form()
    ash.orb("4",(0,0,0),(19,1.2,9)).orb("D",(0,.4,0),(14,1.1,7)).orb("k",(0,1,0),(9,1,5))
    for i in range(9):
        x,z,_=polar(i,9,20)
        ash.line("D",(x*.36,1,z*.21),(x,0,z*.56),1.8,1)
    for i in range(5):
        x,z,_=polar(i,5,12)
        ash.line("b",(x*.7,1,z*.33),(x*1.25,1,z*.55),1.2,.8)
    save("blast_scorch",[ash],"Place on the surface after a burst. Align to the slope.")


if __name__=="__main__":
    for name in ("normal","double","fork","ice","heal"):
        projectile(name)
    for name in ("fire","smoke","debris","ice","heal"):
        blast(name)
    scorch()
