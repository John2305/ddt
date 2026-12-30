"""Relief icons for the card table, the watch tower and the fruit grove."""
from pathlib import Path

import numpy as np

from emblems import Form, OUT, X, Y, Z, radial, render_icon, rotate


def spade(f, x, y, z, r=10):
    f.plate([(x+r*i,y+r*j) for i,j in [(0,1),(-.75,.16),(.75,.16)]],z,2.6,"j")
    for s in (-1,1):
        f.ball((x+.42*r*s,y-.03*r,z),(.5*r,.49*r,2.13),"j")
    f.plate([(x-r*.36,y-r*.89),(x,y),(x+r*.36,y-r*.89)],z,2,"j")


def hearts(f, x, y, z, r=8):
    for s in (-1,1):
        f.ball((x+.46*r*s,y+.32*r,z),(.57*r,.58*r,2.15),"M")
    f.plate([(x,y-r),(x-r*.77,y+.1*r),(x+r*.77,y+.1*r)],z,2.18,"M")


def club(f, x, y, z):
    for dx,dy in [(0,5),(-5,-1),(5,-1)]:
        f.ball((x+dx,y+dy,z),(4.8,4.83,2.43),"j")
    f.plate([(x-3,y-9),(x,y),(x+3,y-9)],z,2.41,"j")


def blank():
    # An unprinted ivory face with a gilded bevel and two reflected glints.
    f = Form()
    f.ball((0,0,-1), (18.27,25.29,2.35), "P", 11)
    f.ball((0,0,1), (18,25,2.03), "w", 11)
    f.ball((0,0,3), (15.36,22.27,1.53), "0", 10)
    f.ball((0,0,4), (13.76,20.67,1.47), "S", 10)
    f.plate(radial(-18,15,9,4,90,3), 6, 2.34, "X")
    f.plate(radial(17,-12,5.1,4,90,1.87), 5, 2.3, "0")
    return [f.part(turn=(-3,-17,-11))]


def sleeve():
    f = Form()
    f.plate([(-18,-24),(-14,-2),(12,4),(22,-23)], -1, 15, "m", 2.56)
    f.tint((X<0)&(Z>2),"f")
    f.ball((0,-4,0), (20,7,11.75), "v", 4)
    f.ball((0,0,0), (20.7,5.91,12), "S", 4)
    f.ball((0,3,0), (16.83,5.76,9), "e")
    f.plate(rotate([(-11,-4),(11,-4),(11,24),(-11,24)],-14), 3, 2.39, "w", 1.69)
    f.plate(rotate(radial(0,14,7,4),-14), 6, 2.4, "V", 1.04)
    f.plate([(-19,-10),(-20,-2),(19,2),(20,-6)], 11, 3.26, "w")
    f.ball((12,-4,14), (3.77,3.77,2.46), "y")
    f.line([(-13,-19),(-7,-14)],8,1.55,"i")
    return [f.part(turn=(-2,-17,-16))]


def red_pen():
    f = Form()
    # Red lacquer, brass grip and a split pen nib.
    f.pipe([(0,22,0),(0,5,0),(0,-7,0)], [5.54,6.82,5.25], "M")
    f.tint(X<0,"V")
    f.ball((0,21,0),(6.75,3.23,6.61),"y",3.78)
    f.line([(4,21),(7,19),(7,8)],3,1.85,"0")
    f.ball((0,-7,0),(7.06,2.81,6.43),"H",4.15)
    f.plate([(-5,-7),(-7,-15),(0,-27),(7,-15),(5,-7)], 1,3.27,"y")
    f.line([(0,-16),(0,-25)],4,1.12,"E")
    f.ball((0,-16,4), 2.16, "E")
    f.pipe([(17,-6,3),(17,-13,3),(17,-16,3)], [1.35,5.78,5.55], "V")
    f.ball((16,-13,8), (1.67,2.09,1.6), "t")
    return [f.part(turn=(-6,-9,-37))]


def peek():
    f = Form()
    f.plate(rotate([(-23,-17),(4,-17),(4,20),(-23,20)],10),-3,4,"v",2.41)
    f.tint(Z>=-1,"S")
    f.plate(radial(-16,-14,4.56,4), 1, 1.87, "e")
    f.line([(8,-4),(23,-22)], 3, [2.95,4.16], "H")
    f.line([(16,-14),(23,-22)], 4, 4.39, "M")
    f.ball((0,6,5), (16.84,16.74,4.3), "I")
    f.ring((0,6,7),15.42,3.35,"y")
    spade(f,0,7,10,10.85)
    f.line([(-10,10),(-8,14),(-4,16)], 11, [1.37,2.01,1.53], "S")
    return [f.part(turn=(-3,-8,3))]


def cut():
    f = Form()
    f.ball((5,-7,-4), (16.3,19.51,6.64), "v", 10)
    f.tint((Z < 2) & (abs((Z+1)%4-2)<1), "G")
    f.ball((5,-7,3),(16.51,19.5,2.28),"w",10)
    club(f,6,-11,6)
    f.plate([(-8,16),(24,6),(18,1),(12,-1),(-11,6)], 11, 4, "i")
    f.plate([(-10,9),(24,6),(17,1),(12,-1),(-11,6)], 13, 2.5, "S")
    f.line([(-24,19),(-8,11)], 11, 4.66, "M")
    f.line([(-12,5),(-5,18)], 13, 2.73, "y")
    f.ball((-21,17,15), 1.79, "y")
    return [f.part(turn=(3,-18,6))]


def chip():
    f = Form()
    radius = np.hypot(X,Y)
    theta = np.arctan2(Y,X)
    f.fill((radius<23.5)&(abs(Z)<5.4),"V")
    f.tint(np.cos(8*theta)>.41,"w")
    f.ring((0,0,5),16.45,1.74,"r")
    f.ball((0,0,5), (14.31,14.31,2.19), "v", 3.2)
    f.ring((0,0,7),13.62,1.04,"y")
    spade(f,0,1,8,10.7)
    return [f.part(turn=(7,-22,-11))]


def felt():
    f = Form()
    # A partly unrolled felt cloth with a curved betting line.
    f.plate([(-19,-17),(-19,17),(22,17),(25,-17)],-3,4,"q",2.11)
    f.tint(Z>-2,"u")
    f.line([(-11,-13),(19,-13),(19,12),(-10,12)], 1,1.35,"y")
    f.line([(-6,-11),(-3,-9),(5,-7),(12,-9),(15,-11)], 2,1.56,"0")
    f.plate(rotate([(-7,-9),(-7,9),(7,9),(7,-9)],-15,(6,4.25)),3,2.5,"w")
    f.plate(radial(6,4.5,4.3,4,74),5,2.25,"M")
    r = np.hypot(X+16,Z-3)
    f.fill((r<9.17)&(abs(Y)<=19),"q")
    f.tint((r<=9.17)&(X<-14)&(Z>=6),"u")
    f.tint((r<7.4)&(Y>=17),"g")
    f.tint((r<5.6)&(Y>=17),"D")
    f.tint((r<3.71)&(Y>=17),"u")
    return [f.part(turn=(17,-6,-9))]


def shoe():
    f = Form()
    f.ball((0,0,0), (22.13,20.32,11), "E", 8)
    f.ball((0,4,10), (15.29,15.71,6), "g", 5)
    for x in (-19,19):
        f.ball((x,2,6), (3.77,20.89,10.23), "H", 5.1)
        f.ball((x,-7,16), 2.18, "y")
    for y in (16,12,8):
        f.ball((0,y,14), (14.23,2.44,3.12), "v", 6)
        f.ball((0,y+1,15), (13.76,1.23,3.14), "M", 6)
    f.ball((0,-2,14), (15,10.24,4.77), "m", 5)
    f.ball((0,-11,14),(21.1,4.13,5.61),"H",6)
    f.ball((0,-9,19), (16.67,3.2,1.61), "D", 5)
    f.plate(rotate([(-12,-27),(-12,-8),(12,-8),(12,-27)], -6), 20,2.73,"S",1.73)
    hearts(f,-2,-18,23,6.15)
    return [f.part(turn=(0,-18,-4))]


def spare_tooth():
    f = Form()
    r = np.hypot(X+4,Y+3)
    a = np.arctan2(Y+3,X+4)
    teeth = (np.cos(9*a+.71)>.02) & (abs(a-.63)>.31)
    f.fill(((r<=17)|((r<=22)&teeth)) & (r>=8) & (abs(Z)<=5), "f")
    f.tint((Z>=3)&(r>10),"i")
    f.ring((-4,-3,5),9.34,2.12,"0")
    f.plate(rotate([(-3,-4),(2,-4),(2,-7),(9,-7),(9,7),(2,7),(2,4),(-3,4)],
                   36,(16,13)), 4,9,"H",1.51)
    f.tint((X>10)&(Y>6)&(Z>=5),"y")
    f.line([(9,19),(8,25)], 1,1.64,"X")
    f.line([(24,5),(28,3)], 1,1.71,"X")
    return [f.part(turn=(2,-18,0))]


def bent_pendulum():
    f = Form()
    f.ring((-10,19,0),5.55,2.66,"H")
    f.line([(-10,14),(-10,1),(8,4),(8,-13)],0,3.01,"y")
    f.ball((8,-13,0),(12.7,12.62,6.71),"H")
    f.ring((8,-13,4),10.58,2.08,"0")
    f.ball((8,-13,6),(8.37,8.36,4.18),"P")
    f.ball((5,-10,9),2.62,"K")
    for d in (0,7):
        f.line([(-23+d,-5),(-20+d,-14),(-14+d,-20)], 0,[1.23,2.06,1.37],"I")
    return [f.part(turn=(-3,-11,-7))]


def brass_token():
    f = Form()
    # One stamped shift tally carries the rising sun and the waning moon.
    f.plate([(-10,22),(10,22),(19,13),(19,-15),(11,-22),(-11,-22),
             (-19,-15),(-19,13)], 0,6,"H",1.74)
    f.plate([(-9,20),(9,20),(17,12),(17,-13),(10,-20),(-10,-20),
             (-17,-13),(-17,12)], 4,3,"y",1.63)
    f.fill((X*X+(Y-14)**2)<4.03**2,".")
    f.ball((0,-5,6),(14.75,13.66,1.9),"z")
    f.tint((Z>6)&(X<0),"e")
    f.ball((-7,-4,8),(6.44,9.41,1.7),"S")
    f.ball((-3,-2,9),(5.62,7.42,1.81),"e")
    f.plate(radial(6,-4,8.61,8,90,5.54),10,2.1,"0")
    f.ball((6,-4,11),(3.86,3.95,1.41),"W")
    return [f.part(turn=(-4,-19,12))]


def minute_weight():
    f = Form()
    # The narrow hand itself hangs from the chain as a counterweight.
    for j in range(3):
        f.ring((0,21-j*7,j), 5.31 if j!=1 else 2.27, 1.79,"i",1 if j!=1 else 2.21)
    f.ring((0,5,2), 7.35,3.04,"H")
    f.ring((0,5,5), 7.43,2.12,"0")
    f.plate([(-3,1),(3,1),(3,-9),(8,-13),(0,-28),(-8,-13),(-3,-9)],
            2,5,"y",1.62)
    f.plate([(0,-9),(4,-14),(0,-22),(-4,-14)], 6,2,"@",1.06)
    f.plate(radial(14,-10,5.4,4,90,2),3,2,"X")
    return [f.part(turn=(-2,-16,-23))]


def escapement():
    f = Form()
    # Opposed ruby pallets catch the teeth of the escape wheel.
    r = np.hypot(X,Y-12)
    a = np.arctan2(Y-12,X)
    f.fill(((r<=10)|((r<=14)&(np.cos(8*a)>.02))) & (r>=5) & (abs(Z+6)<=3),"i")
    f.tint((r<7)&(Z<-2),"T")
    f.line([(0,0),(0,-17)], 1,3.38,"H")
    for s in (-1,1):
        f.line([(0,-4),(s*16,0),(s*19,10),(s*18,17)], 0,
               [3.75,3.23,3.55,3.13], "y")
        f.ball((s*15,12-s*3,3),(5.67,4.14,4.28),"M",3.3)
        f.line([(0,-17),(s*6,-20),(s*7,-25)], 1,2.52,"L")
    f.ball((0,-5,3), (7.32,7.32,3.3),"H")
    f.ring((0,-5,5),5.82,1.92,"0")
    f.ball((0,-5,6),3.74,"e")
    return [f.part(turn=(2,-12,-13))]


def night_bell():
    f = Form()
    f.pipe([(0,13,0),(0,22,0)],4.14,"H")
    f.ball((0,20,0),(7.22,4.37,5.72),"y")
    f.ball((0,0,0),(16.34,17.33,15.61),"m")
    f.fill((Y>=-11)&(Y<4)&(np.hypot(X,Z)<17-(Y+4)*.23),"m")
    f.ball((0,-12,0),(21,4,18.47),"N",3.5)
    f.tint((Y<-13)&(Y>=-16),"^")
    f.ball((0,-17,0),5.71,"0")
    f.ball((-2,2,16),(9.32,9.41,2.2),"0")
    f.ball((2,4,16),(8.47,8.13,2.32),"m")
    f.plate(radial(8,7,4.43,4,90,1.62),19,2,"W")
    for s in (-1,1):
        f.line([(19*s,10),(22*s,5),(23*s,0)], 1,1.89,"^")
        f.line([(24*s,14),(27*s,9),(29*s,2)], 1,1.48,"%")
    return [f.part(turn=(-5,-11,-8))]


def warden_key():
    f = Form()
    f.ring((0,13,0),10,3.74,"y")
    f.ring((0,13,2),8.1,1.96,"H")
    for x in (-8,0,8):
        f.ball((x,23,0), (2.77,4.28,3.44), "L", 5)
    f.line([(-9,21),(9,21)], 0,2.48,"y")
    f.line([(0,4),(0,-26)], 0,3.81,"y")
    f.ball((0,2,0), (6.62,4,4),"x")
    f.ball((0,2,4),2.75,"K")
    for y in (-14,-24):
        f.line([(0,y),(11,y),(11,y+2)], 0, 2.83,"0")
    return [f.part(turn=(-3,-18,-39))]


def overwound():
    f = Form()
    f.ring((0,21,0),5.6,2.23,"H")
    f.ball((0,14,0),(6.48,3.81,4.23),"y")
    f.ball((0,-5,0),(20,20,7.54),"H")
    f.ball((0,-5,6),(17,17,3.75),"w")
    f.ring((0,-5,7),17.84,2.56,"0")
    for a in range(0,360,90):
        f.line(rotate([(12,0),(15,0)],a,(0,-5)),10,1.57,"E")
    f.line([(-6,0),(0,-5),(6,5)],10,1.85,"e")
    f.ball((0,-5,11),2.68,"M")
    coil = [(15+rad*np.cos(t),15+rad*np.sin(t))
            for t,rad in zip(np.linspace(-2.2,7.5,25),np.linspace(12.5,2.3,25))]
    f.line([(8,0)]+coil, 14,1.91,"M")
    f.line([(-19,11),(-23,17)],0,1.61,"!")
    f.line([(-13,15),(-14,22)],0,1.66,"!")
    return [f.part(turn=(2,-10,9))]


def hollow_pit():
    f = Form()
    # A hard grooved stone with the kernel gone, open all the way through.
    f.ball((0,-1,0), (17.78,21.31,12.72),"H")
    f.pipe([(0,9,0),(0,26,0)], [13,1.64], "H")
    f.tint(Y<-15,"x")
    for s in (-1,1):
        f.pipe([(s*3,19,5),(s*9,9,10),(s*13,-4,9),(s*9,-16,6),(s*4,-20,4)],
               [1.9,2.82,2.51,2.35,1.56],"G")
        f.pipe([(s*8,14,4),(s*15,5,6),(s*17,-5,4)], [1.6,1.85,1.55], "x")
    radius=(X/6.34)**2+((Y+1)/11.18)**2
    f.tint(radius<1.57,"E")
    f.fill(radius<=1,".")
    f.plate([(7,13),(12,21),(21,22),(14,13)], 1,3.33,"C")
    return [f.part(turn=(-5,-12,-17))]


def bent_ladder():
    f = Form()
    for s in (-1,1):
        f.pipe([(s*12-6,-24,0),(s*12+5,-2,0),(s*12+5,5,0),(s*12-6,25,0)],
               [3.16,3.54,3.44,2.67],"F")
    for x,y,a in [(-3,-18,3),(3,-7,-8),(4,5,6),(-2,17,10)]:
        posts = rotate([(-14,0),(14,0)],a,(x,y))
        f.line(posts, 3, 2.64, "G")
        for u,v in posts:
            f.ball((u,v,5), 1.96, "E")
    f.line([(-3,-1),(-12,1)],5,1.88,"y")
    f.line([(-12,-3),(-3,-2)],5,1.88,"y")
    f.plate([(13,11),(19,19),(26,20),(23,14)], 0, 3,"u")
    return [f.part(turn=(2,-12,-9))]


def cracked_bell():
    f = Form()
    # A brass orchard jingle bell, tied with a ribbon. A deep fault splits the lip.
    f.ball((0,-5,0),(19.89,18.71,17.58),"y")
    f.tint(Y < -8,"H")
    f.ball((0,-5,0), (21.59,3.23,18.39),"L",2.91)
    f.ball((-7,3,15), (4.53,2.84,1.54),"w")
    f.ring((0,14,0),6.6,2.86,"H")
    for s in (-1,1):
        f.line([(0,18),(s*11,26),(s*17,23),(s*15,15),(0,17)],6,2.51,"M")
        f.ball((s*8,-13,15), (4.14,4.23,3.16),"D")
    f.line([(-8,-13),(8,-13)],16,2.04,"D")
    f.ball((0,18,9),4.8,"!")
    crack = [(-2,-25),(-4,-17),(1,-11),(-2,-6),(3,3),(1,-5),(6,-11),(1,-19),(3,-25)]
    f.plate(crack, 12, 14,"D",1.37)
    f.plate([(0,-25),(-2,-18),(1,-14),(0,-19),(2,-25)], 0, 43,".")
    f.fill(Y<-23,".")
    return [f.part(turn=(0,-11,8))]


def sap_bucket():
    f = Form()
    f.pipe([(-18,4,0),(-18,14,0),(-12,21,0),(0,24,0),(12,21,0),(18,14,0),(18,4,0)],
           2.47,"f")
    radius = np.hypot(X,Z)
    a = np.arctan2(Z,X)
    f.fill((radius <= 18 + .15*Y) & (Y>=-22)&(Y<=9),"F")
    f.tint((np.cos(a*11)>.79) & (Y<10),"E")
    for y in (-17,4):
        f.fill((radius<=19.51+.15*y)&(abs(Y-y)<2.32),"i")
    f.ball((0,9,1),(18.84,2.81,18.45),"L")
    f.ball((5,10,2),(6.7,4.61,6.67),"H")
    f.plate([(6,7),(8,16),(16,21),(24,20),(20,12),(12,8)],11,2.5,"C")
    f.line([(7,8),(17,16)],14,1.64,"B")
    for x,h in [(-12,1),(-4,-10),(9,-5)]:
        z = 19-.025*x*x
        f.pipe([(x,9,z-6),(x,7,z),(x,h,z-.58)], [4.23,4.17,2.71],"L")
        f.ball((x,h,z),3.56,"L")
    f.line([(-5,4),(-5,-6)],22,[1.35,1.25],"W")
    return [f.part(turn=(8,-14,1))]


def pruning_hook():
    f = Form()
    blade = [(-9,0),(-15,8),(-16,17),(-10,24),(0,27),(10,24),(16,14),
             (15,5),(11,-1),(10,10),(6,15),(0,16),(-6,11),(-4,3)]
    f.plate(blade,0,4.53,"i",1.92)
    f.line([(-6,2),(-9,11),(-4,18),(5,18),(11,13),(12,3)],
           3,[2.03,2.32,2.84,2.18,1.92,1.07],"S")
    f.line([(-10,2),(-5,-5)],1,4.35,"y")
    f.pipe([(-7,-4,-1),(-4,-19,0),(-6,-25,0)], [4.1,4.63,4.03],"F")
    for i in range(3):
        f.line([(-9,-9-4*i),(0,-11-4*i)],3,1.88,"u")
    f.ball((-6,-25,3),2.61,"L")
    return [f.part(turn=(1,-10,-26))]


def windfall():
    f = Form()
    # A caught apple deforms the net. Open knots keep the mesh visible.
    f.ball((0,6,0), (11,10,9.47),"M")
    f.ball((-3,10,8), 2.63,"!")
    f.line([(0,13),(2,21)], 2, 1.91,"E")
    f.plate([(1,18),(5,23),(14,25),(11,20),(7,18)], 3,2.72,"C")
    for s in (-1,1):
        f.line([(s*24,1),(s*19,-14),(s*8,-23),(0,-25)],0,2.13,"F")
        f.line([(s*23,2),(s*6,-17),(-s*4,-23)],5,1.85,"v")
        f.line([(s*10,-1),(-s*11,-20)],6,1.69,"v")
        f.line([(s*16,-15),(s*5,-3)],5,1.61,"G")
        f.ball((s*24,2,0), 4.24, "u")
    f.line([(-23,2),(-15,-2),(0,-5),(15,-2),(23,2)],9,2.68,"H")
    f.line([(-19,-13),(0,-17),(19,-13)],8,1.84,"G")
    return [f.part(turn=(0,-10,5))]


def preserve_jar():
    f = Form()
    f.ball((0,-6,0), (18.76,18.8,15.12),"I",3.37)
    f.tint((Y<8)&(Y>-21)&(abs(X)<16),"H")
    for x,y,r,ink in [(-9,-4,6.43,"M"),(7,-2,7.46,"!"),(4,-14,6.92,"y"),(-7,-13,6.25,"c")]:
        f.ball((x,y,12), (r,r,6.64),ink)
    f.pipe([(-14,-12,10),(-14,-3,11),(-11,5,11)], [1.26,2.11,1.04],"S")
    f.ball((0,13,0),(16.35,7.11,14.83),"w",4.73)
    for i in range(14):
        theta = i*2*np.pi/14
        f.pipe([(12*np.cos(theta),13,10*np.sin(theta)),
                (17*np.cos(theta),7,14.5*np.sin(theta))],4.28,"w")
    checks = ((X+3)//7+(Z+3)//7) % 2 == 1
    f.tint((Y>=5) & (Y<=19) & checks, "M")
    f.ball((0,6,14), (16.54,3.12,4.63), "v", 6)
    f.line([(-16,13),(16,13)],14,1.65,"y")
    f.ball((0,13,16),3.62,"E")
    return [f.part(turn=(6,-14,-5))]


def last_peach():
    f = Form()
    f.ball((-6,-1,0),(15.32,16.13,16.57),"t")
    f.ball((6,-3,-1),(15.83,16.18,15.14),"t")
    f.pipe([(1,-3,0),(6,-23,0)],[15.06,1.48],"t")
    f.tint((Y<-12+.31*X)&(Z<8),"!")
    f.tint(((X+8)**2+(Y-9)**2<135)&(Z>3),"s")
    f.pipe([(-1,11,10),(4,7,13),(7,1,14),(8,-6,13)], [1.39,1.34,1.28,1.03],"!")
    f.ball((-10,6,15), (4.13,2.17,1.52),"w")
    f.line([(-1,9),(1,17),(-4,23)], 1,2.65,"E")
    f.plate([(0,16),(7,24),(21,25),(16,17),(9,14)],3,3.25,"u",1.71)
    f.line([(3,16),(16,22)],5,[1.67,1.13],"~")
    return [f.part(turn=(-6,-5,9))]


RELICS = dict(
    suits_blank=blank, suits_sleeve=sleeve, suits_red_pen=red_pen,
    suits_peek=peek, suits_cut=cut, suits_chip=chip, suits_felt=felt, suits_shoe=shoe,
    tower_spare_tooth=spare_tooth, tower_bent_pendulum=bent_pendulum,
    tower_brass_token=brass_token, tower_minute_weight=minute_weight,
    tower_escapement=escapement, tower_night_bell=night_bell,
    tower_warden_key=warden_key, tower_overwound=overwound,
    orchard_hollow_pit=hollow_pit, orchard_bent_ladder=bent_ladder,
    orchard_cracked_bell=cracked_bell, orchard_sap_bucket=sap_bucket,
    orchard_pruning_hook=pruning_hook, orchard_windfall=windfall,
    orchard_preserve_jar=preserve_jar, orchard_last_peach=last_peach,
)


def build(folder=OUT / "relic"):
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    for name, make in RELICS.items():
        render_icon(make()).save(folder / (name+".png"))


if __name__ == "__main__":
    build()
