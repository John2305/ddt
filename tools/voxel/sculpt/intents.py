"""Threat icons, indexed by actor and move. Rebuild with intents.py [actor ...].

Shared motifs denote the same game action, such as stealing, escaping or
reviving. All symbols are sculpted in the common palette and lit in 3D.
"""
import sys

from emblems import Form, OUT, radial, rotate, render_icon, plus, heart, dart


def jaws(kind):
    f = Form()
    body, chin = {
        "crawler": ("g","u"), "beetle": ("B","C"), "bat": ("N","M"),
        "snake": ("q","R"), "mimic": ("x","L"), "flytrap": ("M","C"),
        "flag_false": ("M","y"),
    }[kind]
    f.ball((0,0,0),(21,18,7),body)
    f.ball((0,-1,5),(19,13,5),"j")
    f.ball((0,-8,9),(10,5,2),"M")
    f.line([(-18,-9),(-11,-15),(0,-17),(11,-15),(18,-9)],8,3.3,chin)
    for side in (-1,1):
        x = side*10
        f.plate([(x-5,12),(x+5,12),(x+side,-4)],10,4,"w")
        f.plate([(x-3,-10),(x+3,-10),(x+3*side,-4)],10,3,"v")
        if kind == "crawler":
            f.line([(side*7,14),(side*11,22),(side*18,24)],-1,2.2,"u")
            f.ball((side*18,24,-1),3.6,"X")
        elif kind == "bat":
            f.plate([(side*8,12),(side*24,23),(side*20,0)],0,5,"N")
        elif kind == "flytrap":
            f.line([(side*15,-15),(side*23,-10),(side*26,5)],-1,[3.5,6,1],"C")
    if kind == "snake":
        f.line([(0,-6),(-2,-14),(1,-21)],14,2.6,"O")
        for side in (-1,1):
            f.line([(0,-19),(side*6,-25)],14,[2.4,1],"O")
    elif kind == "beetle":
        f.line([(-18,23),(-9,18),(0,16),(9,18),(18,23)],0,3,"C")
        f.line([(-13,24),(0,16),(13,24)],0,[5,3,5],"R")
    elif kind == "mimic":
        f.ball((0,15,4),(22,7,8),"H",5)
        plus(f,(0,18,13),8,"w")
    elif kind == "flag_false":
        f.line([(-21,-24),(-21,23)],0,2.6,"G")
        f.plate([(-20,22),(24,21),(17,11),(-20,13)],1,4,"M")
    return f


def seed():
    f = Form()
    f.line([(-23,-12),(-16,5),(-6,12),(6,13),(16,4)],-4,[1,2,3,4,4],"Q")
    f.plate([(-26,-12),(-25,-22),(-15,-11),(-11,-5),(-18,-4)],0,4,"C")
    f.ball((13,-5,3),(11,13,9),"F")
    f.ball((13,1,5),(12,6,9),"L")
    f.line([(13,6),(13,11),(22,15)],3,[3,4,1],"C")
    f.line([(7,-9),(6,-5)],11,1.7,"v")
    return f


def explosion(tone="fire"):
    f = Form()
    f.plate(radial(0,0,27,8,80,14),0,5,"Z" if tone=="fire" else "F")
    f.plate(radial(0,0,19,7,106,11),5,5,"X")
    if tone == "fire":
        f.plate(radial(0,0,11,6,85,6),9,3,"W")
    else:
        f.ball((0,-2,11),(10,10,7),"x")
        for s in (-1,1):
            f.ball((4*s,-2,17),(1.8,3.4,1.8),"j")
        f.ball((-2,7,11),(5,4,3),"G")
    return f


def horn():
    f = Form()
    f.line([(-20,11),(-4,11)],0,2.1,"y")
    f.line([(-25,2),(-5,2)],0,2.5,"X")
    f.line([(-20,-7),(-6,-7)],0,2.1,"Y")
    f.ball((3,-5,0),(15,14,10),"g")
    f.line([(-6,-15),(1,-5),(3,9)],8,3.3,"u")
    f.line([(6,-11),(18,-5),(24,9),(24,23)],1,[8.4,7,4.8,1.2],"G")
    f.line([(15,-4),(22,8),(24,23)],5,[5.4,3.8,1],"w")
    f.line([(20,6),(9,12)],3,[4.3,1.2],"v")
    f.ball((8,-6,11),(4,2.8,2.7),"X")
    return f


def stone(f,x,y,z,r,ink="8"):
    f.ball((x,y,z),(r,r*.93,r*.85),ink,3)
    f.line([(x-r*.47,y+r*.05),(x-r*.39,y+r*.42),(x+r*.17,y+r*.49)],
           z+r*.72,[r*.12,r*.19,r*.14],"T")
    f.line([(x+r*.42,y+r*.51),(x+r*.2,y),(x+r*.52,y-r*.13),
            (x+r*.28,y-r*.57)],z+r*.78,max(r*.074,1.1),"7")


def rock(kind):
    f = Form()
    if kind == "triple":
        for x,y in [(3,18),(17,0),(1,-17)]:
            f.line([(x-25,y+2),(x,y)],-1,[1.7,4.1],"y")
            stone(f,x,y,1,9)
    else:
        for i in range(3):
            y = (i-1)*9
            f.line([(-25+abs(y)*.45,y),(4,y)],0,[1.6,4],"N" if kind=="mirror" else "y")
        stone(f,7,0,0,18,{"elder":"7","captain":"8","mirror":"J"}[kind])
        if kind=="elder":
            f.ring((7,0,-3),18.7,2.6,"G")
        if kind=="mirror":
            f.plate(radial(4,0,7,4),16,2,"K")
    return f


def leap():
    f = Form()
    f.line([(-24,-14),(-19,2),(-10,15),(1,19),(12,15),(19,3)],0,[1,2,3,4,4,4],"y")
    dart(f,(18,6),(23,-12),1,3.5,"X")
    f.ball((-17,-18,0),(11,3,4),"8",5)
    f.ball((19,-18,0),(10,3,4),"8",5)
    f.ball((-7,4,5),(10,8,6),"g")
    f.line([(-8,-3),(-6,10)],11,2.4,"u")
    return f


def quake():
    f = Form()
    f.plate([(-25,-7),(-3,-8),(-11,-14),(-5,-20),(-12,-24),(-24,-22)],0,8,"8")
    f.plate([(24,-7),(8,-8),(1,-14),(6,-20),(0,-25),(24,-23)],0,8,"8")
    for s in (-1,1):
        f.line([(s*11,-5),(s*19,-3),(s*25,3)],4,[3.2,2.8,1.3],"X")
    f.ball((0,11,0),(13,12,8),"E",4)
    for x in [-10,-3,4,11]:
        f.ball((x,5,8),(3.4,9,5),"F",3)
        f.ball((x,1,12),(2.5,2.7,1.6),"L")
    f.line([(-12,12),(-5,11),(0,7)],11,4,"G")
    return f


def swarm():
    f = Form()
    for x,y,z in [(-15,7,0),(15,7,0),(0,-11,10)]:
        for s in [-1,1]:
            f.line([(x+s*2,y+6),(x+s*8,y+13)],z,[2,3],"y")
            f.ball((x+s*9,y,z),(3,5,3),"n")
        f.ball((x,y,z),(10,11,9),"N")
        f.ball((x,y+3,z+5),(9,5,5),"n")
        f.ball((x,y-5,z+6),(7,4,3),"X")
        for s in [-1,1]:
            f.ball((x+s*3.8,y+3,z+10),2.2,"W")
    return f


def cage():
    f = Form()
    for x in [-18,-6,6,18]:
        f.line([(x,-19),(x,7),(x*.68,16),(0,21)],0,2.9,"B")
    for y in [-18,9]:
        f.line([(-20,y),(20,y)],2,3.3,"C")
    f.line([(-20,5),(-25,11),(-23,21)],1,[2,4.9,1],"R")
    f.line([(19,-11),(25,-7),(27,0)],1,[2,4,1],"R")
    f.ring((0,-2,7),6,2.2,"y")
    f.ball((0,-9,7),(9,6.5,5),"L",4)
    f.ball((0,-9,11),(2,3,2),"E")
    return f


def solar(kind):
    f = Form()
    if kind=="charge":
        for deg in [0,90,180,270]:
            f.line(rotate([(26,0),(18,0)],deg),2,2.4,"R")
            f.plate(rotate([(12,0),(19,-5),(19,5)],deg),2,4,"Q")
        f.ball((0,0,0),10,"y").ball((-2,3,8),5,"W")
    else:
        for deg in range(0,360,45):
            f.line(rotate([(12,0),(27,0)],deg),0,[4.8,1],"Y")
        f.ball((0,0,0),14,"X")
        f.plate(radial(0,0,11,4,90,5),13,2,"W")
    return f


def slump(kind):
    f = Form()
    if kind=="tree":
        f.ball((0,-6,0),(21,14,9),"E",4)
        f.line([(-17,7),(-24,20)],-2,[6,2],"F")
        f.line([(9,4),(18,15),(26,16)],-2,[6,4,2],"C")
        f.line([(0,7),(-9,15),(-3,23)],-1,[4,6,1],"B")
    else:
        for s in [-1,1]:
            f.line([(s*13,5),(s*19,21)],1,[7,1],"v")
        f.ball((0,-5,0),(22,15,9),"p",3)
    for s in [-1,1]:
        f.line([(s*15,1),(s*10,-2),(s*6,1)],9,2.4,"j")
    f.ball((0,-12,8),(6,4,4),"j")
    f.line([(19,14),(18,4)],11,[1,4.5],"K")
    return f


JUNGLE = {
    "crawler_bite": lambda: jaws("crawler"),
    "pitcher_seed": seed,
    "spark_explode": explosion,
    "captain_ram": horn,
    "captain_rock": lambda: rock("captain"),
    "captain_leap": leap,
    "old_tree_quake": quake,
    "old_tree_swarm": swarm,
    "old_tree_cage": cage,
    "old_tree_charge": lambda: solar("charge"),
    "old_tree_exhaust": lambda: slump("tree"),
    "old_tree_release": lambda: solar("release"),
}


def wagon():
    f = Form()
    f.ball((-7,6,0),(15,13,10),"p",5)
    for x in [-16,2]:
        f.ball((x,6,0),(2.4,14,11),"7",5)
    f.plate(radial(-7,6,7,5,90,3.1),10,2,"X")
    f.line([(-22,-6),(8,-6)],8,3.5,"G")
    for x in [-16,2]:
        f.ball((x,-14,7),(8,8,5),"E")
        f.ring((x,-14,9),6,1.8,"G").ball((x,-14,12),2.6,"y")
    dart(f,(11,2),(27,2),0,4,"Q")
    return f


def shove():
    f = Form()
    f.ball((-9,-5,0),(12,12,7),"x")
    for i,h in enumerate([9,17,20,14]):
        x = -19+i*7
        f.line([(x,-3),(x,h)],0,3.3,"H")
    f.line([(-7,-10),(4,-1),(5,3)],5,[5,4,3],"L")
    f.line([(-13,-6),(-8,-3),(-3,-6)],7,1.6,"E")
    for x in [11,20]:
        f.line([(x,9),(x+7,0),(x,-9)],1,2.8,"X")
    return f


def sling():
    f = Form()
    f.line([(-6,-24),(-7,-6)],0,5,"E")
    f.line([(-20,13),(-16,1),(-7,-6),(4,1),(8,13)],0,4,"H")
    f.line([(-20,13),(-5,4),(8,13)],4,2.5,"M")
    for x in [-20,8]:
        f.ball((x,13,1),(5,4,5),"y")
    f.line([(-5,5),(18,20)],1,[1,4],"X")
    stone(f,17,19,4,8)
    return f


def totem(kind):
    f = Form()
    f.ball((0,-1,0),(12,20,8),"7",4)
    for s in [-1,1]:
        f.ball((0,s*20,1),(17,4,10),"G" if kind=="heavy" else "P",5)
        f.line([(-9,s*14),(9,s*14)],9,1.8,"v")
    if kind=="heavy":
        dart(f,(0,10),(0,-12),10,4,"X")
        for s in [-1,1]:
            f.line([(s*17,11),(s*17,-7)],0,2.5,"L")
            f.ball((s*17,-7,0),(5,6,5),"H",4)
    else:
        f.ring((0,5,10),7,2.9,"I")
        f.ball((0,-5,10),(11,8,4),"y",5)
        f.ball((0,-4,14),(3,3,2),"j").line([(0,-3),(0,-9)],14,1.9,"j")
        for s in [-1,1]:
            f.line([(s*15,8),(s*22,15)],0,2,"K")
            f.line([(s*15,-8),(s*22,-15)],0,2,"K")
    return f


def rescue(ink):
    f = Form()
    f.ball((-5,-6,0),(15,14,8),"8",4)
    f.ball((-5,6,0),(17,4,8),ink,5)
    for x in [-11,1]:
        f.ball((x,-3,8),(2.5,3.6,2),"j")
    f.line([(-10,-11),(-5,-13),(0,-11)],8,1.7,"v")
    dart(f,(18,-17),(18,17),0,4.1,"R")
    plus(f,(-5,16,2),9,"Q")
    return f


def wind():
    f = Form()
    for x,y,sign in [(8,9,1),(18,-5,-1)]:
        f.line([(-12,y),(x,y),(x+6,y+sign*5),(x+5,y+sign*11),
                (x-1,y+sign*13),(x-6,y+sign*8)],0,
               [3,3.3,3.3,3,2.9,1.6],"K" if sign==1 else "I")
        dart(f,(-9,y),(-25,y),2,2.65,"w")
    f.line([(-17,-18),(-9,-15),(0,-14)],0,[1,4,1],"C")
    return f


def flame(f,x=0,y=0,z=0,r=1):
    profile=[(-11,-10),(-14,-2),(-10,9),(-6,4),(-4,14),(4,22),
             (3,13),(10,4),(14,10),(15,-2),(10,-12),(2,-16),(-5,-15)]
    f.plate(rotate(profile,0,(x,y),r),z,6,"Z")
    f.plate(rotate([(-7,-10),(-8,-3),(-4,2),(-2,-2),(4,10),(9,-3),
                    (6,-10),(0,-14)],0,(x,y),r),z+5,3,"X")


def breath(mode):
    f = Form()
    if mode=="inhale":
        f.ball((0,-5,0),(16,19,9),"p")
        f.ball((0,-5,4),(12,16,8),"M")
        flame(f,0,-6,13,.68)
        for s in [-1,1]:
            dart(f,(25*s,16),(10*s,11),4,3.1,"I")
    else:
        f.plate([(-26,0),(-12,11),(-14,5),(3,16),(1,9),(23,21),(15,7),
                 (27,0),(17,-3),(22,-16),(3,-9),(6,-16),(-11,-7)],0,8,"Z")
        f.plate([(-24,0),(-5,7),(-6,2),(14,10),(10,3),(20,0),
                 (13,-8),(-8,-4)],6,3,"X")
        f.line([(-22,0),(8,0)],11,[2,3.5],"W")
    return f


TEMPLE = {
    "cart_roll": wagon,
    "mudling_explode": lambda: explosion("mud"),
    "mudling_push": shove,
    "slinger_shoot": sling,
    "beetle_bite": lambda: jaws("beetle"),
    "elder_rock": lambda: rock("elder"),
    "elder_totem": lambda: totem("heavy"),
    "elder_revive": lambda: rescue("P"),
    "younger_triple": lambda: rock("triple"),
    "younger_totem": lambda: totem("lock"),
    "younger_revive": lambda: rescue("G"),
    "drake_wind": wind,
    "drake_inhale": lambda: breath("inhale"),
    "drake_fire": lambda: breath("fire"),
    "drake_rest": lambda: slump("drake"),
}  # Temple


def smash(kind):
    f = Form()
    shaft = rotate([(-2,-23),(-2,6)],-37)
    f.line(shaft,0,4.3,"F")
    f.line(shaft,3,2,"G")
    head = [(-19,0),(15,0),(19,4),(19,16),(15,20),(-19,20)]
    f.plate(rotate(head,-37),1,11,{"hob":"P","orc":"B","warden":"f"}[kind])
    for x in [-16,13]:
        f.line(rotate([(x,2),(x,18)],-37),7,2.1,"y")
    if kind=="warden":
        f.plate(rotate([(-7,17),(6,17),(5,7),(0,2),(-6,7)],-37),9,3,"I")
    for deg in [105,147,187]:
        f.line(rotate([(4,0),(12,0)],deg,(-14,10)),0,[1,2.7],"X")
    return f


def steal(what):
    f = Form()
    f.ball((-1,-11,0),(16,9,6),"m",4)
    f.line([(-7,-16),(9,-16),(16,-9),(17,1)],0,4,"e")
    for x in [-14,-6,2,10]:
        f.line([(x,-14),(x,-8),(x+4,-4)],5,[4.2,3.5,2.9],"f")
    f.line([(-14,-9),(-20,-1),(-15,5)],3,[5,4,3],"i")
    if what=="boost":
        f.plate(radial(2,12,14,5,90,7),1,7,"y")
        f.plate(radial(2,12,8,5,90,4),6,3,"W")
    else:
        f.plate([(4,25),(-10,7),(-2,7),(-5,-2),(15,16),(5,16),(10,25)],0,6,"K")
    f.line([(18,14),(26,9)],0,1.9,"O")
    f.line([(17,19),(26,20)],0,1.9,"O")
    return f


def escape(ink):
    f = Form()
    f.plate([(-24,-8),(-15,-8),(-15,-1),(-6,-1),(-6,6),(3,6),(3,13),(12,13),
             (12,20),(24,20),(24,-20),(-24,-20)],-1,10,"7")
    for i in range(5):
        x,y = -24+9*i,-7+7*i
        f.line([(x,y),(x+10,y)],6,1.9,"T")
    dart(f,(-20,3),(3,22),1,3.5,ink)
    f.line([(-23,10),(-14,18)],0,1.7,"w")
    return f


def snake():
    f = Form()
    f.line([(-21,-19),(4,-19),(14,-13),(11,-6),(-10,1),(-13,9),(-6,15),(4,15)],
           0,[1.5,6,6,6,6,6,6,6],"u")
    f.line([(-17,-20),(3,-20),(13,-13),(10,-7),(-9,0)],5,[1.5,2,2,2,1.8],"Q")
    f.ball((8,15,3),(12,8,6),"C",3).ball((9,17,8),(3,4,2),"k")
    f.ball((8,18,10),1.3,"w")
    f.line([(16,12),(23,7)],6,2,"M")
    for d in [-1,1]:
        f.line([(22,7),(26,7+d*3)],6,[2,1],"M")
    return f


def eye(opened):
    f = Form()
    if opened:
        f.plate([(-26,0),(-15,12),(0,16),(14,12),(26,0),(14,-12),(0,-16),(-15,-12)],
                0,6,"N")
        f.ball((0,0,5),(21,12,6),"w")
        f.ball((0,0,9),(12,12,5),"C")
        f.ball((0,0,13),(3.5,10,3),"j")
        f.ball((-4,4,16),2.7,"W")
        for angle in [58,90,122]:
            f.line(rotate([(16,0),(24,0)],angle),0,[1.7,2.8],"O")
    else:
        f.ball((-7,5,0),(17,17,9),"N")
        for x in [-14,0]:
            f.line([(x-4,11),(x,9),(x+4,11)],9,1.7,"w")
        f.ball((-4,0,8),(6,5,3),"j")
        f.line([(-3,1),(12,-5)],11,[1.1,3],"y")
        f.line([(-4,-4),(8,-12)],11,[1.2,3],"y")
        stone(f,15,-12,11,10)
    return f


def mirror(count):
    f = Form()
    f.line([(-10,-25),(-10,-4)],-1,4,"E")
    f.ball((-9,5,0),(13,17,6),"J")
    f.ring((-9,5,4),13,2.6,"y",1.26)
    f.line([(-19,5),(-6,17)],6,2.1,"K")
    f.line([(-13,0),(-1,12)],6,1.8,"w")
    for i in range(count):
        y = 8-i*18
        f.line([(-6,y),(17,y)],7,[1.3,4.5],"O")
        f.ball((17,y,8),7,"N").ball((15,y+2,14),2.7,"W")
    return f


def collapse():
    f = Form()
    for x,y in [(-14,19),(11,19)]:
        f.ball((x,y,0),(11,5.5,4),"7",5)
    for i,(x,y,deg) in enumerate([(-17,6,11),(14,3,-19),(-5,-10,-15)]):
        f.plate(rotate([(-8,-4),(8,-4),(8,4),(-8,4)],deg,(x,y)),0,7,"H" if i==2 else "F")
    dart(f,(-19,-3),(-19,-24),5,3,"Y")
    dart(f,(15,-7),(15,-24),5,3,"Y")
    return f


LETTERS = {
    "bat_bite": lambda: jaws("bat"),
    "snake_bite": lambda: jaws("snake"),
    "hob_smash": lambda: smash("hob"),
    "mimic_bite": lambda: jaws("mimic"),
    "nymph_steal": lambda: steal("boost"),
    "nymph_escape": lambda: escape("X"),
    "leprechaun_steal": lambda: steal("stamina"),
    "leprechaun_escape": lambda: escape("K"),
    "orc_smash": lambda: smash("orc"),
    "medusa_summon": snake,
    "medusa_stone": lambda: eye(False),
    "medusa_gaze": lambda: eye(True),
    "flytrap_bite": lambda: jaws("flytrap"),
    "mirror_copy": lambda: mirror(1),
    "mirror_double": lambda: mirror(2),
    "mirror_rock": lambda: rock("mirror"),
    "mirror_collapse": collapse,
}  # Letters


def glob(kind,size):
    f = Form()
    ink = ["u","I","N"][size]
    def blob(x,y,r):
        f.ball((x,y,0),(r,r*.79,r*.77),ink,2.4)
        f.ball((x-r*.42,y+r*.37,r*.58),(r*.25,r*.14,r*.16),"w")
        for side in [-1,1]:
            f.ball((x+side*r*.29,y-r*.12,r*.73),(r*.123,r*.24,r*.12),"j")
    if kind=="split":
        for s in [-1,1]:
            blob(s*14,-6,12)
            dart(f,(s*5,7),(s*22,15),2,2.8,"Q")
        f.plate([(2,23),(-4,7),(0,7),(-2,-4),(4,9),(1,9)],2,3,"X")
    if kind=="slam":
        blob(0,1,18)
        dart(f,(0,25),(0,6),14,3.4,"X")
        f.line([(-23,-13),(-16,-19),(16,-19),(23,-13)],0,[2,3,3,2],"Y")
        for s in [-1,1]:
            f.line([(s*18,-13),(s*24,-9)],1,[1.8,3],"X")
            f.line([(s*19,14),(s*19,5)],1,[.9,1.7],"L")
    if kind=="spit":
        blob(-12,3,14)
        f.ball((-4,-2,10),(5,5,4),"k")
        f.line([(0,0),(8,-3),(17,-10)],7,[2,3.7,8],"C")
        f.ball((15,-8,14),2.3,"Q")
        f.ball((13,4,5),3.8,"R")
        f.ball((24,1,3),2.7,"C")
    return f


def chant():
    f = Form()
    f.ball((-8,-6,0),(14,13,7),"N")
    f.ball((-8,-6,5),(11,9,5),"e")
    for x in [-13,-4]:
        f.line([(x-2,-4),(x,-6),(x+2,-4)],11,1.45,"w")
    f.ball((-8,-12,10),(3,4,2),"O")
    for r in [4,11]:
        f.line([(-8-r,5),(-8-r*.78,5+r*.53),(-8,5+r*.74),
                (-8+r*.78,5+r*.53),(-8+r,5)],1,1.9,"O")
    dart(f,(17,-14),(17,18),0,3.8,"X")
    f.ball((-22,14,1),(4.5,3.2,3),"Q")
    f.line([(-19,14),(-19,24),(-14,21)],1,1.8,"Q")
    return f


def pendulum():
    f = Form()
    f.line([(-25,0),(-18,-11),(-6,-19),(9,-20),(21,-16)],0,
           [1.8,2.6,3.1,3.4,3.7],"X")
    f.plate([(25,-11),(16,-14),(22,-21)],1,4,"y")
    f.line([(1,22),(15,-4)],2,3.7,"H")
    f.ball((1,22,2),5,"L")
    f.ball((15,-4,2),(12,12,8),"L")
    f.ring((15,-4,8),8.5,2,"y")
    f.ball((15,-4,10),5.5,"E")
    return f


def gear(f,x,y,z,r):
    for a in range(0,360,45):
        f.line(rotate([(.75*r,0),(1.08*r,0)],a,(x,y)),z,r*.19,"H")
    f.ring((x,y,z),r*.65,r*.3,"G")
    f.ring((x,y,z+2),r*.58,r*.19,"y")


def gears():
    f = Form()
    for x,y in [(-14,13),(12,6),(-8,-11)]:
        gear(f,x,y,0,10)
    dart(f,(15,-8),(15,-23),4,3.3,"Y")
    f.line([(5,22),(5,16)],0,1.9,"X")
    f.line([(-23,1),(-23,-9)],0,1.9,"X")
    return f


def strike():
    f = Form()
    f.ring((0,-3,0),17,4.1,"H")
    f.ball((0,-3,0),(16,16,7),"v")
    for s in [-1,1]:
        f.line([(s*14,13),(s*22,19)],0,5.1,"V")
    f.line([(0,-3),(0,11)],8,2.6,"j")
    f.ball((0,-3,10),3.5,"Y")
    f.line([(-6,25),(-4,19)],1,1.9,"X")
    f.line([(6,25),(4,19)],1,1.9,"X")
    return f


def pulse():
    f = Form()
    heart(f,0,-2,0,22,"M")
    f.line([(-25,1),(-9,1),(-4,10),(2,-10),(8,3),(12,1),(25,1)],12,2.3,"W")
    return f


def shower():
    f = Form()
    for x,y in [(-16,3),(0,-6),(16,3)]:
        f.plate([(x-5,y+14),(x+5,y+14),(x,y-18)],1,6,"M")
        f.plate([(x-4,y+13),(x+1,y+13),(x,y-12)],5,2,"O")
        f.line([(x,y+19),(x,y+22)],0,2.2,"y")
    return f


def harden():
    f = Form()
    f.plate([(-21,14),(0,22),(21,14),(19,-5),(10,-16),(0,-23),(-11,-16),(-19,-4)],0,7,"J")
    f.plate([(-16,10),(0,17),(16,10),(14,-4),(8,-12),(0,-17),(-8,-11),(-15,-2)],6,4,"I")
    heart(f,0,1,10,12,"M")
    return f


TOWER = {
    f"{actor}_{move}": lambda m=move, s=size: glob(m,s)
    for size,actor in enumerate(["glob","glob_mid","glob_small"])
    for move in ["slam","spit","split"] if size!=2 or move!="split"
}
TOWER.update({
    "chanter_chant": chant,
    "warden_smash": lambda: smash("warden"),
    "clock_pendulum": pendulum,
    "clock_gears": gears,
    "clock_strike": strike,
    "heart_pulse": pulse,
    "heart_spikes": shower,
    "heart_shield": harden,
})


def thorn_wall():
    f = Form()
    for i in [-1,0,1]:
        y = 16*i
        f.line([(-16,y-7),(-9,y),(-16,y+7)],0,4.6,"B")
        f.line([(-10,y),(-1,y+5)],2,[4,1],"O")
        f.line([(-16,y),(-25,y-6)],0,[4,1],"N")
    dart(f,(6,0),(26,0),4,4.1,"X")
    return f


def apple(f,x,y,r):
    f.line([(x,y+r*.43),(x+r*.17,y+r*1.37)],1,r*.15,"E")
    f.line([(x,y+r*.85),(x-r*.52,y+r*1.24),(x-r*.99,y+r*1.23)],0,
           [r*.15,r*.34,r*.1],"C")
    for s in [-1,1]:
        f.ball((x+s*r*.31,y,0),(r*.71,r*.93,r*.76),"b")
        f.ball((x+s*r*.37,y,r*.78),(r*.145,r*.22,r*.13),"j")
    f.line([(x-r*.29,y+r*.25),(x-r*.56,y+r*.4)],r*.74,max(1,r*.1),"j")
    f.line([(x+r*.29,y+r*.25),(x+r*.56,y+r*.4)],r*.74,max(1,r*.1),"j")


def drop(sign,rain=False):
    f = Form()
    if rain:
        for x in [-16,0,16]:
            apple(f,x,-sign*10,8)
            dart(f,(x,sign*2),(x,sign*22),0,2.9,"K" if sign>0 else "X")
            f.plate(radial(x,sign*22,5.4,5,inner=2.3),3,2,"W")
        f.line([(-24,sign*25),(24,sign*25)],-1,1.7,"F")
    else:
        apple(f,-7,-sign*6,15)
        dart(f,(17,-sign*11),(17,sign*20),3,3.8,"K" if sign>0 else "X")
        f.line([(-21,sign*22),(6,sign*22)],0,2.6,"H")
        f.plate(radial(-7,sign*19,8,6,inner=3),3,2,"X")
    return f


def spike():
    f = Form()
    f.ball((0,-16,0),(25,6,7),"F",5)
    for x in [-16,0,16]:
        h=23-abs(x)*.55
        f.plate([(x-7,-11),(x+7,-11),(x,h)],1,6,"7")
        f.plate([(x-6,-9),(x,-9),(x,h)],5,2,"S")
        f.ball((x,-7,6),(3,2,2),"Y")
    return f


def door():
    f = Form()
    f.plate([(-10,-5),(-10,16),(-6,22),(4,25),(12,22),(17,15),(17,-5)],-1,8,"G")
    f.ball((4,7,3),(10,13,6),"E",4)
    f.ball((11,7,9),2.8,"y")
    f.line([(-3,-5),(-11,-17),(-20,-10)],1,3,"E")
    f.line([(-24,-10),(-17,-17)],4,3.5,"H")
    f.line([(7,-5),(17,-7),(13,-18)],0,3,"E")
    f.line([(12,-20),(22,-20)],4,3.5,"H")
    for y in [3,12]:
        f.line([(-26,y),(-16,y)],0,1.9,"X")
    return f


def roller(mode):
    f = Form()
    if mode=="roll":
        apple(f,0,0,15)
        for angle in [0,180]:
            f.line(rotate([(-22,2),(-20,12),(-12,20),(-1,23),(10,21)],angle),
                   -1,[2,2.3,3.1,3.2,3.6],"y")
            f.plate(rotate([(7,15),(10,27),(19,17)],angle),1,4,"X")
    else:
        for s in [-1,1]:
            f.plate([(s*25,4),(s*17,4),(s*10,-18),(0,-18),(0,-24),(s*25,-24)],0,5,"F")
        if mode=="stuck":
            apple(f,0,-2,15)
            for s in [-1,1]:
                f.line([(s*12,5),(s*20,14)],4,[2.8,4.3],"G")
                f.line([(s*15,0),(s*24,6)],4,[2.3,3.8],"G")
        else:
            apple(f,-3,11,10)
            dart(f,(16,0),(16,23),0,3.6,"R")
            f.line([(-10,-14),(-10,-4)],0,2,"X")
            f.line([(0,-14),(0,-6)],0,2,"X")
    return f


ORCHARD = {
    "thorn_wall_advance": thorn_wall,
    "fruit_down_drop": lambda: drop(-1),
    "fruit_up_rise": lambda: drop(1),
    "spike_stab": spike,
    "flag_false_bite": lambda: jaws("flag_false"),
    "door_run": door,
    "crown_drop": lambda: drop(-1,True),
    "crown_rise": lambda: drop(1,True),
    "roller_roll": lambda: roller("roll"),
    "roller_stuck": lambda: roller("stuck"),
    "roller_escape": lambda: roller("escape"),
}

INTENTS = JUNGLE | TEMPLE | LETTERS | TOWER | ORCHARD


def main(actors):
    folder = OUT / "intent"
    folder.mkdir(parents=True, exist_ok=True)
    for name, make in INTENTS.items():
        if actors and name.rsplit("_",1)[0] not in actors:
            continue
        image = render_icon([make().part(turn=(0,-10,0))])
        image.save(folder / (name+".png"))
        print(name, image.getbbox(), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
