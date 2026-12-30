"""Expedition schools. Seven reliefs, seven pins and seven independent shot fittings."""
from math import pi, sin, cos
from pathlib import Path
import numpy as np

from emblems import Form as Relief, radial, render_icon, OUT
from forms import Form, save, clip, tr

PIGMENT=dict(volley="0",blast="!",guard="%",dig="+",frost="@",flight="^",heal="~")


def emblem(key):
    """The same shape language on a choice card and the avatar's pin."""
    f=Relief()
    c=PIGMENT[key]
    if key=="volley":
        for i in (-1,0,1):
            x=15-abs(i)*10
            y=15*i
            f.line([(x-29,y-i*8),(x-5,y-i)],0,[1.3,5],"H")
            f.line([(x-24,y-i*6),(x,y)],4,[1,3.72],c)
            f.ball((x,y,2),7.74,c)
            f.ball((x-1,y+3,7.7),2.28,"W")
    elif key=="blast":
        f.plate(radial(0,0,26,9,79,13),0,5,"M")
        f.plate(radial(0,0,22,7,87,11),3,6,c)
        for s in (-1,1):
            f.line([(-12*s,11*s),(-16*s,4*s),(-14*s,-4*s),(-9*s,-10*s),(0,-11*s),
                    (5*s,-8*s)],9,[1.3,2,2.8,3.4,3.2,1.6],"0")
        f.ball((0,0,9),5.63,"W")
    elif key=="guard":
        p=[(-22,16),(0,24),(22,16),(20,-4),(14,-14),(0,-24),(-14,-14),(-20,-4)]
        for s,z,ink in [(1,0,"f"),(.92,3,"v"),(.8,6,c)]:
            f.plate([(x*s,y*s) for x,y in p],z,4,ink)
        f.plate([(0,17),(15,12),(14,-4),(0,-17)],9,2,"P")
        f.plate(radial(0,2,11,4,90,4.6),11,3,"W")
    elif key=="dig":
        f.line([(-17,17),(-10,10)],0,7.5,"e")
        f.line([(-22,7),(-7,22)],1,3.32,"8")
        f.plate([(-20,4),(-4,20),(22,-22)],3,6,"E")
        for i in range(4):
            x=-8+7*i
            r=11-2.8*i
            f.line([(x-r,5-i*8),(x+r,12-i*7)],8,3.24-i*.42,c)
        f.line([(14,-14),(22,-22)],5,[3.6,1.4],"v")
        for k in range(2):
            f.ball((3+8*k,-19-k*4,0),2.1-k*.4,"F")
    elif key=="frost":
        for i in range(6):
            a=i*pi/3+pi/6
            def polar(r,w=0):
                return (r*cos(a)-w*sin(a),r*sin(a)+w*cos(a))
            f.line([polar(1),polar(25)],2,[4,2.12],c)
            for j in (-1,1):
                f.line([polar(12),polar(18,6.4*j)],3,2.04,"I")
        f.plate(radial(0,0,10,6),5,4,"J")
        f.plate(radial(0,0,6,6),8,3,"w")
    elif key=="flight":
        f.plate([(-25,8),(25,22),(5,-23),(-3,-8)],1,4,c)
        f.plate([(-25,8),(25,22),(-8,-4)],4,3,"S")
        f.plate([(-8,-4),(-11,-17),(25,22)],6,3,"N")
        f.plate([(-3,-9),(25,22),(7,-21)],8,3,c)
        f.line([(-23,-15),(-19,-11)],0,2.25,"I")
        f.line([(-16,-24),(-13,-21)],0,1.64,"I")
    elif key=="heal":
        for s in (-1,1):
            f.line([(0,-22),(s*17,-11),(s*24,1)],0,[2.33,6.84,1.18],c)
            f.line([(0,-22),(s*15,-11)],5,[2.1,1.32],"q")
        for ink,w,z in [("g",7.45,1),(c,5.8,6),("w",3.58,10)]:
            f.line([(0,-7),(0,17)],z,w,ink)
            f.line([(-12,5),(12,5)],z,w,ink)
    return f


def brooch(key,relief):
    # A shaped pin is much smaller in the world than the menu relief.
    from voxels import ASSETS, Model, Part, save_model
    from emblems import PAL
    name="badge_"+key
    grid=np.pad(relief.grid,2)
    # Retain a thin rim if at least four samples hit it. Majority colour among
    # occupied samples avoids dissolving the paper edge and the snowflake.
    blocks=grid.reshape(23,3,23,3,23,3)
    inks=np.unique(grid)
    filled=np.count_nonzero(blocks,axis=(1,3,5))
    counts=[np.count_nonzero(blocks==i,axis=(1,3,5)) for i in inks[1:]]
    g=np.where(filled>=(10 if key=="frost" else 5),inks[1:][np.argmax(counts,axis=0)],0)
    pts=np.argwhere(g)
    lo,hi=pts.min(0),pts.max(0)+1
    part=Part("pin",g[tuple(slice(a,b) for a,b in zip(lo,hi))],11.5-lo)
    save_model(Model(name,[part],"Face the camera. Anchor on the outer edge of the pack."),
               PAL,Path(ASSETS)/(name+".txt"))
    keys=[(i*24,{"root":tr(scale=.66),"pin":tr(rot=(0,a,0))}) for i,a in enumerate([0,17,0,-17,0])]
    text=clip("idle",96,keys,True)
    (Path(ASSETS)/"anim"/(name+".txt")).write_text(text+"\n",encoding="utf-8",newline="\n")


def trim(key):
    """The fittings occupy separate radial and axial bands around the original shot."""
    c=PIGMENT[key]
    p=[]
    if key=="volley":
        for s in (-1,1):
            f=Form("pearl"+str(s+1),(-23,8*s,0))
            f.line("H",(-23,8*s,0),(-30,9*s,0),2.35,.84)
            f.orb(c,(-23,8*s,0),3.48).orb("W",(-22,8*s+1,2.5),1.38)
            p.append(f)
    if key=="blast":
        f=Form("fire",(-7,0,0))
        f.path("M",[(-4,2,-2),(-10,4,-2),(-18,1,-2),(-26,3,-2)],[3.4,3.1,2.2,.97])
        f.path(c,[(-5,-2,0),(-14,-2,0),(-23,1,0),(-30,0,0)],[3.45,3.03,2.14,.86])
        f.path("X",[(-8,0,3),(-14,1,2),(-19,0,2)],[2.66,1.67,.9])
        p.append(f)
    if key=="guard":
        for s in [-1,1]:
            f=Form("bracer"+str(s+1),(5,0,0))
            f.path(c,[(8,0,0),(7,5*s,0),(3,10*s,0),(-1,11*s,0)],[1.72,2,2,1.07])
            f.line("I",(7,5*s,1),(4,9*s,1),1.15)
            p.append(f)
    if key=="dig":
        f=Form("screw",(6,0,0))
        f.line("E",(6,0,0),(17,0,0),4.15,1.14)
        for x,r in [(7,3.95),(10,2.95),(13,2.18)]:
            f.ring(c,(x,0,0),r,1.21,0)
        f.line("v",(14,0,0),(17,0,0),1.66,1)
        p.append(f)
    if key=="frost":
        f=Form("crystal")
        for i in (1,-1):
            f.line(c,(0,i*4,3),(0,i*16,3),1.88,1.24)
            for j in (-1,1):
                f.line("K",(0,i*6,3),(j*5.5,i*12.5,3),1.38)
                f.line("w",(j*3.55,i*10,3),(j*6.36,i*10.35,3),1.19)
                f.line("I",(j*3.52,i*10,3),(j*3.66,i*13.44,3),1.04)
        p.append(f)
    if key=="flight":
        for s in (-1,1):
            f=Form("wing"+str(s+1),(-4,4*s,0))
            f.path(c,[(-3,3*s,-1),(-9,8*s,-1),(-18,13*s,-1)],[1.74,3,1])
            f.line("S",(-5,5*s,1),(-12,11*s,1),1.21)
            f.line("N",(-5,5*s,0),(-13,6*s,0),2,1)
            p.append(f)
    if key=="heal":
        f=Form("cross",(0,0,6))
        f.orb("g",(0,0,5),(5.6,5.6,2.64))
        f.cross(c,(0,0,7),5.7,1.98).cross("w",(0,0,8),5.58,1.51)
        p.append(f)
    keys=[]
    for i in range(9):
        q=i*pi/4
        pose={}
        for j,f in enumerate(p):
            side=1 if j else -1
            if key=="volley":
                pose[f.name]=tr(pos=(1.51*sin(q),side*1.21*cos(q),1.5*side*sin(q)))
            if key=="blast":
                pose[f.name]=tr(scale=(1+.11*sin(q*2),1+.22*cos(q*2),1))
            if key=="guard":
                pose[f.name]=tr(pos=(.42*cos(q),side*.75*sin(q),0))
            if key=="dig":
                pose[f.name]=tr(rot=(i*45,0,0))
            if key=="frost":
                pose[f.name]=tr(rot=(0,0,8*sin(q)),scale=1+.11*cos(q))
            if key=="flight":
                pose[f.name]=tr(rot=(side*29*sin(q),0,side*10*cos(q)))
            if key=="heal":
                pose[f.name]=tr(scale=1+.14*sin(q))
        keys.append((i*6,pose,"linear" if key=="dig" else "smooth"))
    save("trim_"+key,p,"Add at the shot origin, with +x along the velocity.",
         [clip("idle",48,keys,True)])


if __name__=="__main__":
    folder=OUT/"school"
    folder.mkdir(exist_ok=True)
    for key in PIGMENT:
        f=emblem(key)
        render_icon([f.part(turn=(0,-9,0))]).save(folder/(key+".png"))
        brooch(key,f)
        trim(key)
