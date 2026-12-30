"""A bestiary, attack reliefs and silhouette keys for the dark vault."""
from emblems import Form, OUT, dart, fireball, render_icon, radial, rotate
from preview import actor
from relic_vault import RELICS


GLYPHS="exp_bat exp_snake exp_t exp_d exp_z".split()
CAST=[*GLYPHS,"eclipse"]
MOVES=dict(zip(GLYPHS,["bite","bite","club","toss","smash"]))
CAGE=["cage_drop","cage_swing","cage_open","cage_shift","cage_lock"]
MARKS=["bound","lit","amulet"]


def bite(n):
    f=Form()
    tone="N" if n=="exp_bat" else "C"
    if n=="exp_bat":
        for s in [-1,1]:
            f.plate([(s*1,5),(s*11,15),(s*20,19),(s*26,15),
                     (s*19,11),(s*17,3),(s*12,6),(s*7,1)],-3,4,"^")
    else:
        f.ball((0,1,0),(18,21,8),"B")
        f.line([(0,-5),(0,-21),(-4,-25)],13,1.42,"M")
        f.line([(0,-21),(4,-25)],13,1.42,"M")
    f.ball((0,3,2),(16,15,8),tone)
    f.ball((0,-1,7),(14,12,6),"r")
    f.line([(-12,7),(0,11),(12,7)],11,4,tone)
    for s in [-1,1]:
        f.line([(s*10,7),(s*9,1),(s*6,-9)],14,[3.8,3.6,1.13],"w")
        f.ball((s*6,13,10),(3,3.8,3),"X")
        f.ball((s*6,13,12),(1.4,2.6,1.8),"j")
    return f


def blow(n):
    f=Form()
    if n=="exp_t":
        f.line([(-19,-20),(15,16)],0,[2.9,7.3],"F")
        f.line([(-11,-11),(15,16)],3,[2.9,5.1],"H")
        for k in (-6,11):
            f.line([(k-3,k+3),(k+3,k-3)],7,2.7,"L")
        f.line([(22,-3),(19,-11),(13,-16),(5,-18)],-2,[2,3,2,1.3],"I")
    if n=="exp_d":
        fireball(f,11,0,0,12)
    if n=="exp_z":
        f.plate(radial(0,-13,17,8,11,6),-5,3,"X")
        f.line([(-18,6),(19,6)],0,6,"i")
        f.line([(-17,5),(-17,-4)],0,6,"f")
        f.ball((0,9,5),(11,13,6),"e",5)
        f.line([(0,7),(15,24)],2,3.5,"H")
        for k in [-1,1]:
            dart(f,(k*20,18),(k*20,9),8,1.82,"y")
    return f


def door(f,x,y,z=0,k=1,ink="T"):
    points=[(-15,-12),(-15,6),(-9,13),(0,16),(9,13),(15,6),(15,-12),(-15,-12)]
    f.line(rotate(points,0,(x,y),k),z,2.72*k,ink)
    for s in (-1,1):
        f.line([(x+s*5*k,y-11*k),(x+s*5*k,y+13*k)],z,1.78*k,ink)
    f.line([(x-14*k,y+5*k),(x+14*k,y+5*k)],z+2,2.42*k,"L")
    return f


def symbol(key):
    f=Form()
    if key=="cage_drop":
        door(f,0,8,0,.93)
        dart(f,(0,1),(0,-23),6,4.08,"!")
        for s in [-1,1]:
            f.line([(s*12,-10),(s*21,-15)],3,1.71,"X")
    if key=="cage_shift":
        door(f,-12,1,0,.76,"f")
        door(f,12,1,7,.76)
        dart(f,(-14,-12),(12,-12),12,3.02,"K")
    if key=="cage_swing":
        f.line([(0,24),(12,4)],-2,2.48,"y")
        f.ring((0,23,0),3.83,1.62,"i")
        door(f,12,-4,0,.73)
        f.line([(-23,-3),(-15,-13),(-6,-17),(6,-20)],3,2.07,"@")
        dart(f,(-12,-15),(-24,-5),4,2.57,"K")
    if key=="cage_open":
        for s in [-1,1]:
            f.line([(s*22,-12),(s*22,10),(s*14,16),(s*14,-19),(s*22,-12)],0,2.12,"i")
            f.line([(s*22,2),(s*14,6)],3,1.72,"y")
        f.plate(radial(0,3,13,5,90,5),9,4,"X")
        f.line([(0,-9),(0,-20)],7,2.56,"W")
    if key in ("bound","cage_lock"):
        door(f,0,-1,0,1.25,"i")
        if key=="bound":
            f.ring((0,0,8),4.9,2.54,"y")
            f.ball((0,-7,10),(10,8,4),"y",4)
            f.ball((0,-6,14),2.87,"r").line([(0,-6),(0,-11)],14,1.53,"r")
        else:
            for s in [-1,1]:
                dart(f,(s*25,0),(s*8,0),9,2.6,"K")
            f.ring((0,4,9),4.6,1.9,"K")
            f.ball((0,-5,11),(7.6,7.1,3),"K",4)
            f.plate(radial(0,-4,6,4,90,2.53),14,3,"W")
    if key=="lit":
        f.ball((0,0,2),(18,12,7),"w")
        f.ball((0,0,9),8,"J").ball((0,0,14),5,"n")
        f.ball((-2,3,18),2.3,"W")
        for x,y in radial(0,0,23,8):
            t=.82 if abs(y)<11 else .71
            f.line([(x*t,y*t),(x,y)],8,1.84,"X")
    return f


def entries():
    return {
        "portrait":CAST,
        "intent":[n+"_"+v for n,v in MOVES.items()]+["eclipse_"+v for v in CAGE],
        "item":["flare"],"status":MARKS,"route":["escape"],
        "unknown":[f"{kind}_{i}" for kind in ("potion","scroll") for i in range(8)],
        "relic":list(RELICS),
    }


def build():
    def write(group,name,scene,pitch=9):
        if isinstance(scene,Form):
            scene=[scene.part(turn=(0,-6,0))]
        render_icon(scene,pitch).save(OUT/group/(name+".png"))
    for n in CAST:
        write("portrait",n,actor(n,turn=0),6)
    for n,attack in MOVES.items():
        write("intent",n+"_"+attack,bite(n) if attack=="bite" else blow(n))
    for name in CAGE:
        write("intent","eclipse_"+name,symbol(name))
    write("item","flare",actor("shot_flare",roll=37))
    write("status","amulet",actor("amulet"))
    write("route","escape",actor("exit_stair","open",49),13)
    for name in ("bound","lit"):
        write("status",name,symbol(name))


if __name__=="__main__":
    build()
