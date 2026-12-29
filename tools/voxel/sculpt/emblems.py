"""Tiny relief sculptures for the action bar. All dimensions are in model voxels.

Run this script to rebuild the item, boost and signal PNGs. The sprites use
the same materials, camera, mesh filtering and key light as the model sheets.
"""
import math
from pathlib import Path
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from preview import PAL, actor, fitted
from voxels import ASSETS, place, rotation


R = 32
X, Y, Z = np.ogrid[-R:R+1, -R:R+1, -R:R+1]
X, Y, Z = [q.astype(np.float32) for q in (X, Y, Z)]
OUT = Path(ASSETS).parent / "icons"


def radial(x, y, radius, sides, angle=90, inner=None):
    """Polygon or star outline counterclockwise from angle."""
    count = sides * 2 if inner else sides
    points = []
    for i in range(count):
        a = math.radians(angle + 360 * i / count)
        r = inner if i % 2 and inner else radius
        points.append((x + r*math.cos(a), y + r*math.sin(a)))
    return points


def rotate(line, angle, center=(0, 0), scale=1):
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    return [(center[0]+scale*(x*c-y*s), center[1]+scale*(x*s+y*c)) for x, y in line]


class Form:
    """Build a palette-indexed solid in a 65-cube workspace about the origin."""

    def __init__(self):
        self.grid = np.zeros((2*R+1,)*3, np.uint8)

    def fill(self, mask, ink):
        np.copyto(self.grid, PAL.index[ink], where=mask)
        return self

    def tint(self, mask, ink):
        return self.fill(mask & (self.grid > 0), ink)

    def ball(self, pos, radii, ink, power=2):
        if np.isscalar(radii):
            radii = (radii,)*3
        x, y, z = pos
        a, b, c = radii
        return self.fill((abs((X-x)/a)**power + abs((Y-y)/b)**power
                          + abs((Z-z)/c)**power) <= 1, ink)

    def pipe(self, points, radius, ink):
        """Continuous rounded tube. A list of radii makes a tapered stroke."""
        if np.isscalar(radius):
            radius = [radius] * len(points)
        for (x,y,z),(ex,ey,ez),r0,r1 in zip(points, points[1:], radius, radius[1:]):
            a,b,c = ex-x,ey-y,ez-z
            t = np.clip(((X-x)*a + (Y-y)*b + (Z-z)*c) / (a*a+b*b+c*c), 0, 1)
            self.fill((X-x-a*t)**2 + (Y-y-b*t)**2 + (Z-z-c*t)**2 <= (r0+(r1-r0)*t)**2, ink)
        return self

    def line(self, points, z, radius, ink):
        return self.pipe([(x,y,z) for x,y in points], radius, ink)

    def plate(self, poly, z, depth, ink, bevel=1.2):
        """Extrude a closed profile with a rounded rim and a shallow bevel."""
        inside = np.zeros((2*R+1,2*R+1,1), bool)
        d = np.full(inside.shape, np.inf, np.float32)
        for (x,y),(u,v) in zip(poly, poly[1:]+poly[:1]):
            a,b = u-x,v-y
            if b:
                inside ^= ((Y>y)!=(Y>v)) & (X < x+(Y-y)*a/b)
            t = np.clip(((X-x)*a+(Y-y)*b)/max(.001,a*a+b*b),0,1)
            np.minimum(d, (X-x-t*a)**2+(Y-y-t*b)**2, out=d)
        return self.fill(np.where(inside,0,d) + np.maximum(abs(Z-z)-depth*.5,0)**2 <= bevel**2, ink)

    def ring(self, pos, radius, tube, ink, aspect=1):
        x,y,z = pos
        return self.fill((np.hypot(X-x,(Y-y)/aspect)-radius)**2+(Z-z)**2 <= tube*tube, ink)

    def part(self, at=(0,0,0), turn=(0,0,0), scale=1):
        """Return a (grid, world matrix, smooth) tuple for studio.shot."""
        filled = np.argwhere(self.grid)
        lo, hi = filled.min(0), filled.max(0)+1
        assert np.all(lo>0) and np.all(hi<=2*R), "sculpture reaches the workspace boundary"
        grid = self.grid[tuple(slice(a,b) for a,b in zip(lo,hi))]
        offset = place(np.eye(3),lo-R-.5)
        return grid, place(rotation(*turn)*scale,at) @ offset, True


def render_icon(scene, pitch=9):
    """Fit against the true silhouette, leaving a small alpha margin."""
    im = fitted(scene, 352, 352, pitch=pitch, ss=3, pad=.98)
    crop = im.crop(im.getbbox())
    crop.thumbnail((236,236),Image.Resampling.LANCZOS)
    icon = Image.new("RGBA",(256,256))
    icon.paste(crop,((256-crop.width)//2,(256-crop.height)//2))
    return icon


def plus(f, pos, r, ink="W"):
    x,y,z = pos
    h = r*.37
    f.ball(pos,(r,h,2.8),ink,6)
    f.ball(pos,(h,r,2.8),ink,6)


def heart(f, x, y, z, r, ink):
    f.ball((x-r*.42,y+r*.31,z),(r*.59,r*.61,r*.5),ink)
    f.ball((x+r*.42,y+r*.31,z),(r*.59,r*.61,r*.5),ink)
    f.ball((x,y-r*.14,z),(r*.86,r*.55,r*.5),ink)
    f.fill((Y<=y) & (abs(X) + abs(Y-y)*.86 + .65*(Z-z)**2/r < .91*r) &
           (abs(Z-z) < r*.48),ink)


def dart(f, start, end, z, r, ink):
    """Open arrow with a chunky shaft and a flared point."""
    x,y = start
    u,v = end
    angle = math.degrees(math.atan2(v-y,u-x))
    tip = rotate([(0,0),(-3*r,2.35*r),(-3*r,-2.35*r)],angle,end)
    join = rotate([(-2*r,0)],angle,end)[0]
    f.line([start,join],z,r,ink)
    f.plate(tip,z,r*1.3,ink)


def stone_ball(f,x,y,z,r,body="f",band="y"):
    f.ball((x,y,z),r,body)
    f.tint((abs(X-x)<r+.1) & (abs(Y-y)<r+.1) & (Z>z) &
           (abs(X-x+.45*(Y-y)-r*.38)<r*.2),band)
    f.ball((x-r*.44,y+r*.42,z+r*.71),(r*.22,r*.17,r*.12),"w")


def fireball(f,x,y,z,r):
    f.plate(rotate([(0,-1),(-1.8,-.46),(-1.23,-.22),(-2.6,.44),
                    (-1.44,.36),(-1.8,.87),(0,1)],0,(x,y),r),z,2.6,"c")
    f.line([(x-r*1.65,y),(x,y)],z+2,[r*.12,r*.54],"X")
    stone_ball(f,x,y,z,r)


def double():
    f=Form()
    fireball(f,0,10,0,10)
    fireball(f,11,-10,3,10)
    return [f.part(turn=(0,-5,16))]


def fork():
    f=Form()
    for side in (-1,0,1):
        tip = (11 if side else 22,side*18)
        f.line([(-23,0),(-9,0),tip],-2,[2,3.2,4],"P")
        f.line([(-23,0),(-9,0),tip],1,[.9,1.5,2.8],"K")
        stone_ball(f,*tip,2,7,"e","X")
    return [f.part(turn=(0,-6,10))]


def damage():
    f=Form()
    f.plate([(-16,-14),(-20,-5),(-18,8),(-11,0),(-9,10),(0,26),(5,20),(10,5),
             (16,13),(20,-2),(18,-12),(9,-20),(-6,-21)],0,8,"b",1.8)
    f.plate([(-13,-12),(-14,-2),(-8,-6),(0,17),(5,9),(9,-3),(14,1),(12,-13),
             (4,-20),(-7,-19)],5,4,"Y")
    for y in (-12,1):
        f.plate(rotate([(-10,0),(0,8),(10,0),(10,-5),(0,2),(-10,-5)],0,(0,y)),9,3,"w")
    return [f.part(turn=(0,-12,0))]


def big_crater():
    f=Form()
    # Exposed earth and dark interior under a star-shaped impact flash.
    f.ball((0,-11,-1),(26,10,18),"E")
    f.tint(Y<-13,"D")
    f.fill((X**2/20**2 + Z**2/14**2 < 1) & (Y>-12),".")
    f.ring((0,-6,-2),22,4,"H",.34)
    for k in (-1,1):
        f.ball((k*21,7,-3),(4,5,3),"F",3)
        f.ball((k*14,15,-3),2.8,"L",3)
    f.plate([(-7,-7),(-17,5),(-9,2),(-10,12),(-4,6),
             (0,23),(5,5),(13,10),(10,2),(18,7),(7,-7)],8,5,"c")
    f.plate([(-4,-8),(-10,1),(-3,-1),(0,9),(4,-1),(10,1),(5,-8)],12,3,"X")
    return [f.part(turn=(3,-9,-6))]


def strong():
    f=Form()
    # Curled glove, opposed thumb and reinforced cuff.
    f.ball((0,-1,0),(16,15,11),"a",4)
    for x,y in [(-13,10),(-4,14),(5,13),(14,10)]:
        f.ball((x,y,1),(4.9,9,10),"b",3.2)
        f.ball((x,y-1,7),(4.6,7,6),"c",3.5)
    f.pipe([(-15,-6,6),(-11,0,13),(0,-1,14)],[7,7,5],"c")
    f.ball((1,-17,0),(15,7,10),"e",5)
    f.tint((Y<-19) | ((Y>-15)&(Y<-12)),"y")
    f.ball((1,-17,10),(4,3,2),"y",4)
    return [f.part(turn=(0,-19,-17))]


def cheap_double():
    f=Form()
    for x,y in [(-7,11),(3,-7)]:
        stone_ball(f,x,y,-2,11,"P","K")
    f.ball((12,10,12),(12,12,4),"z",2.5)
    f.ring((12,10,15),10,2.5,"y")
    dart(f,(12,16),(12,3),17,2.25,"W")
    return [f.part(turn=(0,-13,0))]


def endurance():
    f=Form()
    f.ball((0,20,0),(8,5,6),"y",5)
    f.ball((0,-1,0),(15,21,10),"f",6)
    f.tint(abs(Y+1)>17,"y")
    f.ball((0,-2,6),(12,15,6),"u",5)
    f.tint((Y<-7) & (Z>5) & (Y>-16),"q")
    f.plate([(0,13),(-9,-3),(-2,-3),(-5,-14),(10,3),(3,3),(7,13)],12,2,"X")
    return [f.part(turn=(0,-14,-10))]


def quick():
    f=Form()
    f.ball((6,-6,1),(10,13,10),"H",3)
    f.ball((12,-13,3),(14,8,11),"x",3)
    f.ball((10,-19,1),(17,4,12),"e",5)
    f.ball((6,5,1),(12,4,11),"y",4)
    for i in range(3):
        f.line([(-1,1-5*i),(-16-3*i,6-4*i),(-24+2*i,21-7*i)],8,[5,4.1,1.65],"w" if i==0 else "I")
    f.ball((-1,-3,11),(6,6,3),"y")
    return [f.part(turn=(1,-14,12))]


def extra_plane():
    f=Form()
    plus(f,(12,-12,18),10,"X")
    return plane(at=(-4,3,0),turn=(-10,39,58),scale=.92) + [f.part()]


def fast_plane():
    f=Form()
    f.ball((11,-10,15),(14,14,5),"P")
    f.ring((11,-10,19),12,2.4,"y")
    f.line([(11,-2),(11,-10),(17,-12)],21,2,"W")
    for i in range(2):
        f.line([(-25,-7-6*i),(-7,-4-6*i)],-1,[1.3,2.4],"K")
    return plane(at=(-1,7,0),turn=(-9,59,32),scale=.95) + [f.part()]


def medic():
    f=Form()
    f.ball((0,21,0),(8,6,7),"H",3)
    f.tint(Y>24,"L")
    f.ball((0,11,0),(10,6,9),"I",4)
    f.ball((0,15,0),(13,3,11),"y",4)
    f.ball((0,-7,0),(20,18,17),"I",2.4)
    f.tint(Y<2,"M")
    f.tint((Y<-15) & (Z<10),"r")
    f.tint((Y<3) & (Y>=0),"t")
    plus(f,(0,-7,16),11)
    return [f.part(turn=(0,-12,-12))]


def sight():
    f=Form()
    for i in range(6):
        x = -23 + 5.6*i
        f.ball((x,18-.06*(x+9)**2,0),2.55+i*.08,"X")
    f.ring((11,-7,0),14,3.4,"w")
    f.ring((11,-7,1),8,3.3,"M")
    f.ball((11,-7,3),4.5,"X")
    stone_ball(f,-21,-8,1,8)
    return [f.part(turn=(0,-9,0))]


def steady():
    f=Form()
    for y,end in [(10,-4),(2,5)]:
        f.line([(-25,y),(end,y),(end+4,y+3),(end+4,y+7),(end,y+10),(end-4,y+8)],-3,2.3,"K")
    f.ring((8,7,2),6,2.5,"y")
    f.line([(8,3),(8,-20)],3,3.1,"y")
    f.line([(-2,0),(18,0)],3,2.6,"y")
    for side in (-1,1):
        f.line([(8,-21),(8+side*12,-15),(8+side*17,-8)],3,[3.3,3,1.7],"y")
        f.plate(rotate([(0,0),(-6,-6),(2,-8)],0,(8+side*17,-7)),4,2,"y")
    return [f.part(turn=(0,-9,0))]


def shield(f, inner, rim):
    outline = [(0,23),(-10,18),(-21,16),(-20,-3),(-14,-13),(0,-24),
               (14,-13),(20,-3),(21,16),(10,18)]
    f.plate(outline,-1,7,rim,2)
    f.plate(rotate(outline,0,scale=.81),4,6,inner,1.5)


def padded():
    f=Form()
    shield(f,"P","y")
    f.tint((Z>6) & ((abs((X+Y)%14-7)<1.4)|(abs((X-Y)%14-7)<1.4)),"m")
    for x,y in [(-14,9),(14,9),(0,-14),(0,14),(0,0)]:
        f.ball((x,y,9),2.6,"y")
    return [f.part(turn=(0,-16,0))]


def opener():
    f=Form()
    f.plate(radial(15,12,14,8,12,8),0,4,"c",2)
    f.plate(radial(15,12,9.5,7,27,5),4,4,"X")
    f.pipe([(-15,-9,-3),(2,3,-3)],[13,8],"f")
    f.line([(-16,0),(-1,10)],1,1.9,"i")
    f.plate([(-8,8),(-3,12),(9,-4),(4,-8)],3,9,"y")
    f.ball((-11,-15,11),(11,11,4),"E")
    f.ring((-11,-15,14),10,2.4,"H")
    for a in (0,60,120):
        f.line(rotate([(-8,0),(8,0)],a,(-11,-15)),15,1.25,"H")
    f.ball((-11,-15,16),3.5,"y")
    return [f.part(turn=(0,11,2))]


def lucky():
    f=Form()
    f.pipe([(-1,-2,-2),(-5,-17,-2),(-16,-25,-2)],[4,3.5,1.5],"C")
    for x in [-10,10]:
        for y in [-9,11]:
            f.ball((x,y,1),(11,11,7),"u" if x*y<0 else "C")
    f.plate(radial(0,1,8,4,90,3.5),8,3,"X")
    f.plate(radial(20,19,6,4,90,2.5),9,2,"W")
    return [f.part(turn=(0,-9,13))]


def ricochet():
    f=Form()
    f.ball((0,-19,-1),(23,7,9),"7",5)
    f.tint(Y>-18,"9")
    f.line([(-20,15),(-3,-11),(15,11)],2,[2,3.7,3],"X")
    stone_ball(f,16,12,4,9)
    f.plate(radial(-3,-11,10,6,0,4),6,4,"Y")
    return [f.part(turn=(0,-10,0))]


def breather():
    f=Form()
    f.ring((14,-5,0),10,4,"G")
    f.ball((-4,-6,0),(17,15,14),"v",3.2)
    f.tint(Y<-15,"G")
    f.fill(Y>4,".")
    f.ring((-4,4,0),16,2,"w",.28)
    f.ball((-4,4,1),(14,2,4),"E")
    heart(f,-4,-7,16,7,"u")
    for x in [-11,2]:
        f.line([(x,10),(x-3,15),(x+1,21),(x,26)],-2,[2.1,2.8,2.2,1.3],"Q")
    return [f.part(turn=(1,-13,0))]


def light_feet():
    f=Form()
    outline=[(-13,-13),(-15,2),(-10,12),(-8,4),(0,17),(12,21),(23,22),
             (18,5),(7,0),(17,0),(9,-10),(-5,-13)]
    f.plate(outline,0,4,"I",2)
    f.tint(X<Y,"w")
    f.line([(-24,-24),(-7,-6),(14,14)],4,[2.4,2.3,1.1],"y")
    return [f.part(turn=(0,-12,4))]


def mole():
    f=Form()
    f.ball((0,1,0),(18,19,13),"E")
    f.ball((0,-6,10),(13,9,8),"G")
    for side in (-1,1):
        f.ball((side*8,1,12),(3,4,2.8),"k")
        f.ball((side*8-1,2,14),1,"w")
        f.ball((side*15,-12,12),(7,6,5),"H")
        for x in (11,15,19):
            f.ball((side*x,-14,16),(1.7,3,2),"v")
    f.ball((0,0,17),(6,4,4),"M")
    f.ball((0,12,0),(17,12,15),"y")
    f.ball((0,9,0),(22,3,16),"c",3.5)
    f.ring((0,16,14),6,2.4,"f")
    f.ball((0,16,14),5,"X")
    f.ball((0,-19,5),(25,7,12),"E",3)
    f.tint((Y<-17) & (X<-12),"F")
    return [f.part(turn=(0,-8,0))]


def hunter():
    f=Form()
    f.line([(-22,-21),(19,19)],-4,2.7,"H")
    f.plate([(11,22),(25,26),(22,11)],-5,3,"M")
    f.plate([(-25,-13),(-17,-7),(-17,-17),(-9,-17),(-16,-25),(-25,-25)],-5,4,"M")
    f.ball((-1,2,2),(18,15,11),"v",2.6)
    f.ball((-1,-10,3),(11,9,9),"v",4)
    for s in [-1,1]:
        f.ball((-1+s*7,2,11),(5,6,4),"r")
        f.ball((-1+s*3,-16,11),(1,3,2),"E")
    f.ball((-1,-7,13),(2.4,2.8,2),"E")
    return [f.part(turn=(0,-10,-8))]


def drill():
    f=Form()
    f.ball((0,13,0),(14,11,12),"e",4)
    f.tint(Y>19,"c")
    f.ball((0,8,0),(17,4,14),"y",5)
    cone=(Y<=6) & (Y>-26) & (np.hypot(X,Z)<(Y+28)*.42)
    f.fill(cone,"P")
    pitch=Y+np.arctan2(Z,X)*1.45
    f.fill((Y<=5) & (Y>-26) & (np.hypot(X,Z)<(Y+28)*.51) & (pitch%9.11<4.6),"I")
    return [f.part(turn=(-8,-9,33))]


def sticky():
    f=Form()
    f.ball((0,-4,0),(21,17,14),"C")
    f.pipe([(-16,0,0),(-7,6,0),(2,11,0),(8,24,0)],[6,11,8,2],"C")
    f.tint(Y<0,"B")
    for x,h in [(-15,-20),(-3,-25),(13,-18)]:
        f.pipe([(x,-4,11 if x!=-3 else 14),(x,h,10)],[4.4,3.3],"C")
    for x in (-8,7):
        f.ball((x,2,13),(3,4,2.5),"g")
    f.ball((-21,13,-1),4,"R")
    return [f.part(turn=(0,-10,0))]


def guardian():
    f=Form()
    shield(f,"u","S")
    plus(f,(0,2,9),12)
    return [f.part(turn=(0,-16,0))]


def rough_landing():
    f=Form()
    f.plate([(-16,-20),(-26,-5),(-13,-9),(-18,0),(-6,-5),(1,4),
             (5,-6),(17,-1),(13,-9),(25,-4),(14,-21)],0,8,"b")
    f.plate([(-13,-23),(-17,-11),(-8,-14),(3,-5),(7,-13),(15,-11),(10,-22)],6,3,"X")
    return plane(at=(-6,5,9),turn=(38,48,30),scale=.87)+[f.part()]


def stubborn():
    f=Form()
    heart(f,0,0,0,23,"M")
    f.tint(Y<-8,"r")
    f.plate(rotate([(-21,-5),(21,-5),(21,5),(-21,5)],27),12,3,"G",2)
    f.plate(rotate([(-8,-5),(8,-5),(8,5),(-8,5)],27),15,2,"v",1)
    for x,y in rotate([(-16,0),(-12,0),(12,0),(16,0)],27):
        f.ball((x,y,15),1.3,"E")
    return [f.part(turn=(0,-11,0))]


def weather_eye():
    f=Form()
    for x,y,r in [(-15,1,10),(-6,11,12),(7,10,13),(15,1,10)]:
        f.ball((x,y,-3),r,"w")
    f.ball((0,1,3),(20,11,7),"I")
    f.ball((0,1,7),(17,9,5),"S")
    f.ring((0,1,11),6.5,2.4,"P")
    f.ball((0,1,12),5,"e")
    f.ball((-2,3,16),2,"w")
    f.line([(-22,-13),(14,-13),(18,-17),(17,-21),(12,-22),(10,-20)],0,2.3,"K")
    f.line([(-15,-21),(1,-21)],0,2,"I")
    return [f.part(turn=(0,-9,0))]


def ice():
    f=Form()
    for angle in range(0,360,60):
        for s in (-1,1):
            branch=rotate([(13,0),(19,s*6.5)], angle)
            f.line(branch,0,2.4,"I")
        f.line(rotate([(0,0),(24,0)],angle),0,3,"J")
        f.line(rotate([(3,0),(24,0)],angle),2,1.85,"K")
    f.plate(radial(0,0,10,6),3,4,"w")
    f.plate(radial(0,0,6,6),6,3,"K")
    return [f.part(turn=(0,-13,30))]


def heal():
    f=Form()
    heart(f,0,0,0,23,"u")
    f.tint((Y<-2) & (Z<8),"q")
    plus(f,(0,1,11),12)
    return [f.part(turn=(0,-14,5))]


def plane(at=(0,0,0), turn=(-20,44,24), scale=.78):
    return actor("plane",at=at,turn=turn[1],pitch=turn[0],roll=turn[2],scale=scale)


def package():
    f=Form()
    f.ball((0,-4,0),(18,15,15),"H",8)
    f.tint(Y<-13,"x").tint(abs(Y-2)<2,"E").tint(Y>3,"L")
    f.tint((abs(X)<4)|(abs(Z)<4),"M")
    for side in (-1,1):
        f.line([(0,12),(side*8,20),(side*15,20),(side*16,15),(side*11,12),(0,12)],0,2.7,"M")
    f.ball((0,14,1),(5,5,5),"y")
    f.ball((0,-3,15),(5,5,2),"y",5)
    return [f.part(turn=(6,-23,0))]


def wait():
    f=Form()
    d=abs(Y)
    f.fill((d<19) & (X**2+Z**2<(3.9+.64*d)**2),"I")
    f.fill((d<18) & (abs(X)<(2.8+.62*d)) & (Z>0) &
           (Z<(.86*np.sqrt(np.maximum(0,(3.9+.64*d)**2-X**2))+2.2)) &
           (((Y>=0) & (Y<12)) | ((Y<0)&(abs(X)<2.1+np.maximum(0,-Y-8)*1.35))),"X")
    for side in [-1,1]:
        f.ball((0,side*20,0),(19,3.5,16),"E",4)
        f.tint(abs(Y)>20,"y")
        f.line([(side*16,-18),(side*16,18)],0,2,"L")
    return [f.part(turn=(0,-13,-10))]


def help_signal():
    f=Form()
    f.ring((0,0,0),18,7,"w")
    f.tint((abs(X)<6) | (abs(Y)<6),"M")
    heart(f,0,0,1,8,"M")
    return [f.part(turn=(0,-14,26))]


def attack():
    f=Form()
    f.ring((0,0,0),17,3.6,"M")
    for angle in range(0,360,90):
        f.line(rotate([(12,0),(25,0)],angle),3,2.8,"y")
    f.ball((0,0,3),6.5,"Y")
    return [f.part(turn=(0,-12,0))]


ITEMS = dict(double=double, fork=fork, damage=damage, ice=ice, heal=heal)
SIGNALS = dict(help=help_signal, attack=attack, box=package, wait=wait)
BOOSTS = {fn.__name__: fn for fn in (
    big_crater, strong, cheap_double, endurance, quick, extra_plane, fast_plane,
    medic, sight, steady, padded, opener, lucky, ricochet, breather, light_feet,
    mole, hunter, drill, sticky, guardian, rough_landing, stubborn, weather_eye,
)}


if __name__ == "__main__":
    for category, assets in (("item",ITEMS), ("boost",BOOSTS), ("signal",SIGNALS)):
        folder = OUT / category
        folder.mkdir(parents=True, exist_ok=True)
        for name, make in assets.items():
            image = render_icon(make())
            image.save(folder / (name+".png"))
            print(category, name, image.getbbox(), flush=True)
