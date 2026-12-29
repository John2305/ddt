"""Round strokes in stone. A dark cut for the outline and a raised bevel facing the torches."""
from forms import Form, save, COORD
import math
import numpy as np

x,y,z=COORD

GLYPHS={
    "wall_dash":[[(-10,0),(10,0)]],
    "wall_bar":[[(0,-10),(0,10)]],
    "door_plus":[[(-10,0),(10,0)],[(0,-10),(0,10)]],
    "hall_hash":[[(-7,-11),(-3,11)],[(3,-11),(7,11)],[(-11,5),(11,5)],[(-11,-5),(11,-5)]],
    "stairs_gt":[[(-8,10),(8,0),(-8,-10)]]}


def stroke(f,name,a,b,c,r,ink):
    for points in GLYPHS[name]:
        f.path(ink,[(a+i*r,b+j*r,c) for i,j in points],max(1.2,(2.1 if name=="hall_hash" else 2.8)*r))
    return f


def glyphs():
    for name in GLYPHS:
        shade,top={"door_plus":("z","L"),"stairs_gt":("B","R")}.get(name,("7","9"))
        b=3 if name=="wall_dash" else 14
        f=stroke(Form(),name,0,b,-1,1,shade)
        stroke(f,name,0,b,1,1,top)
        save(name,[f])
    f=Form().orb("7",(0,7,0),(14,7,7),6)
    f.mark("8",y>5,paint=True).mark("9",y>11,paint=True)
    f.path("7",[(-3,12,6),(2,8,7),(-1,5,7),(4,0,6)],1.35)
    save("loose_brick",[f])
    f=Form().orb("7",(0,4,0),(6,3,4)).orb("1",(-2,6,1),(4,3,3))
    for a,b in [(-4,11),(1,15),(6,10)]:
        f.line("9",(a,4,0),(a,b,0),1.2)
        f.orb("N",(a,b,0),(3.5,2.5,3)).orb("t",(a,b+2,0),(1.85,1.35,2))
    save("mushrooms",[f])
    f=Form().ring("z",(0,12,0),5,2).ring("y",(0,12,1),5,1.55)
    f.line("y",(0,1,0),(0,7,0),1.7).line("y",(0,2,0),(4,2,0),1.55)
    save("worn_key",[f])
    f=Form().orb("J",(0,6,0),(5.5,6,4))
    f.orb("K",(0,5,1),(5.5,4.5,4)).line("I",(0,8,0),(0,14,0),2.85)
    f.orb("G",(0,14,0),(3.2,2,3),4).orb("S",(-2,8,4),1.7)
    save("tonic",[f])
    save("ember",[Form().line("Y",(0,0,0),(2,5,0),2,1.25).orb("X",(0,1,1),1.4)])


def arches():
    f=Form()
    cut=(abs(x)<14)&((y<29)|((x*x+(y-29)**2)<14**2))
    mask=(abs(x)<23)&(y>=0)&(y<54)&(abs(z)<6)&~cut
    f.mark("e",mask).mark("f",mask&(y%9<2))
    f.mark("l",mask&((x+8*(y//9%2))%16<1.2))
    for s in [-1,1]:
        f.orb("7",(s*18,15,5),(4,15,2.5),6)
        f.orb("8",(s*18,30,5),(6,3,4),5)
        f.orb("8",(s*18,3,5),(6,3,4),5)
    for i in range(9):
        a=math.pi*i/8
        f.orb("87898"[i%5],(18*math.cos(a),29+18*math.sin(a),6),(4,4,4),3.6)
    f.orb("7",(0,48,7),(5.2,6,3),4)
    stroke(f,"door_plus",0,48,10,.32,"G")
    save("vault_arch",[f])
    f=Form()
    for h in [9,27,45]:
        f.orb("e",(0,h,0),(36,9,4),9)
        for i,name in enumerate(("wall_bar","wall_dash","wall_dash","wall_bar")):
            a=-27+i*18
            f.orb("7",(a,h,3),(8.9,8.9,3),7)
            stroke(f,name,a,h,6,.59,"9")
    save("type_wall",[f])
    f=Form()
    for i in range(3):
        h=11+i*20
        f.orb("7",(0,h,0),(11,10,6),7)
        stroke(f,"hall_hash" if i%2==0 else "wall_bar",0,h,7,.66,"8")
    for h in [3,61]:
        f.orb("f",(0,h,0),(14,3,8),5)
    save("type_pier",[f])
    f=Form().orb("D",(0,9,-4),(3,9,3),4).line("F",(0,4,-3),(0,18,4),2.4,3.4)
    f.orb("7",(0,16,4),(7,4,6),3).ring("z",(0,18,4),5.7,1.35,1)
    f.path("Y",[(0,20,4),(1,24,4),(-2,29,4),(1,35,4)],(4,6,3.5,1.3))
    f.path("X",[(0,20,7),(-1,24,8),(3,30,6)],(3,4,1.15))
    f.line("W",(-1,20,10),(0,25,10),2.3,1.2)
    save("torch",[f])


if __name__=="__main__":
    glyphs()
    arches()
