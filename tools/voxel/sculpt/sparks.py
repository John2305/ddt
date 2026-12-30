"""Kiln reliefs. The charge and fire indicators use silhouettes for counting."""
from pathlib import Path

import numpy as np

from emblems import Form, OUT, X, Y, Z, radial, render_icon, rotate


def spark(f,x,y,z,r):
    f.plate(radial(x,y,r,4,90,r*.31),z,2.8,"X",1.12)
    f.ball((x,y,z+2.2),r*.32,"W")


def drop(f,x,y,r,oil=False):
    """A pendant with a rolled lower edge and a white streak in its glaze."""
    base,shine,rim = ("L","X","c") if oil else ("J","K","P")
    h = (Y-y)/r
    radius = np.where(h<.48,1-(h/.85)**2,(.92*np.maximum(1.38-h,0))**2)
    bead = ((X-x)/r)**2+(Z/(.8*r))**2<radius
    f.fill(bead,shine)
    f.tint(bead&((Z<.34*r)|(h<-.47)),base)
    f.tint(bead&(h<-.68),rim)
    f.ball((x-.34*r,y+.32*r,.665*r),(.23*r,.27*r,.168*r),"S")
    f.ball((x-.48*r,y+.1*r,.7*r),(.144*r,.15*r,.12*r),"w")


def glaze(count):
    f = Form()
    if count == 1:
        drop(f,0,-5.5,20)
    if count == 2:
        drop(f,-12.5,6,10.57)
        drop(f,12.5,-13.5,10.57)
    if count == 3:
        drop(f,0,10,9.04)
        drop(f,-12.5,-15,9.04)
        drop(f,12.5,-15,9.04)
    return f


def wick():
    f = Form()
    # A chipped disk, a seam of fired gold, and the spark of the active lamp.
    f.ball((0,-3,-2),(21.4,20.26,7.45),"S")
    f.ring((0,-3,-.5),20.26,2.65,"P",.94)
    f.ring((0,-3,1),17.3,1.43,"0",.94)
    f.fill((Y>7)&(abs(X-2)<.7*(Y-7)),".")
    seam = [(2,9),(-4,1),(2,-6),(-6,-20)]
    f.line(seam,5.6,3.25,"z")
    f.line(seam,7.63,1.85,"X")
    f.line([(-3,0),(-9,1),(-14,6)],6.21,1.53,"X")
    f.line([(2,-6),(10,-8),(14,-5)],6.21,1.49,"0")
    spark(f,3,18,9,9.4)
    return f


def flame(f,x,y,w,h,warm):
    outline = [(-.95,.2),(-.99,.49),(-.56,.39),(-.54,.61),(.35,1),
               (.27,.71),(.46,.57),(.93,.38),(.97,.15),(.64,.05),(0,0),(-.6,.03)]
    f.plate([(x+u*w,y+v*h) for u,v in outline],7,4.14,"!" if warm else "I",1.52)
    f.line([(x,y+.15*h),(x-.15*w,y+.34*h),(x+.11*w,y+.61*h)],
           10.2,[.56*w,.38*w,.14*w],"X" if warm else "K")


def stoke(hard):
    f = Form()
    if hard:
        # Three separated tongues on a broad rectangular firebox.
        f.ball((0,-9,-3),(25,13.84,5.72),"H",4.73)
        f.ball((0,-8,1),(22.28,10.82,4.07),"r",4.95)
        for x in (-15.46,0,15.46):
            flame(f,x,-13.2,5.29,34 if x else 39,True)
        f.line([(-24,-20),(24,-20)],6,2.8,"L")
        f.line([(-21,-19),(21,-19)],8,1.35,"0")
    else:
        # A tall narrow arch and one low, cold tongue.
        outer = [(-15,-20),(-15,4),(-13,11),(-6,17),(0,18),
                 (6,17),(13,11),(15,4),(15,-20)]
        f.plate(outer,-2,8,"P",2.64)
        f.plate(rotate(outer,0,(0,-2),.82),2,5,"I",1.78)
        f.plate(rotate(outer,0,(0,-4),.64),4.39,3,"e",1.51)
        f.line([(-18,-21),(18,-21)],4,2.95,"P")
        f.line([(-15,-20),(15,-20)],6,1.48,"0")
        flame(f,0,-15,6.53,23,False)
        for s in (-1,1):
            f.line([(s*18,-16),(s*18,-4)],1,2.47,"S")
    return f


def oil_drop():
    f = Form()
    # A scooping lamp tail flicks a single bead of hot oil.
    f.line([(-23,-21),(-14,-12),(-8,-10)],-2,[3.62,2.6,3.43],"P")
    f.ball((-22,-20,-1),3.51,"0")
    f.ball((-3,-11,0),(13.62,7.58,6.2),"S")
    f.ball((-3,-7,3.2),(15,4.93,5.57),"y")
    f.ball((-3,-6,5.7),(11.24,3.13,3.71),"c")
    drop(f,10,8.65,10.52,True)
    for p,q in (((-6,10),(-11,16)),((-11,4),(-18,6))):
        f.line([p,q],1,[1.84,1.13],"0")
    return f


def tile_beak():
    f = Form()
    # One rolled roof tile with the hollow end exposed.
    def tile(points):
        return rotate(points,-20,(3,0))
    f.plate(tile([(-13,-19),(13,-19),(11,19),(-11,19)]),0,7.6,"h",2.43)
    f.line(tile([(-9,-16),(-8.4,18)]),3,3.58,"I")
    f.line(tile([(8,-16),(8,18)]),3,3.44,"P")
    f.line(tile([(0,-17),(0,17)]),5,5.11,"J")
    f.line(tile([(-11,13),(10,13)]),8,1.82,"0")
    arc = tile([(-13,-18),(-10,-12),(-5,-8),(0,-7),(6,-9),(11,-13),(13,-18)])
    f.line(arc,9,3.17,"S")
    f.plate(tile([(-10,-20),(-8,-15),(-4,-12),(0,-11),(5,-12),(9,-16),(11,-20)]),
            9.6,2.67,"e",1.21)
    for y in (4,13):
        f.line([(-24,y),(-15,y+3)],2,[1.35,2.31],"K")
    return f


def wick_pop():
    f = Form()
    # A lotus oil lamp flings up a glowing bud.
    leaf = [(0,0),(-7,9),(-6,15),(0,25),(6,15),(7,9)]
    for s in (-1,1):
        f.plate(rotate(leaf,s*60,(0,-19)),0,4.25,"h",2.14)
        f.plate(rotate(leaf,s*37,(0,-19),.95),3,4.3,"I",2.14)
    f.plate(rotate(leaf,0,(0,-20),.86),6.22,4.14,"w",1.76)
    f.line([(-9,-20),(9,-20)],4,2.45,"0")
    f.plate(radial(0,12,13.43,7,90,6.76),3,4,"!",1.82)
    f.ball((0,12,6),7.46,"X")
    f.ball((-2,14,12),3.42,"W")
    for s in (-1,1):
        spark(f,17*s,9,2,4.03)
    return f


def glaze_spout():
    f = Form()
    f.ball((0,-14,0),(20.1,10.33,9.26),"w",2.45)
    f.ball((0,-7,2),(15.1,6,8.54),"P",3.14)
    f.ball((0,-3,4),(17.54,4.23,8.09),"0",3.73)
    f.ball((0,-2,6.4),(13.4,3.13,6.03),"J")
    f.ball((0,-16,9),(5.36,5.93,2.13),"M",1.22)
    f.ball((0,-16,10.76),1.83,"0")
    f.line([(0,0),(0,7),(2,13),(7,19)],5.2,[6.75,5.27,4.68,3.17],"J")
    for s in (-1,1):
        f.line([(s*2,1),(s*6,9),(s*12,12),(s*16,11)],6,[4.25,3.64,2.8,1.79],"K")
        f.ball((s*20,6,5),3.1,"K")
    f.line([(0,0),(-1,8),(2,15),(6,19)],8,[3.1,2.87,2.1,1.45],"@")
    f.line([(-15,-3),(-9,-5),(0,-6),(9,-5),(15,-3)],12.3,2.16,"0")
    f.ball((-9,21,3),3.32,"I")
    return f


def clay_ball():
    f = Form()
    # A hand-thrown terracotta ball leaving the hollow tip of the trunk.
    f.line([(-20,15),(-20,-3),(-17,-12),(-10,-17),(0,-17),(6,-11)],0,
           [6.5,6.43,5.85,5.78,5.41,4.92],"S")
    f.line([(-25,6),(-16,5)],5,1.92,"P")
    f.line([(-25,10),(-16,9)],5,1.76,"0")
    f.ball((7,-10,3),8.53,"y")
    f.ring((7,-10,9),5.74,2.26,"I")
    f.fill(((X-7)**2+(Y+10)**2<4**2)&(Z>6),".")
    f.ball((7,-10,8.8),(4.07,4.07,1.9),"e")
    f.line([(17,-12),(24,-9)],4,1.56,"0")
    f.ball((10,13,3),13.21,"p")
    f.line([(1,13),(6,19),(12,21)],13.54,[1.23,2.83,1.64],"L")
    f.ball((5,19,13.4),2.16,"v")
    return f


def potter_stamp():
    f = Form()
    # Three glazed nails, below the elephant's cobalt ankle ring.
    f.ball((0,11,-1),(13.28,14.94,10.41),"S",3.67)
    f.ball((0,5,1),(15.56,9.17,11.33),"w",3.32)
    f.ball((0,15,1),(14.83,4.7,11.45),"P",4)
    f.line([(-12,17),(12,17)],11.32,1.84,"0")
    for i in (-1,0,1):
        f.ball((i*8.6,.51+abs(i),12.8-abs(i)*2),(3.93,4.69,3.43),"P")
        f.ball((i*8.6,.31+abs(i),14-abs(i)*2),(3.46,4.4,3.56),"I")
    for s in (-1,1):
        f.plate(rotate([(-6,-4),(6,-4),(6,4),(-6,4)],18*s,(17*s,-15)),0,5,"F",1.66)
        f.line([(13*s,-13),(22*s,-10)],4,1.52,"G")
        f.line([(16*s,-4),(23*s,3)],1,[2.62,1.22],"X")
        f.line([(19*s,-5),(26*s,-3)],1,[2.47,1.08],"0")
    f.ball((0,-19,2),(7.51,5.2,5.63),"E",5.34)
    f.line([(-6,-16),(6,-16)],7,1.54,"G")
    f.plate(radial(0,-12,8.85,6,90,3.55),14,2.78,"X")
    return f


def tea_seed():
    f = Form()
    # A plump seed opening along a bright seam. Two new leaves mark its tip.
    f.ball((0,-7,0),(16.4,17.7,13.2),"F")
    f.line([(-9,-21),(-5,-14),(-4,-6),(-2,4),(0,9)],12.6,[1.26,2.04,2.12,2.28,1.3],"0")
    f.line([(-12,-7),(-11,-3),(-8,2)],10.68,[1.15,2.04,1.21],"v")
    f.line([(0,6),(1,16)],0,2.92,"u")
    for s in (-1,1):
        leaf = [(1,11),(6,20),(19,23),(17,14),(10,10)]
        f.plate([(s*x,y+1.7*s) for x,y in leaf],1,4.57,"B" if s==-1 else "u",2.25)
        f.line([(4*s,13+s),(15*s,20+s)],4.66,[1.98,.91],"Q")
    for i in (0,1):
        f.line([(-24+i,-16+9*i),(-18,-12+9*i)],1,1.55,"I")
    return f


def kiln_coal():
    f = Form()
    # The moving tongue wraps around the hot core.
    flame_rim = [(-21,24),(-10,15),(-1,17),(8,10),(9,18),(18,7),
                 (22,-6),(17,-18),(6,-22),(-4,-20),(-13,-11),
                 (-23,-7),(-13,-3),(-20,6),(-25,15),(-15,10)]
    f.plate(flame_rim,-1,8.36,"!",1.88)
    f.line([(-16,12),(-7,5),(2,6),(10,1),(10,-7)],5,
           [1.46,3.67,5.61,6.04,8.72],"y")
    f.ball((5,-6,4),12.71,"X")
    f.ball((7,-8,11),7.64,"W")
    f.line([(-23,-17),(-16,-20)],1,[1.52,2.26],"0")
    return f


def kiln_draft():
    f = Form()
    # The long returning curls distinguish a wave of air from a single shot.
    f.line([(-23,8),(-4,8),(3,12),(4,19),(-2,24),(-9,23),(-12,18)],
           0,[1.75,3.4,3.35,3.13,3.12,2.73,1.66],"!")
    f.line([(-23,-1),(11,-1),(18,2),(21,8),(19,14),(13,17),(9,15)],
           0,[2.12,3.38,3.72,3.38,3.05,2.53,1.64],"X")
    f.line([(-16,-10),(4,-10),(9,-14),(9,-20),(3,-24),(-4,-23),(-6,-19)],
           0,[1.76,3.18,3.4,3.36,3.11,2.74,1.45],"L")
    spark(f,21,-15,0,6.7)
    return f


def coal_puff():
    f = Form()
    # Bellows, brass nozzle, and an ember with an incandescent split.
    f.plate([(-24,6),(-9,-2),(-4,-8),(-7,-24),(-17,-21),(-21,-13)],-1,6.91,"M",2.21)
    f.line([(-25,6),(-7,-2)],3.11,[2.83,3.44],"F")
    f.line([(-6,-24),(-2,-7)],3.11,[2.83,3.44],"F")
    f.line([(-19,-4),(-12,-7),(-11,-18)],3.43,1.91,"L")
    f.line([(-6,-6),(1,0)],2.41,[4.6,2.54],"y")
    f.line([(-10,-1),(-2,-10)],5,2.27,"0")
    f.ball((-1.1,8,-1),3.74,"S")
    f.ball((8,.4,-1),2.85,"T")
    f.ball((15,15,0),11.63,"e",2.42)
    f.line([(10,24),(17,17),(13,13),(18,6)],10.21,1.94,"!")
    f.line([(16,16),(23,17)],9.82,1.65,"X")
    f.ball((9.5,19,9.8),2.14,"i")
    return f


INTENT = {
    "wick_cat_oil_drop": oil_drop,
    "wick_heron_tile_beak": tile_beak,
    "wick_toad_wick_pop": wick_pop,
    "glaze_jar_glaze_spout": glaze_spout,
    "bisque_elephant_clay_ball": clay_ball,
    "bisque_elephant_potter_stamp": potter_stamp,
    "spoon_finch_tea_seed": tea_seed,
    "kiln_maw_kiln_coal": kiln_coal,
    "kiln_maw_kiln_draft": kiln_draft,
    "bellows_badger_coal_puff": coal_puff,
}
STATUS = {
    "wick": wick,
    "glaze": lambda: glaze(1),
    "glaze_2": lambda: glaze(2),
    "glaze_3": lambda: glaze(3),
    "stoke_soft": lambda: stoke(False),
    "stoke_hard": lambda: stoke(True),
}


def groups():
    return {"intent":list(INTENT),"status":list(STATUS)}


def build(out=OUT):
    for group, sculptors in (("intent",INTENT),("status",STATUS)):
        folder = Path(out) / group
        folder.mkdir(parents=True,exist_ok=True)
        for name, sculpt in sculptors.items():
            image = render_icon([sculpt().part(turn=(0,-5,0))],6)
            image.save(folder / (name+".png"))


if __name__ == "__main__":
    build()
