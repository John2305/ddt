"""Fittings found at the start of a journey, on top of the regional relics."""
from emblems import Form, OUT, Y, radial, render_icon


def gather_ring():
    f=Form()
    for y in (-1,0,1):
        f.line([(-22,y*13),(-9,y*6),(6,y*4),(23,y*5.3)],0,[1.2,2.3,2.3,1.6],"I")
        f.ball((23,y*5.3,0),2.64,"K")
    f.ring((-1,0,0),12,4.1,"z",1.32)
    # Three projectiles go through a single brass choke.
    f.pipe([(-1,-16,0),(-6,-11,6),(-8,0,9),(-6,11,6),(-1,16,0)],3.54,"y")
    f.pipe([(-8,8,5),(-9,0,6),(-8,-8,5)],1.51,"0")
    f.plate(radial(-8,0,5,4,90),12,3.4,"q")
    f.plate(radial(-8,0,2.7,4,90),14,2.2,"K")
    for s in (-1,1):
        f.line([(-19,21*s),(-13,18*s),(-6,13*s)],1,1.96,"y")
    return [f.part(turn=(0,-14,6))]


def cracked_drum():
    f=Form()
    f.ball((0,-2,0),(19,18,19),"M",3.24)
    f.tint((Y < -13)|(Y > 10),"H")
    for s in (-1,1):
        f.ball((0,14*s,0),(21,3.8,21),"z",3.45)
        f.ball((0,14*s+s,0),(21,2.1,21),"y",3.71)
    for x in (-16,-6,6,16):
        z=17 if abs(x)<10 else 12.6
        f.pipe([(x-2,11,z),(x+2,3,z+1.2),(x-1,-10,z)],1.56,"G")
    f.ball((0,17,0),(18.6,2.61,18.2),"v",2.85)
    f.pipe([(-15,18,9),(-10,19,6),(0,19,10),(-2,19,0),(8,19,-2),
            (11,18,-12)],1.78,"D")
    f.pipe([(-1,19,2),(-9,19,-6)],1.36,"D")
    f.pipe([(20,22,1),(2,23,16)],2.34,"F")
    f.ball((2,23,16),4.84,"H")
    return [f.part(turn=(18,9,-13))]


def ballast():
    f=Form()
    f.ring((0,15,0),6.5,3.23,"H")
    f.ring((0,15,1.34),6.7,1.74,"y")
    f.ball((0,-6,0),(17,17,13),"e",2.3)
    f.tint(Y < -14,"l")
    f.line([(-8,10),(8,10)],2,2.38,"L")
    f.line([(0,-3),(0,-15)],14,1.74,"S")
    f.ring((0,0,14),2.88,1.66,"S")
    f.line([(-10,-8),(-6,-13),(0,-15),(6,-13),(10,-8)],14,1.97,"w")
    for s in (-1,1):
        f.line([(s*9,-7),(s*7,-8)],14,2.24,"w")
    return [f.part(turn=(4,9,-15))]


RELICS={f.__name__:f for f in (gather_ring,cracked_drum,ballast)}


def build():
    folder=OUT/"relic"
    folder.mkdir(exist_ok=True)
    for name,fn in RELICS.items():
        render_icon(fn()).save(folder/(name+".png"))


if __name__=="__main__":
    build()
