"""Paw prints, crossing signals and the trench specialists' next moves."""
from math import radians, cos, sin

from emblems import Form, OUT, dart, render_icon, radial, stone_ball
from preview import actor


MOVES={"trench_builder":["bridge_board","trench_stone"],
       "trench_worm":["worm_mound","worm_emerge","worm_break","trench_stone"],
       "iron_hog":["hog_plate","hog_roll","trench_stone"]}
TRACKS=["track_small","track_medium","track_large"]
TRAITS=["trench_stop","trench_climb","trench_bridge","trench_fill","trench_burrow",
        "trench_stone","trench_mine"]
GATES=["elite_plain","elite_gamble"]
FINDS=["buried_chest","buried_nest","buried_shard"]


def groups():
    return {"portrait":list(MOVES),"intent":[n+"_"+m for n in MOVES for m in MOVES[n]],
            "status":TRACKS+TRAITS,"route":GATES}


def paw(rank):
    f=Form()
    size=[12,14,16][rank]
    f.ball((0,-6,0),(size-3,11,6),"~",2.22)
    for x in (-1,1):
        f.ball((x*size*.48,-13,0),(size*.62,8,6),"~")
    count=rank+2
    for j in range(count):
        angle=radians(90+[-28,-52,-65][rank]+j*[56,52,43.33][rank])
        x=cos(angle)*(19+rank)
        y=-1+sin(angle)*20
        r=7.3-rank*.94
        f.ball((x,y,0),(r,r*1.24,5),"Q",2.15)
    return f


def pit(f):
    for s in [-1,1]:
        f.plate([(s*x,y) for x,y in ((9,0),(23,0),(23,-18),(6,-18))],-5,5,"F")
        f.line([(s*10,0),(s*24,0)],-1,2.44,"C")


def plank(f,y=1):
    f.ball((0,y,1),(22.5,4.5,3),"H",7)
    for s in (-1,1):
        f.ball((s*17,y,3),(2.23,5,2.1),"e",5)
        f.ball((s*17,y,6),1.49,"y")


def cue(name,owner):
    f=Form()
    if name=="bridge_board":
        pit(f)
        plank(f,5)
        dart(f,(0,24),(0,11),6,2.65,"K")
    elif name=="worm_mound":
        return actor("worm_mound","idle",5)
    elif name=="worm_emerge":
        f.ball((0,-10,0),(10,11,8),"N")
        dart(f,(0,-1),(0,25),1,4,"Q")
        for s in (-1,1):
            f.line([(12*s,-7),(19*s,-3)],0,2.7,"L")
            f.ball((s*12,-17,6),(11,5,4),"F")
    elif name=="worm_break":
        f.plate(radial(0,0,24,8,0,12.5),1,4,"!")
        f.plate(radial(0,0,17,6,0,9),5,3,"X")
        f.ball((0,0,11),(11,9,6),"N")
        for x in (-5,5):
            for s in [-1,1]:
                f.line([(x-2.3,-s*2.4),(x+2.3,s*2.4)],17,1.61,"S")
    elif name=="hog_plate":
        for i in [-1,0,1]:
            u,v=i*13,4-i*i*6
            f.plate([(u-8,v-6),(u,v+18),(u+8,v-6)],0,4,"S")
            f.ball((u,v-3,3),(9,9,4),"f",3)
            f.ball((u,v-4,7),4.7,"y")
        for s in [-1,1]:
            dart(f,(22*s,-18),(3*s,-18),4,2.73,"K")
    elif name=="hog_roll":
        f.ball((4,0,0),17,"f")
        f.ring((4,0,10),10.7,2.34,"i")
        f.line([(4,-8),(4,8)],15,2.67,"y")
        f.ball((4,0,16),5.3,"0")
        for i in [-1,0,1]:
            f.line([(-24,9*i),(-12-4*(i==0),9*i)],3,2.14,"K")
    elif name=="trench_stone":
        bands={"trench_builder":"y","trench_worm":"^","iron_hog":"%",None:"S"}
        ink=bands[owner]
        f.line([(-24,-11),(-18,2),(-9,11),(4,16),(13,14)],0,[1.42,3,3.15,3.2,1.5],ink)
        f.ball((14,7,1),(11,10,9),"9",2.53)
        f.line([(7,4),(17,10)],10,2.1,"7")
        if owner=="trench_builder":
            f.ball((-7,-10,1),(12,10,6),"y")
            f.line([(-22,-16),(9,-16)],4,2.6,"0")
            f.ball((-6,-7,7),4.7,"e")
            f.ball((-6,-7,10),3.1,"@")
        elif owner=="trench_worm":
            f.ball((-6,-16,2),(13,7,4),"N")
            for s in (-1,1):
                f.line([(-6+s*6,-12),(-6+s*11,-2)],5,1.89,"^")
                f.ball((-6+s*11,-2,5),3.63,"~")
        elif owner=="iron_hog":
            for x in (-17,-5,7):
                y=-3 if x==-5 else -9
                f.plate([(x-6,y-10),(x,y+5),(x+6,y-10)],3,4,"S")
                f.ball((x,y-9,6),4.55,"i")
        else:
            dart(f,(-3,-8),(19,-16),4,3.31,"K")
    else:
        raise ValueError(name)
    return f


def trait(name):
    f=Form()
    if name=="trench_stop":
        # A blocked footprint also appears beside each lit size on the bank.
        f.ball((0,0,0),(12,8,6),"0")
        for x in (-12,0,12):
            f.ball((x,11 if x else 16,0),(4.72,6,4),"Q")
        for x in (-15,15):
            f.line([(x,-7),(x,-22)],0,2.35,"E")
        f.ball((0,-11,5),(24,5.4,4),"!",7)
        for x in (-15,0,15):
            f.line([(x-2,-15),(x+2,-8)],9,2.14,"S")
    elif name=="trench_climb":
        for x in (-12,2):
            f.line([(x,-22),(x,21)],-2,2.55,"F")
        for y in (-17,-6,5,16):
            f.line([(-12,y),(2,y)],0,1.72,"G")
        dart(f,(15,-15),(15,21),3,3.21,"K")
    elif name=="trench_bridge":
        for y in (-11,0,11):
            plank(f,y)
    elif name=="trench_fill":
        pit(f)
        f.ball((0,-12,0),(9,7,6),"H")
        f.ball((-4,0,0),5,"G")
        f.ball((0,14,0),6.5,"H")
        for s in (-1,1):
            dart(f,(s*15,20),(s*10,5),7,2.15,"K")
    elif name=="trench_burrow":
        f.ball((0,0,0),(23,5,4),"F",3)
        f.line([(-18,14),(-13,-12),(-5,-19),(5,-19),(11,-13),(16,6)],6,2.66,"^")
        dart(f,(15,0),(18,20),6,3.12,"^")
    elif name=="trench_mine":
        pit(f)
        stone_ball(f,0,-4,2,10,"e","y")
        f.line([(-2,6),(0,14),(7,14)],7,1.87,"G")
        f.plate(radial(9,15,9,6,0,4),8,3,"X")
    else:
        return cue(name,None)
    return f


def gate(hard):
    f=Form()
    for i in range(2+int(hard)):
        x=(i-(1 if hard else .5))*16
        f.ball((x,-16,5),(7,8,4),"y",3.85)
        f.ball((x,-16,10),4.35,"0")
    f.plate([(-16,9),(-12,21),(12,21),(16,9),(12,-5),(-12,-5)],0,6,"N" if hard else "P")
    for s in (-1,1):
        f.line([(s*12,13),(s*20,16),(s*24,25 if hard else 17)],2,[5.1,3.4,1.2],"!" if hard else "S")
        f.line([(s*4,5),(s*10,9)],6,2,"X" if hard else "@")
    if hard:
        f.line([(0,2),(0,12)],6,2.6,"y")
        f.plate(radial(0,19,7,4),8,3,"!")
    return f


def build():
    for group in groups():
        (OUT/group).mkdir(exist_ok=True)

    def export(group,key,scene):
        if isinstance(scene,Form):
            scene=[scene.part(turn=(0,-6,0))]
        render_icon(scene,6).save(OUT/group/(key+".png"))

    for n,moves in MOVES.items():
        export("portrait",n,actor(n))
        for move in moves:
            export("intent",n+"_"+move,cue(move,n))
    for i,n in enumerate(TRACKS):
        export("status",n,paw(i))
    for n in TRAITS:
        export("status",n,trait(n))
    for i,n in enumerate(GATES):
        export("route",n,gate(bool(i)))


if __name__=="__main__":
    build()
