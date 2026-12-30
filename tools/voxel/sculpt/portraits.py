"""Turn-order portraits and status miniatures, all rendered from solid models."""
from pathlib import Path
import argparse
import math
import numpy as np
from PIL import Image
from emblems import Form, OUT, X,Y,Z, dart, heart, radial, render_icon
from preview import PAL, PLAYERS, actor, shot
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
    return f


def glyph(letter):
    f=Form()
    ink=dict(zip("BSHXNLOF@","NChOLyJqI"))[letter]
    strokes={
        "B":[[(-13,-19),(-13,19),(3,19),(11,16),(13,10),(10,4),(4,1),(-12,1)],
             [(2,1),(12,-2),(15,-10),(11,-17),(4,-19),(-13,-19)]],
        "S":[[(13,14),(8,19),(-6,19),(-13,14),(-13,7),(-8,3),(8,-2),(14,-7),
              (14,-14),(8,-19),(-7,-19),(-14,-14)]],
        "H":[[(-14,19),(-14,-19)],[(14,19),(14,-19)],[(-14,0),(14,0)]],
        "X":[[(-14,-19),(14,19)],[(-14,19),(14,-19)]],
        "N":[[(-14,-19),(-14,19),(14,-19),(14,19)]],
        "L":[[(-12,19),(-12,-19),(15,-19)]],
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
    x,y={"B":(-6,1),"O":(0,19),"N":(0,0),"L":(-12,11),
         "F":(-4,1),"@":(0,20)}.get(letter,(0,0))
    for j in [-1,1]:
        f.ball((x+2.7*j,y,5),(2.6,3.5,2.1),"w")
        f.ball((x+2.7*j,y,7),(1.45,2.15,1.15),"j")
    return f


def jelly(name):
    # Bring the swallowed object to the front of the droplet. The icon
    # is opaque and the real translucent shell hides it at 29 pixels.
    ink,deep,glint={
        "glob":("h","g","@"),
        "glob_mid":("J","P","I"),
        "glob_small":("N","r","O"),
    }[name]
    f=Form()
    f.ball((0,-1,0),(23,20,16),ink,2.5)
    f.ball((-7,13,0),(11,11,10),ink).ball((5,12,0),8,ink)
    for s in (-1,1):
        f.ball((s*16,-14,0),(9,7,10),ink)
    f.tint(Y < -5+.012*X**2,deep)
    f.tint((Y < -17) | ((Y>13)&(X<0)),glint)
    f.line([(-15,11),(-12,15),(-8,17)],9.5,[1.45,2.4,1.9],"S")
    f.ball((16,10,9),2,glint)
    eyes(f,7,15,9,3.3)
    f.ball((0,4,16),(3.7,2.3,1.65),"j")
    f.ball((0,3,17.6),(1.9,1,1),"t")
    if name=="glob":
        f.ring((-9,-9,16),5.4,2.5,"0")
        f.line([(-4,-8),(15,-8)],16,2.45,"0")
        for x in (8,15):
            f.line([(x,-9),(x,-14)],16,2.14,"y")
    elif name=="glob_mid":
        f.plate([(-16,-3),(-5,-9),(-16,-15)],14,4,"0")
        f.ball((3,-9,15),(11,7,5),"Y")
        f.line([(-2,-14),(-3,-9),(-2,-4)],19,1.85,"0")
        f.ball((8,-8,19),2.04,"j")
    else:
        f.plate(radial(0,-9,11,5,inner=5.35),16,4,"0")
        f.ball((0,-9,18),3.05,"W")
    return f


def tower(name):
    f=Form()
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
    elif name=="thorn_wall":
        # Sideways barbs, distinct from the upward spikes on the floor.
        vine=[(-12,-22),(-10,-14),(-14,-7),(-10,0),(-14,8),(-10,15),(-12,23)]
        f.line(vine,0,6.4,"A")
        f.line(vine,4,3.7,"B")
        for y in (-15,0,15):
            f.line([(-11,y),(-22,y+5)],0,[3.6,.45],"B")
            f.line([(-6,y),(1,y),(23,y+6)],1,[6.1,6.6,.5],"N")
            f.line([(-1,y),(3,y+1),(23,y+6)],4,[4.7,4.25,.5],"O")
            f.line([(1,y+2),(15,y+5)],7,[1.8,.45],"t")
    elif name=="spike":
        for i in range(-1,2):
            x=i*13
            f.line([(x,-14),(x+3,18-7*abs(i))],0,[8,.9],"T")
            f.line([(x,-12),(x+3,13-7*abs(i))],4,[4,.8],"w")
        f.line([(-20,-14),(20,-14)],1,4,"7")
    else:
        c={"fruit_down":"H","fruit_up":"C"}[name]
        f.ball((0,-3,0),(20,19,17),c)
        f.line([(0,11),(5,21)],0,2.7,"E")
        f.line([(3,16),(-7,19),(-15,16)],3,[2,6,1],"C" if c!="C" else "B")
        f.ball((-10,8,10),(4,2,2),"v")
        eyes(f,-3,16,7,2.3)
        f.line([(-3,-8),(0,-10),(3,-8)],16,1.3,"D")
        for s in [-1,1]:
            f.ball((s*12,-8,12),(2.8,1.6,1.3),"t")
    return f


def on_stage(name, pose, yaw, pitch, keep=(), folder=ASSETS):
    """Pose the actual rig, framing only the parts that read in the turn queue."""
    rig=load_model(name,PAL,folder)
    group=assemble(rig,pose,place(rotation(0,yaw,0),(0,0,0)))
    return render_icon([(p.grid,t,True) for p,t in group
                        if not keep or p.name.startswith(keep)],pitch)


def portrait(name,forest_folder=ASSETS):
    if name in FOREST:
        pose=load_clips(name,Path(forest_folder)/"anim")["idle"].sample(0)
        if name!="old_tree":
            return on_stage(name,pose,19,9,folder=forest_folder)
        # Clear the trunk and fists from the whiskers. Keep all three buds.
        pose["crown"]={"scale":(.93,.77,.90)}
        for side in "lr":
            pose["canopy_"+side]={"scale":(.78,)*3}
            pose["eye_"+side]={"scale":(1.2,1.3,1.23)}
        return on_stage(name,pose,9,6,
                        ("head","eye_","iris_","brow_","whisker_","horn_","canopy_","crown"),forest_folder)
    if name=="drake":
        pose={"jaw":{"rot":(23,0,0)}}
        for side in "lr":
            pose["eye_"+side]={"scale":(1.15,)*3}
        return on_stage(name,pose,-21,5,("head","jaw","eye_","tongue"))
    if name=="medusa":
        # Keep a gap between the snakes, and the diagonal strokes of the M clear.
        pose={"body":{"scale":(1.22,1,1)}}
        for side in "lr":
            pose["adder_"+side]={"scale":(1.04,1.13,1.27)}
            pose["eye_"+side]={"scale":(1.1,)*3}
        return on_stage(name,pose,0,2)
    if name=="clock":
        pose={"minute":{"rot":(0,0,-50)},"weight":{"rot":(0,0,9)}}
        return on_stage(name,pose,-4,5)
    if name=="crown":
        pose={"trunk":{"scale":(1,.76,1)},"top":{"scale":(1.22,1.58,1.31)}}
        for j in range(3):
            pose["fruit_"+str(j)]={"scale":(1.39,)*3}
        return on_stage(name,pose,6,5)
    if name=="roller":
        pose=load_clips(name,Path(ASSETS)/"anim")["stuck"].sample(0)
        pose["eyes"]={"scale":(1.26,1.22,1)}
        pose["leaf"]={"scale":(1.3,1.34,1.2)}
        for side in "lr":
            for n in "01":
                pose["hand_"+side+n]["scale"]=(.64,)*3
        return on_stage(name,pose,0,5)
    if name in LETTERS:
        return render_icon([glyph(LETTERS[name]).part(turn=(0,-10,0))],6)
    if name.startswith("glob"):
        return render_icon([jelly(name).part()],5)
    make=temple if name in TEMPLE else tower if name in TOWER else orchard
    return render_icon([make(name).part(turn=(0,16,0))])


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
    for name in [*FOREST,*TEMPLE,*LETTERS,*TOWER,*ORCHARD]:
        portrait(name,args.forest).save(OUT/"portrait"/(name+".png"))
    status()
