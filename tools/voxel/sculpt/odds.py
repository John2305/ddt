"""Twelve expedition handicaps. Sculpt in scene space and fit to transparent squares."""
from pathlib import Path

import numpy as np

from emblems import Form, OUT, X, Y, Z, dart, plus, radial, render_icon, rotate


KEYS = ["dim", "hefty", "storm", "wither", "twins", "blind",
        "endure", "teeth", "swift", "frail", "strain", "fury"]


def dim():
    # A delayed flare. The fuse runs over the casing and around the stop clock.
    f = Form()
    f.ball((-7, -5, 0), (9.5, 17.1, 8.7), "M", 5)
    f.tint((abs(Y+5)<4) | (Y<=-17), "w")
    f.ball((-7, -22, 0), (10.7, 3.1, 9.1), "e", 4)
    f.ball((-7, 11, 0), (10.6, 3.6, 9.6), "y", 5)
    f.ball((-7, 14, 0), (5.2, 3.8, 5.4), "r", 3)
    f.pipe([(-7,14,0),(-6,20,0),(1,23,0),(6,22,0)], 2.58, "G")
    f.plate(radial(10,21,9,6,9,4.5), 0, 4, "Y", 1.38)
    f.plate(radial(10,21,6,4,17,3), 3, 3, "W")
    return [f.part(turn=(0,-8,21)), clock().part(at=(10,-10,12), turn=(0,5,-9))]


def clock():
    f = Form()
    f.ball((0,0,0), (13,13,5), "e", 2.21)
    f.ring((0,0,3), 11.6, 2.14, "0")
    f.ball((0,0,4), (10.2,10.2,1.7), "S")
    f.line([(0,7),(0,0),(5,-2)], 6, 1.88, "m")
    return f


def hefty():
    # Beaten iron and a riveted joining strap around a living core.
    f = Form()
    outline = [(-24,9),(-20,17),(-13,20),(-6,19),(0,13),(6,19),(13,20),
               (20,17),(24,9),(23,2),(18,-7),(0,-23),(-18,-7),(-23,2)]
    f.plate(outline, -1, 10, "e", 2.65)
    f.plate(rotate(outline,0,scale=.92), 4, 6, "i", 2.35)
    f.tint((Y>5) | (X+Y>11), "T")
    f.plate(rotate(outline,0,scale=.69), 8, 4, "r", 1.72)
    f.plate(rotate(outline,0,scale=.59), 10, 4, "M", 1.44)
    f.ball((0,-1,13), (22.6,4.05,3.65), "f", 5)
    f.ball((0,-1,16), (5.8,5.8,3.35), "i", 3.5)
    for x in (-17,0,17):
        f.ball((x,-1,18 if not x else 16), 2.6, "0")
    for i in (-1,1):
        f.ball((i*14,14,9), 2.3, "S")
    return [f.part(turn=(0,-11,-4))]


def storm():
    f = Form()
    # Crossing ribbons turn from opposite sides of a narrowing funnel.
    for k,(x,y,a,b) in enumerate([(0,14,22,8),(-2,3,17,6),(2,-7,12,5)]):
        q = np.linspace(.46,6.52,16)
        path = [(x+a*np.cos(v),y+b*np.sin(v)-.64*v,5.6*np.sin(-v)) for v in q]
        widths = np.interp(q,[.46,1.9,4.8,6.52],[2.15,3.94,4.47,1.4])
        f.pipe(path, widths, ["P","J","P"][k])
        f.pipe([(u,v+1.52,w+1.7) for u,v,w in path], widths*.72, ["@","S","K"][k])
    f.pipe([(7,-11,1),(-4,-16,1),(-6,-20,1),(1,-24,1),(9,-25,2)],
           [3.82,3.66,3.38,2.43,1.28],"I")
    f.plate([(-24,-11),(-15,-9),(-17,-15),(-23,-18)], 0, 2.6, "y")
    f.plate([(17,-15),(19,-9),(27,-6),(25,-13)], 0, 2.9, "L")
    return [f.part(turn=(-7,-5,-9))]


def wither():
    f = Form()
    # A slash raised well above the medicine cross, even in monochrome.
    for r,z,ink in [(21,-4,"g"),(20,0,"u"),(17,4,"Q")]:
        plus(f, (0,0,z), r, ink)
    f.line([(-19,20),(19,-20)], 8, 5.33, "r")
    f.line([(-19,20),(19,-20)], 11, 3.13, "!")
    for i in (-1,1):
        f.ball((i*18,i*-19,13), 2.04, "0")
    return [f.part(turn=(0,-9,0))]


def sentry(shell, trim):
    f = Form()
    f.ball((0,-1,0), (11.87,13.1,9.5), shell, 2.44)
    for i in (-1,1):
        f.pipe([(8*i,5,0),(12*i,8,0),(14*i,15,0)], [4.1,3.51,1.08], trim)
    f.ball((0,-3,6), (10.32,7.07,5.22), "j", 3.15)
    for i in (-1,1):
        f.line([(3*i,-4),(7*i,-2)], 11, 1.67, "W")
        f.line([(10*i,-1),(9*i,-10),(6*i,-14)], 7, 2.63, shell)
    f.line([(-10,4),(0,2),(10,4)], 10, 1.84, trim)
    f.ball((0,6,10), (3.12,4.89,2.53), trim, 1.44)
    return f


def twins():
    return [sentry("N","^").part(at=(-11,6,-6),turn=(0,-12,9)),
            sentry("L","y").part(at=(11,-5,5),turn=(0,10,-8))]


def blind():
    f = Form()
    # Accordion map with a dotted trail. A closed lid covers the destination.
    for k,(x1,x2,edge) in enumerate([(-23,-8,4),(-8,8,-4),(8,23,4)]):
        top = 17 if k!=1 else 21
        p = [(x1,top),(x2,top+edge),(x2,edge+top-35),(x1,top-35)]
        f.plate(p,0,4,["G","v","G"][k],1.82)
    for x in (-8,8):
        f.line([(x,-14),(x,17)],3,1.27,"H")
    for x,y in [(-18,-11),(-15,-7),(-14,-2),(-10,6),(-8,11),(-2,13)]:
        f.ball((x,y,4), 1.78, "E")
    f.plate([(7,15),(13,18),(20,13),(19,7),(12,1),(6,8)], 5, 3, "M")
    f.ball((13,11,8), 2.72, "w")
    f.ball((2,-4,7), (23,10.83,4.23), "e", 3.15)
    f.line([(-14,0),(-8,-4),(0,-6),(8,-5),(17,0)], 12, 2.35, "S")
    for x,y in [(-9,-4),(1,-5),(11,-3)]:
        f.line([(x,y),(x+x*.24,y-4.4)], 12, 1.62, "S")
    return [f.part(turn=(0,-11,-6))]


def endure():
    f = Form()
    # A crown above stacked health bars for the extra phase.
    tips = [(-19,19),(0,25),(19,19)]
    f.plate([(-15,1),tips[0],(-8,11),tips[1],(8,11),tips[2],(15,1)],1,7,"L",2.31)
    f.tint((X+Y>5)|(Y>11),"y")
    f.ball((0,11,7),(4.11,5.23,2.2),"M",1.31)
    for x,y in tips:
        f.ball((x,y,1),2.79,"0")
    for j in range(2):
        y=-5-10*j
        f.ball((-1,y,0),(21,4.7,4.36),"e",5.35)
        f.ball((-2,y,3), (18.74,2.69,2.63), "M" if not j else "!", 5.6)
    f.ball((13,-11,9),(11,11,4),"q")
    plus(f,(13,-11,13),8.07,"Q")
    return [f.part(turn=(0,-10,5))]


def teeth():
    f = Form()
    # Open jaws between a hinged treasure lid and the lock plate.
    f.ball((0,-11,0),(21.25,9,10.6),"x",5.57)
    f.tint(Y<-16,"L")
    f.ball((0,-3,6),(20.6,6.62,5.38),"r",4)
    f.ball((0,-3,9),(19.4,5.46,2.68),"j",4)
    f.ball((0,-12,11),(5.25,5.12,2.4),"y",4)
    f.ball((0,-12,13),2.2,"D")
    f.ball((0,9,1),(21.76,10,11.4),"H",3.08)
    f.tint((Y>1)&(abs(abs(X)-15.2)<2.67),"y")
    f.ball((0,4,5),(22,2.66,9.61),"y",4.5)
    for i in (-1,1):
        f.line([(i*5,10),(i*11,13)], 12, 2.91, "D")
        f.line([(i*6,10),(i*10,12)], 14, 1.42, "X")
    for x in (-15,-5,5,15):
        f.pipe([(x,2,12),(x,-6,13)], [3.78,.86], "w")
    for x in (-10,0,10):
        f.pipe([(x,-8,12),(x,-2,13)],[3.09,1.01],"S")
    return [f.part(turn=(-6,-13,-7))]


def swift():
    f = Form()
    # A fast, clawed paw cut into a single sweeping diagonal.
    for j in range(3):
        x,y = -25+j*2,-3-j*7
        f.line([(x,y),(-4,y+5),(5,y+6)],-3,[1.26,3.07,1.21],"K" if j!=1 else "I")
    f.ball((5,-5,0),(14.92,14.36,7.36),"r",2.17)
    f.ball((6,-4,4),(13.41,13.43,6.32),"M",2.3)
    f.ball((6,-8,10),(9.65,6.77,2.94),"0")
    for x,y in [(-4,8),(7,12),(17,8)]:
        f.pipe([(x,y,1),(x+4,y+9,1),(x+8,y+12,1)],[4.74,2.93,.93],"S")
        f.ball((x,y,4),(5.7,6.65,5.32),"M")
        f.ball((x+1,y,8),(3.48,4.61,3),"L")
    return [f.part(turn=(0,-9,-12))]


def frail():
    f = Form()
    # Folded paper with a missing wing tip and a minus counter.
    f.plate([(-24,3),(22,21),(-6,-4)],0,4,"S",1.63)
    f.plate([(-8,-5),(-7,-17),(22,21)],1,3,"P",1.32)
    f.plate([(-5,-5),(22,21),(8,-14),(3,-9),(-1,-11)],4,4,"I",1.43)
    f.line([(-5,-4),(21,20)], 7,[1.96,1.24],"w")
    f.plate([(3,-16),(8,-20),(5,-27),(-3,-20)], 1,3,"I",1)
    f.ball((17,-10,12),(10.2,10.2,3.46),"r")
    f.ring((17,-10,14),8.73,1.46,"!")
    f.line([(12,-10),(22,-10)], 16,2.21,"S")
    return [f.part(turn=(0,-6,-1))]


def strain():
    f = Form()
    f.ball((-6,22,0),(6.35,4.21,5.66),"y",4)
    f.ball((-6,-2,0),(13.82,22,8),"f",5.11)
    f.tint((Y>15)|(Y<-19),"T")
    f.ball((-6,-2,6),(10.53,16.94,3.71),"e",4)
    f.tint((Y<-10)&(Y>-19)&(Z>7),"!")
    f.plate([(-7,12),(-13,0),(-7,0),(-9,-8),(2,5),(-4,5),(-1,12)],
            11,2,"0",1.01)
    dart(f,(15,8),(15,-21),9,4.22,"!")
    f.line([(14,6),(14,-12)],12,1.72,"L")
    return [f.part(turn=(0,-11,-7))]


def fury():
    f = Form()
    shape = [(-16,-17),(-22,-8),(-22,7),(-14,-1),(-15,13),(-7,24),
             (-5,14),(2,6),(7,12),(9,24),(17,13),(19,-1),(23,4),(21,-10),
             (13,-20),(0,-24)]
    f.plate(shape,0,8,"M",2.19)
    f.plate(rotate(shape,0,(0,-2),.83),5,6,"Y",1.72)
    f.plate([(-12,-13),(-13,-2),(-6,-4),(-1,8),(5,-3),(13,2),(12,-13),
             (4,-18),(-4,-18)],10,4,"X",1.69)
    for d in (-1,1):
        f.plate([(d*16,2),(d*3,-4),(d*3,-10),(d*12,-8)],15,3,"r",1.47)
        f.line([(d*12,-3),(d*6,-6)],18,1.37,"W")
    return [f.part(turn=(0,-8,-4))]


def build(out=OUT/"curse"):
    out = Path(out)
    out.mkdir(parents=True,exist_ok=True)
    for key,draw in zip(KEYS,(dim,hefty,storm,wither,twins,blind,
                              endure,teeth,swift,frail,strain,fury),strict=True):
        render_icon(draw(),pitch=6).save(out/(key+".png"))


if __name__=="__main__":
    build()
