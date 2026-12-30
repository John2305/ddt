"""Small reliefs for the rainforest and sanctuary expeditions."""
from pathlib import Path

import numpy as np

from emblems import Form, OUT, X, Y, Z, radial, rotate, render_icon


def leaf(f, center, angle, size, z, ink="C", vein="Q"):
    outline = [(0,0),(3,5),(9,7),(18,6),(14,0),(9,-3),(4,-3)]
    f.plate(rotate(outline,angle,center,size), z, 2.7, ink, 1.42)
    f.line(rotate([(0,0),(7,2),(15,5)],angle,center,size),
           z+2, [1.72,1.33,1.03], vein)


def liana():
    f = Form()
    # Two strands climb over one another around the loop.
    for offset,ink in [(0,"F"),(np.pi,"B")]:
        knots = []
        for t in np.linspace(0,2*np.pi,39):
            r = 17.5+1.83*np.sin(t*7+offset)
            knots.append((r*np.cos(t), r*np.sin(t), 2.2*np.cos(t*7+offset)))
        f.pipe(knots, 3.61, ink)
    for theta in (44,59,74):
        f.line(rotate([(11,0),(24,0)],theta), 2, 2.3, "G")
    f.pipe([(9,13,4),(19,11,4),(25,15,4),(23,23,4)], [3.6,3.6,2.9,1.4], "u")
    leaf(f, (-14,9), 86, .88, 6)
    leaf(f, (-13,8), 181, .77, 7, "u", "~")
    leaf(f, (4,-17), -29, 1.08, 6)
    return [f.part(turn=(0,-12,4))]


def bamboo():
    f = Form()
    r = np.hypot(X,Z)
    f.fill((r<=12) & (Y>=-23) & (Y<=23), "B")
    f.tint((X<0) & (Z>3), "C")
    f.tint((abs(X+6)<1.6) & (Z>5), "~")
    f.tint(Y>19, "G")
    for y in (-17,3):
        f.fill(((r-11)**2+(Y-y)**2)<3.21**2, "q")
        f.fill(((r-11)**2+(Y-y-1.8)**2)<2.71**2, "R")
    f.fill((r<9.1) & (Y>=13), ".")
    f.tint((r<10.1) & (Y>=12) & (Y<22), "U")
    f.tint((r<9.2) & (Y==12), "D")
    f.line([(10,3),(15,6),(18,13)], 1, [2.26,1.74,1.12], "q")
    leaf(f, (15,6), -6, .77, 3, "u","~")
    return [f.part(turn=(23,2,-23))]


def moss():
    f = Form()
    # A rolled edge and a soft tufted cushion over crossed root fibres.
    f.ball((0,-6,0),(23.8,9.6,17.6),"E",4.3)
    f.tint(Y<-10,"F")
    for z in (-10,0,10):
        f.pipe([(-20,-10,z),(-16,-13,z),(0,-15,z),(16,-13,z),(20,-10,z)],2.06,"G")
    f.ball((0,0,0),(24,10.4,18.1),"B",3.65)
    for i,x in enumerate(range(-18,19,9)):
        for j,z in enumerate((-12,0,12)):
            h = (i+j*2)%3
            f.ball((x,4+h,z),(7.5,6.6+h*.52,7.39),"C" if h else "B",2.42)
    for x in (-15,-4,8,19):
        f.pipe([(x,3,16),(x-1,-2,17),(x,-5+(x%3),16)], [4,4.45,3.04], "C")
    for theta in range(0,360,72):
        x,y = rotate([(4,0)],theta,(-8,10))[0]
        f.ball((x,y,17), 2.98,"w")
    f.ball((-8,10,20),3.01,"y")
    for x in (5,12):
        f.pipe([(x,8,11),(x+3,13,13),(x+4,17,13)], [2.1,2.5,1.1], "~")
    return [f.part(turn=(14,-19,-4))]


def beehive():
    f = Form()
    # Cut open the comb, leaving its empty hexagonal cells visible.
    f.line([(-19,14),(-9,18),(2,18),(11,22),(21,22)], -5, [2,4,4.7,3.7,2.2], "F")
    leaf(f,(10,20),-43,.89,1)
    for row,y in enumerate((10,-2,-14)):
        for x in ((-7,7) if row!=1 else (-14,0,14)):
            f.plate(radial(x,y,7.84,6), 0, 8, "H", 1.36)
            f.plate(radial(x,y,7.3,6), 5, 2, "0", 1.19)
    for y in (10,-2,-14):
        for x in ((-7,7) if y!=-2 else (-14,0,14)):
            f.plate(radial(x,y,4.8,6), 6, 11, ".", .57)
            f.plate(radial(x,y,4.92,6), 0, 1.7, "E", .57)
    return [f.part(turn=(2,-14,-6))]


def seedling():
    f = Form()
    f.pipe([(0,-20,0),(-2,-8,0),(0,5,0),(4,10,0)], [4.3,3.65,2.81,1.95], "u")
    f.ball((0,-16,0), (11.6,8.66,8.46), "F")
    f.line([(-9,-16),(-3,-22),(3,-22),(8,-17)], 5, [1.5,2.9,2.82,1.41], "H")
    f.line([(-4,-9),(-1,-14),(-2,-19)], 8, 1.88, "D")
    leaf(f,(-1,3),142,1.32,1,"u","~")
    leaf(f,(0,5),16,1.53,3,"C","Q")
    f.ball((-15,15,4),(3.1,1.7,1.9),"I")
    return [f.part(turn=(-6,-8,-5))]


def claw():
    f = Form()
    # Three sweeping ivory prongs lashed together with a young vine.
    f.ring((0,18,-1),6.4,3.45,"q")
    f.pipe([(0,14,-1),(0,1,-1),(0,-5,-1)], [5.4,6.41,5.74], "F")
    for side in (-1,1):
        f.pipe([(0,1,1),(side*14,-2,1),(side*20,-10,0),(side*20,-18,2),(side*15,-24,6)],
               [5.1,5.2,4.5,3.3,1.7], "v")
    f.pipe([(0,2,5),(0,-5,9),(0,-14,10),(0,-24,15)], [5.2,5,3.9,1.48], "S")
    f.tint((Y < -15) & (Z < 7), "G")
    for h in (2,7,12):
        f.line([(-8,h-2),(9,h+2)], 6, 2.98, "u" if h!=7 else "C")
    leaf(f, (8,7), 12, .96, 7)
    return [f.part(turn=(1,-14,15))]


def palm():
    f = Form()
    for i,angle in enumerate(range(-72,73,24)):
        panel = [(-4,8),(-6,21),(-4,30),(0,36),(5,29),(6,20),(3,8),(0,1)]
        center = (0,-11)
        length = 1-.003*abs(angle)
        rib = rotate([(0,0),(0,18),(0,31)],angle,center,length)
        f.plate(rotate(panel,angle,center,length), 0, 4, "u" if i%2 else "C")
        f.line(rib,3,[2.1,1.53,1.04],"R")
    f.line([(0,-11),(0,-24)],3,[3.8,3.06],"F")
    f.ball((0,-13,4), (6.14,3.75,3.93), "y", 3)
    return [f.part(turn=(-4,-9,-9))]


def acorn():
    f = Form()
    f.ball((0,0,0), (19,19,16), "H")
    f.fill(Y < -8, ".")
    f.ball((0,-8,0), (15,3.35,14), "E")
    f.pipe([(0,13,0),(1,21,0),(5,25,0)], [4.8,3.6,2.07], "F")
    cap = ((X/21)**2+((Y-5)/14)**2+(Z/18)**2 <= 1) & (Y >= 4)
    f.fill(cap,"F")
    f.tint(cap & ((abs((X+Y)%12-6)<1.62) | (abs((X-Y)%12-6)<1.62)), "E")
    f.ball((0,3,0), (22.5,3.4,18.44), "G", 3.62)
    for s in (-1,1):
        f.pipe([(s*16,4,7),(s*18,-5,7),(s*15,-16,11)],
               [4.07,5.05,4.05], "H")
        f.ball((s*15,-9,13), 2.71, "y")
    f.ball((0,-3,15), (3.58,9.45,3.24), "y", 4.52)
    f.ball((0,3,19), 2.37, "0")
    f.pipe([(-15,-14,10),(-7,-21,10),(6,-21,10),(15,-14,10)], 2.24, "E")
    f.ball((5,-21,10), (4.16,3.16,3.17), "L", 4)
    leaf(f,(0,18),149,1.09,7,"u","~")
    return [f.part(turn=(2,-16,-5))]


def cymbal():
    scene = []
    for s in (-1,1):
        f = Form()
        f.ball((0,0,0), (17.61,17.61,3.22), "H", 2.4)
        f.ring((0,0,2),16,1.92,"0")
        f.ball((0,0,3), (14.48,14.48,2.67), "y")
        f.ball((0,0,6), (8.17,8.17,5.2), "H")
        f.ring((0,0,7),7.2,1.61,"L")
        f.ball((0,0,10), (5.16,5.16,2.81), "y")
        f.pipe([(0,0,12),(s*3,6,14),(s*8,5,15),(s*8,-3,14),(s*12,-9,14)],
               [2.51,2.32,2.32,2.72,1.47], "M")
        f.line([(s*8,-1),(s*13,-4),(s*17,-3)], 15, [2.48,2.6,1.24], "!")
        scene.append(f.part(at=(11*s,-6*s,s*9), turn=(4,s*34,s*18)))
    return scene


def bell():
    f = Form()
    f.ring((0,19,0),6.52,3.76,"i")
    r = np.hypot(X,Z)
    width = np.interp(Y,[-16,-12,-8,7,14,17],[22,19,16,14,10,5])
    f.fill((r<width) & (Y<=17) & (Y>=-16),"i")
    f.tint(Y < 8,"f")
    f.tint((Y<8) & (Y>-10) & (abs(X)<11),"i")
    f.tint((abs(Y-8)<2) | (abs(Y+10)<2),"T")
    f.tint(Y < -13,"e")
    f.fill((Y<=-13) & (r<15), ".")
    for x in (-10,10):
        f.ball((x,0,11),(2.37,2.38,2.37),"T")
    f.plate(radial(0,0,6.35,4), 16, 3.66, "e")
    f.plate(radial(0,0,3.31,4), 18, 3.21, "K")
    f.line([(0,-11),(0,-20)],0,2.46,"z")
    f.ball((0,-20,0),5.91,"y")
    return [f.part(turn=(-17,-14,-11))]


def tassel():
    f = Form()
    f.ring((0,18,-2),7.12,2.86,"M",1.24)
    for s in (-1,1):
        f.line([(0,16),(s*9,10),(0,4),(s*12,-1),(s*15,6),(s*6,11),(0,6)],
               0, 2.66, "M")
    f.ball((0,10,4), 5.9, "y")
    f.ball((0,10,8), 3.6, "0")
    f.plate([(-6,2),(-13,-19),(-8,-22),(6,-24),(14,-21),(6,1)],-1,4,"r")
    for j in range(-3,4):
        x = 3.92*j
        f.pipe([(j*1.2,1,-1),(x*.68,-13,-1),(x+2,-22-2*np.cos(j),-1)],
               [2.25,3.56,2.67], "M" if j%2 else "V")
        f.line([(j,-4),(x*.7,-15),(x+2,-23)], 2, [1.27,1.87,1.14],
               "M" if j%2 else "V")
    f.ball((0,1,1), (8.66,4.32,7.4),"H",3.5)
    f.ball((0,2,2), (9.01,2.53,7.6),"0",3.5)
    return [f.part(turn=(0,-9,12))]


def mirror():
    f = Form()
    f.pipe([(0,-6,-1),(0,-22,-1),(0,-26,-1)],[5.4,3.6,4.16],"H")
    f.ball((0,-15,-1), (5.37,3.21,4.15), "y", 3.4)
    f.ball((0,8,0), (18.43,19.17,6), "H")
    f.ring((0,8,3),16.89,3.4,"y",1.03)
    f.ball((0,8,4), (14.52,15.37,4.23), "J")
    f.tint((Z>=6) & (X-Y<2) & (X-Y>-11) & (X*X+(Y-8)**2<195), "I")
    f.tint((Z>=6) & (X-Y<-15) & (X*X+(Y-8)**2<195), "%")
    for a in range(0,360,60):
        f.line(rotate([(0,0),(13.42,0)], a+30, (0,8)), 9, 1.92, "@")
        for s in (-1,1):
            f.line(rotate([(7.5,0),(11,s*3.48)], a+30, (0,8)), 10, 1.49, "S")
    f.plate(radial(0,8,3.88,6), 11, 2.4, "S")
    f.plate(radial(-18,19,5.41,4,90,1.84), 8, 2.35, "W")
    return [f.part(turn=(2,-15,-24))]


def weight():
    f = Form()
    # A jeweller's weight with a square bail and an inlaid gold nugget.
    f.line([(-8,10),(-8,21),(8,21),(8,10)], 0, 3.61, "z")
    f.line([(-7,14),(-7,21),(7,21),(7,14)], 2, 2.44, "L")
    w = 16.3-.32*Y
    f.fill((Y<=12)&(Y>=-20)&((X/w)**6+(Z/(w*.77))**6<1), "e")
    f.tint((Z>3) & (abs(X) < .86*w), "f")
    f.tint((Y < -15)|(Y>8), "L")
    f.tint(Y < -18, "z")
    f.plate([(-10,-10),(-7,0),(-1,3),(6,2),(10,-9),(4,-13)], 13, 4.36, "H")
    f.plate([(-10,-10),(-7,0),(0,-2),(4,-13)], 16, 2, "y")
    f.plate([(-7,0),(-1,3),(6,2),(0,-2)], 17, 2.2, "X")
    return [f.part(turn=(1,-19,1))]


def hairpin():
    f = Form()
    for s in (-1,1):
        f.pipe([(s*5,13,0),(s*5,2,0),(s*4,-16,0),(s*4,-28,1)],
               [3.77,3.21,2.29,1.14], "0")
    f.line([(-8,5),(8,5)], 2, 3.31, "H")
    f.pipe([(6,14,0),(15,12,0),(18,6,0),(18,-3,0)], 1.65, "y")
    f.ball((18,-7,0), (3.76,5.61,3.33), "~")
    for a in range(0,360,72):
        x,y = rotate([(0,8)], a, (0,15))[0]
        f.ball((x,y,3), (6.16,6.54,3.92), "u")
        f.ball((x,y+1,5), (5.45,5.24,3.17), "~")
    f.ball((0,15,8), 5.31, "0")
    f.ball((-1,17,12), 1.65, "S")
    return [f.part(turn=(-6,-14,-38))]


def frieze():
    f = Form()
    # A curved eave tile. The curled cloud is carved in low relief.
    f.plate([(-18,-15),(-18,9),(18,9),(18,-15)], 0, 15, "P", 2.46)
    f.tint(Y<-10,"g")
    f.tint(Z>6,"h")
    f.plate([(-20,11),(-9,17),(0,22),(9,17),(20,11)],0,12,"g")
    for x in (-9,0,9):
        f.line([(x*.6,18),(x,11)],7,2.2,"h")
    f.ball((0,22,0),3.68,"L")
    for s in (-1,1):
        f.line([(18*s,-13),(18*s,8)],9,2.49,"q")
        f.line([(18*s,-13),(18*s,-10)],10,2.96,"L")
    f.line([(-26,18),(-19,11),(-11,9),(11,9),(19,11),(26,18)], 0,
           [2.58,4.45,4.55,4.55,4.45,2.58], "q")
    f.line([(-26,18),(-19,11),(-11,9),(11,9),(19,11),(26,18)], 6,
           [2.03,3.8,3.8,3.8,3.8,2.03], "I")
    f.line([(-21,-17),(21,-17)], 8, 2.74, "P")
    f.line([(-22,-20),(22,-20)], 10, 2.26, "i")
    f.line([(-17,-6),(-14,-2),(-9,-1),(-6,3),(0,4),(6,1),(6,-4),(2,-7),(-2,-6)],
           10, 2.2, "0")
    f.line([(8,-6),(13,-4),(16,0)], 10, 2.08, "L")
    return [f.part(turn=(9,-21,1))]


def clapper():
    f = Form()
    f.ball((-6,-8,0), (19.52,14.74,15.45), "H", 2.52)
    f.ball((-6,-16,0), (16.61,7.42,15.21), "x", 2.6)
    f.tint((Y>-6) & (X<-7),"L")
    f.ball((2,-9,14), 5.65, "D")
    f.pipe([(-24,-5,6),(-17,-8,13),(-10,-10,15),(3,-9,15)], 2.06, "D")
    f.line([(-16,-14),(-6,-17),(3,-16)], 13, 1.73, "L")
    f.pipe([(-12,18,6),(12,6,6),(26,-4,6)], [2.84,2.17,3.08], "F")
    f.ball((-12,18,6), (9.35,8.74,8.74), "G")
    f.tint((Y>=15) & (Y<19) & (X<-2), "M")
    f.ball((18,2,6), 3.34, "L")
    return [f.part(turn=(-2,-10,2))]


RELICS = dict(
    jungle_liana=liana, jungle_bamboo=bamboo, jungle_moss=moss,
    jungle_beehive=beehive, jungle_seedling=seedling, jungle_claw=claw,
    jungle_palm=palm, jungle_acorn=acorn,
    temple_cymbal=cymbal, temple_bell=bell, temple_tassel=tassel,
    temple_mirror=mirror, temple_weight=weight, temple_hairpin=hairpin,
    temple_frieze=frieze, temple_clapper=clapper,
)


def build(folder=OUT / "relic"):
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    for name, make in RELICS.items():
        render_icon(make()).save(folder / (name+".png"))


if __name__ == "__main__":
    build()
