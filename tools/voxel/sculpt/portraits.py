"""Turn-order portraits and status miniatures, all rendered from solid models."""
from pathlib import Path
import argparse
import math
import numpy as np
from PIL import Image
from emblems import Form, OUT, X,Y,Z, dart, heart, plus, radial, render_icon
from preview import PAL, PLAYERS, actor, fitted, shot
from voxels import ASSETS, load_model, load_clips, assemble, rotation, place

FOREST = "crawler pitcher spark captain old_tree".split()
LETTERS = dict(zip("bat snake hob mimic nymph leprechaun orc medusa flytrap mirror".split(),"BSHXNLOMF@"))
TEMPLE = "cart mudling slinger sprout beetle elder younger drake".split()
TOWER = "glob glob_mid glob_small chanter warden clock heart".split()
ORCHARD = "thorn_wall fruit_down fruit_up spike flag flag_false door crown roller".split()


def eyes(f,y=1,z=14,w=7,r=3,ink="j",angry=False):
    for i in [-1,1]:
        f.ball((i*w,y,z),(r,r*1.2,r*.65),ink)
        f.ball((i*w-1,y+1,z+r*.51),r*.4,"w")
        if angry:
            f.line([(i*(w-3),y+3),(i*(w+4),y+6)],z+1,1.6,ink)


def temple(name):
    f=Form()
    if name=="cart":
        for x in [-11,0,11]:
            f.ball((x,4,0),(5,14,6),"x",5).ball((x,17,0),(5,2,6),"D")
            f.tint((abs(Y-12)<2)|(abs(Y+6)<2),"z")
        f.pipe([(0,18,0),(4,23,0),(9,23,0)],1.8,"D").ball((10,23,0),3.3,"X")
        f.ball((0,-8,0),(22,5,12),"F",5)
        for x in [-14,14]:
            f.ball((x,-14,10),(7,7,4),"D").ball((x,-14,14),3,"G")
    if name=="sprout":
        f.line([(0,-19),(2,11)],0,3,"B")
        for s in [-1,1]:
            f.line([(0,-10),(11*s,-5),(22*s,2)],0,[2,7,1],"C")
        for x,y in radial(0,10,9,5):
            f.ball((x,y,0),(7,7,4),"w")
        f.ball((0,10,4),7,"y")
    if name in ("mudling","slinger","beetle"):
        c={"mudling":"x","slinger":"A","beetle":"C"}[name]
        f.ball((0,-4,0),(18,16,14),c,2.6)
        if name=="mudling":
            f.ball((-7,9,-1),(10,8,11),"F").pipe([(1,10,1),(7,14,0),(9,19,0)],[8,6,2],"H")
            for i in [-1,1]:
                f.ball((i*14,-8,7),4,"H")
            f.ball((0,-10,13),(3,2,1.7),"D")
        if name=="slinger":
            f.fill((Y>=7)&(Y<=23)&(np.hypot(X,Z)<(24-Y)*1.34),"G")
            f.ball((0,7,0),(24,3,20),"H").line([(-14,10),(14,10)],15,2,"E")
            f.line([(8,-16),(18,-5),(14,2)],18,2,"y").line([(18,-5),(25,-2)],18,2,"y")
        if name=="beetle":
            for s in [-1,1]:
                f.line([(s*5,10),(s*11,18)],2,2,"U").ball((s*12,19,2),3,"X")
                f.line([(s*9,-11),(s*6,-17),(s*1,-20)],9,[5,4,1.2],"v")
            f.tint(Y>6,"B")
        eyes(f,-2,13,7,3.1)
    if name in ("elder","younger"):
        old=name=="elder"
        ink="y" if old else "K"
        f.ball((0,0,0),(19,18,13),"8" if old else "f",5)
        f.ball((0,-1,11),(17,7,4),"7" if old else "e",4)
        for s in [-1,1]:
            f.ball((s*18,0,0),(4,8,8),ink,3)
            f.line([(s*8,11),(s*17,18),(s*17,23 if old else 19)],-1,[7,5,1.3],"9")
        f.plate(radial(0,13,8,4),14,3,ink)
        f.plate(radial(0,13,3.5,4),17,2,"g")
        eyes(f,-1,15,8,3,ink,True)
        f.line([(-7,-11),(7,-11)],13,1.6,"7" if old else "T")
    if name=="drake":
        for s in [-1,1]:
            f.pipe([(s*13,5,0),(s*19,15,-6),(s*21,22,-9)],[7,4,1.2],"v")
            f.line([(s*10,-3),(s*24,6)],-4,[10,1.2],"a")
            f.line([(s*12,-5),(s*23,-1)],-3,[8,1.3],"H")
        f.ball((0,1,0),(17,16,14),"b",2.5)
        for k in range(3):
            f.plate(radial(0,9+k*4,6-k,4),14-k*2,2,"y" if k==0 else "H")
        eyes(f,3,9,10,3.5,"j",True)
        f.ball((0,-10,11),(14,9,10),"H",2.8)
        for s in [-1,1]:
            f.ball((s*6,-8,20),(2,1.8,1.8),"D")
            f.line([(s*10,-12),(s*9,-20)],16,[3,.7],"v")
    return f


def glyph(letter):
    f=Form()
    ink=dict(zip("BSHXNLOMF@","NChOLyJuqI"))[letter]
    strokes={
        "B":[[(-13,-19),(-13,19),(3,19),(11,16),(13,10),(10,4),(4,1),(-12,1)],
             [(2,1),(12,-2),(15,-10),(11,-17),(4,-19),(-13,-19)]],
        "S":[[(13,14),(8,19),(-6,19),(-13,14),(-13,7),(-8,3),(8,-2),(14,-7),
              (14,-14),(8,-19),(-7,-19),(-14,-14)]],
        "H":[[(-14,19),(-14,-19)],[(14,19),(14,-19)],[(-14,0),(14,0)]],
        "X":[[(-14,-19),(14,19)],[(-14,19),(14,-19)]],
        "N":[[(-14,-19),(-14,19),(14,-19),(14,19)]],
        "L":[[(-12,19),(-12,-19),(15,-19)]],
        "M":[[(-19,-18),(-19,18),(0,-3),(19,18),(19,-18)]],
        "F":[[(-12,-19),(-12,19),(15,19)],[(-12,1),(9,1)]],
    }
    if letter=="O":
        f.ring((0,0,0),15.5,5.3,ink,1.24)
    elif letter=="@":
        a=np.linspace(-.32,5.48,26)
        f.line([(20*math.cos(t),20*math.sin(t)) for t in a],0,3.6,ink)
        f.ring((-1,1,0),8,3.3,ink,1.1)
        f.line([(7,9),(7,-5),(11,-9),(17,-8),(19,-4)],0,3.2,ink)
    else:
        for s in strokes[letter]:
            f.line(s,0,5.2,ink)
    x,y={"B":(-6,1),"O":(0,19),"N":(0,0),"L":(-12,11),"M":(0,-1),
         "F":(-4,1),"@":(0,20)}.get(letter,(0,0))
    for j in [-1,1]:
        f.ball((x+2.7*j,y,5),(2.6,3.5,2.1),"w")
        f.ball((x+2.7*j,y,7),(1.45,2.15,1.15),"j")
    return f


def tower(name):
    f=Form()
    if name.startswith("glob"):
        ink={"glob":"h","glob_mid":"J","glob_small":"N"}[name]
        f.ball((0,-4,0),(22,18,16),ink,2.4)
        f.ball((-8,11,0),9,ink).ball((5,9,0),7,ink)
        f.ball((-10,9,10),(4.6,2.6,2),"S")
        f.ball((-16,4,9),2.3,"K")
        f.ball((0,-11,15),(4.5,2,1.7),"g")
        eyes(f,-4,15)
    if name in ("chanter","warden"):
        helm=name=="warden"
        f.ball((0,0,0),(18,20,15),"f" if helm else "N",3)
        f.ball((0,-3,9),(15,12,10),"j",2.5)
        if helm:
            f.line([(-19,6),(19,6)],14,3,"L")
            f.line([(0,19),(0,-10)],19,3,"G")
            f.pipe([(-1,16,-1),(6,24,-2),(17,23,-4)],[4.5,4,1],"H")
        else:
            f.line([(-14,-6),(0,-19),(14,-6)],11,3,"y")
            f.plate(radial(0,13,6,4),16,3,"X")
            f.line([(-17,-13),(0,-18),(17,-13)],17,3,"v")
        eyes(f,-1,18,7,2.5,"X" if helm else "K")
    if name=="clock":
        f.ring((0,0,0),19,4,"H").ball((0,0,0),(18,18,5),"v")
        for i in range(12):
            a=i*math.pi/6
            f.line([(r*math.cos(a),r*math.sin(a)) for r in [13,16]],5,1.15,"E")
        f.line([(-7,5),(0,0),(9,9)],7,1.7,"e").ball((0,0,8),2.6,"y")
        eyes(f,-6,6,5,2)
    if name=="heart":
        heart(f,0,0,0,20,"M")
        for s in [-1,1]:
            f.line([(s*4,-15),(s*13,-10),(s*19,1)],4,2.5,"L")
            f.line([(s*13,12),(s*7,9)],11,2.65,"j")
            f.line([(s*12,12),(s*8,10)],13,1.28,"X")
        f.line([(-23,1),(-10,1),(-4,8),(2,-8),(8,1),(22,1)],12,1.9,"W")
    return f


def orchard(name):
    f=Form()
    if name.startswith("flag"):
        s=1 if name=="flag" else -1
        f.line([(-15*s,-23),(-15*s,20)],0,2.5,"H")
        f.ball((-15*s,22,0),3.4,"y")
        f.plate([(-14*s,19),(20*s,12),(12*s,2),(20*s,-7),(-14*s,-3)],0,4,"u")
        f.plate(radial(0,7,6,5,inner=3),3,2,"w")
    elif name=="door":
        f.ball((0,0,0),(17,23,7),"F",5).ball((0,0,5),(13,20,5),"q",5)
        f.ball((7,-4,10),3.2,"y")
        f.plate(radial(0,10,6,4),10,2,"L")
    elif name in ("thorn_wall","spike"):
        for i in range(-1,2):
            x=i*13
            f.line([(x,-14),(x+3,18-7*abs(i))],0,[8,.9],"T" if name=="spike" else "N")
            f.line([(x,-12),(x+3,13-7*abs(i))],4,[4,.8],"w" if name=="spike" else "O")
        f.line([(-20,-14),(20,-14)],1,4,"7")
    else:
        c={"fruit_down":"H","fruit_up":"C","crown":"B","roller":"c"}[name]
        f.ball((0,-3,0),(20,19,17),c)
        f.line([(0,11),(5,21)],0,2.7,"E")
        f.line([(3,16),(-7,19),(-15,16)],3,[2,6,1],"C" if c!="C" else "B")
        f.ball((-10,8,10),(4,2,2),"v")
        eyes(f,-3,16,7,2.3)
        f.line([(-3,-8),(0,-10),(3,-8)],16,1.3,"D")
        for s in [-1,1]:
            f.ball((s*12,-8,12),(2.8,1.6,1.3),"t")
            if name=="roller":
                f.line([(s*11,10),(s*16,1),(s*14,-11)],9,2,"F")
        if name=="crown":
            for x,y in [(-15,13),(0,18),(15,12)]:
                f.ball((x,y,7),5,"H")
    return f


def save_portrait(name,scene,pitch=9):
    icon=render_icon(scene,pitch)
    icon.save(OUT/"portrait"/(name+".png"))


def cast():
    # Use the original head-and-shoulders poses independently of the crawl.
    portraits={
        "post":dict(head=(-6,0,0),scarf=(4,0,0),arm_l=(-4,0,4),arm_r=(-7,0,-3)),
        "tide":dict(head=(-8,0,0),hair=(5,0,0),lock=(6,0,0),arm_l=(-4,0,6),arm_r=(-4,0,-6)),
        "star":dict(head=(-8,0,0),hair=(4,0,0),lock=(6,0,0),arm_l=(-6,0,10),
                    arm_r=(4,0,-8),hole=(22,0,-20)),
    }
    for name in PLAYERS:
        pose={key:{"rot":rot} for key,rot in portraits[name].items()}
        scene=actor(name,turn={"post":29,"tide":-19,"star":-12}[name],pose=pose)
        pic=shot(scene,480,480,14.2,(0,25,0),pitch=7,ss=3)
        pic.resize((256,256),Image.Resampling.LANCZOS).save(OUT/"portrait"/(name+".png"))


def creatures(folder):
    for name in FOREST:
        m=load_model(name,PAL,folder)
        pose=load_clips(name,Path(folder)/"anim")["idle"].sample(0)
        group=assemble(m,pose,place(rotation(0,19,0),(0,0,0)))
        save_portrait(name,[(p.grid,t,True) for p,t in group])


def status():
    dest=OUT/"status"
    dest.mkdir(parents=True,exist_ok=True)
    for s in ("shield","frozen","caged","ghost","stone","stuck","weakened","locked","heavy",
              "thorns","invulnerable","rage","tired","marked","down","buff"):
        f=Form()
        if s in ("shield","invulnerable"):
            pts=[(-18,14),(0,19),(18,14),(15,-9),(0,-21),(-15,-9)]
            f.plate(pts,0,5,"v").plate([(x*.78,y*.78) for x,y in pts],5,3,"J" if s=="shield" else "y")
            f.plate(radial(0,1,8,4),8,2,"K" if s=="shield" else "W")
        elif s=="frozen":
            for i in range(6):
                ang=i*math.pi/3
                def pt(t,u=0):
                    return t*math.cos(ang)+u*math.sin(ang),t*math.sin(ang)-u*math.cos(ang)
                f.line([(0,0),pt(21)],0,2.5,"K")
                for j in [-1,1]:
                    f.line([pt(10),pt(17,6*j)],0,1.8,"S")
            f.ball((0,0,1),5,"J")
        elif s=="caged":
            for x in [-14,0,14]:
                f.line([(x,-17),(x,14),(0,21)],0,3.3,"B")
            for y in [-14,11]:
                f.line([(-19,y),(19,y)],2,3.2,"C")
            f.ball((0,-3,3),(6,7,4),"y",4)
        elif s=="ghost":
            f.ball((0,5,0),(17,16,12),"S").ball((0,-4,0),(17,11,12),"S",4)
            for x in [-12,0,12]:
                f.ball((x,-13,0),(5,6,9),"I")
            eyes(f,5,11,6,3)
        elif s=="stone":
            f.ball((0,0,0),(17,20,13),"8",4)
            eyes(f,3,12,7,3,"7")
            f.line([(-2,18),(3,11),(-1,6),(0,0)],13,1.6,"4")
            f.line([(-8,-7),(8,-7)],13,2,"7")
        elif s=="stuck":
            f.ball((0,-4,0),(17,13,12),"x")
            for x in [-14,-5,5,14]:
                f.line([(x,-13),(0,16)],8,2.4,"G")
            f.line([(-15,-14),(15,-14)],5,4,"E")
        elif s=="locked":
            f.ring((0,7,0),11,3,"T")
            f.ball((0,-7,3),(17,13,7),"y",5).ball((0,-4,10),4,"D")
            f.line([(0,-5),(0,-13)],10,2,"D")
        elif s=="heavy":
            f.ring((0,15,0),6.8,3,"I")
            f.plate([(-10,9),(10,9),(21,-16),(-21,-16)],0,7,"I")
            f.plate([(-8,6),(8,6),(17,-16),(-17,-16)],3,5,"f")
            f.line([(-21,-16),(21,-16)],4,2.1,"i")
            dart(f,(0,4),(0,-12),7,3.1,"L")
        elif s=="thorns":
            f.plate(radial(0,0,23,9,inner=12),0,5,"N")
            f.ring((0,0,5),11,2.3,"O")
        elif s=="rage":
            f.plate(radial(0,0,23,7,inner=14),0,6,"b")
            eyes(f,0,4,7,3,"W",True)
        elif s=="tired":
            f.ball((0,0,0),(19,18,12),"i")
            for j in [-1,1]:
                f.line([(j*4,3),(j*8,0),(j*12,2)],12,1.8,"j")
            f.ball((0,-7,11),(4,3,2),"j")
        elif s=="marked":
            f.ring((0,-13,0),17,2.8,"y",.34)
            f.plate([(-15,10),(-11,18),(0,22),(11,18),(15,10),(14,2),(0,-14),(-14,2)],3,5,"M")
            f.ball((0,9,6),(6,6,2.5),"w")
        elif s=="down":
            heart(f,0,0,0,18,"7")
            for j in [-1,1]:
                f.line([(-9,j*9),(9,-j*9)],11,2.8,"S")
        else:
            for x in [-8,8]:
                sign=1 if s=="buff" else -1
                dart(f,(x,-sign*17),(x,sign*19),0,3.3,"C" if sign==1 else "N")
        render_icon([f.part(turn=(0,-9,0))]).save(dest/(s+".png"))


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--forest",default=ASSETS)
    args=parser.parse_args()
    (OUT/"portrait").mkdir(parents=True,exist_ok=True)
    cast()
    creatures(args.forest)
    for group,make in [(TEMPLE,temple),(TOWER,tower),(ORCHARD,orchard)]:
        for name in group:
            save_portrait(name,[make(name).part(turn=(0,16,0))])
    for name,letter in LETTERS.items():
        save_portrait(name,[glyph(letter).part(turn=(0,-10,0))],6)
    status()
