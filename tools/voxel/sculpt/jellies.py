"""Three sizes of translucent droplets with different things tumbling inside."""
from forms import Form, save, tr, clip, COORD

NAMES = ("glob", "glob_mid", "glob_small")
TINT = ("h", "J", "N")
LIGHT = ("K", "I", "O")


def sculpture(i):
    # Only this shell is translucent. Highlights and eyes follow its surface.
    color, light = TINT[i], LIGHT[i]
    body = Form("shell")
    body.orb(color, (0,10,0), (16,12,12), 2.42)
    body.orb(color, (-5,19,0), (7,7,7)).orb(color, (4,18,0), (6,6,6))
    for side in [-1,1]:
        body.orb(color, (side*11,4,0), (6,4,8))
    x,y,z=COORD
    body.mark(("g","P","r")[i], y<3, paint=True)
    body.mark(light, y>22, paint=True)
    body.mark(".", y<0, paint=True)
    glint=Form("glint",(-5,20,8),"shell")
    glint.line("S",(-10,19,6),(-6,22,6),1.6,1.85)
    glint.orb(light,(-13,16,6),1.45)
    glint.orb(light,(8,19,6),1.45)
    eyes=Form("eyes",(0,15,10),"shell")
    for s in [-1,1]:
        eyes.orb("j",(6*s,15,10.4),(2.5,3.25,2.1))
        eyes.orb("w",(6*s-.7,16.5,12),1.2)
    mouth=Form("mouth",(0,13,12),"shell")
    mouth.orb("j",(0,13,12),(3.2,1.8,1.6))
    mouth.orb("t",(0,12,13),(1.7,1.05,.95))
    prize=Form("prize",(0,6,4),"shell")
    if i==0:
        prize.ring("X",(-5,6,4),3.3,1.48).line("y",(-2,6,4),(8,6,4),1.5)
        for k in (4,8):
            prize.line("X",(k,6,4),(k,3,4),1.28)
    elif i==1:
        prize.orb("Y",(1,6,4),(5.25,3.4,2.4))
        for s in [-1,1]:
            prize.line("X",(-4,6,4),(-8,6+s*2.8,4),1.15,1.55)
        prize.orb("j",(3.5,7,6),1.15)
        prize.line("X",(-1,4,6),(-1,8,6),1.05)
    else:
        for dx,dy in [(0,4.2),(5,1),(3,-3.7),(-3,-3.7),(-5,1)]:
            prize.line("X",(0,6,4),(dx,6+dy,4),2.75,1.15)
        prize.orb("W",(0,6,6),1.6)
    gob=Form("drop",(0,12,14),"shell",True)
    gob.orb(color,(0,12,14),(3.8,3.6,3.7)).orb(light,(-1,13,17),1.35)
    parts=[body,glint,eyes,mouth,prize,gob]
    if i<2:
        for tag in ("a","b"):
            bud=Form("bud_"+tag,hidden=True)
            bud.orb(TINT[i+1],(0,4,0),(6,4,5),2.5)
            for side in (-1,1):
                bud.orb("j",(side*2,4,5),(1.1,1.6,1.1))
            bud.orb("S",(-2,7,3),1.3)
            parts.append(bud)
    return parts


def clips(i):
    sx,sy=(2.12,1.41,.82)[i],(2.15,1.54,.92)[i]
    def pose(w=1,h=1,y=0,x=0,eye=1,gape=1,spin=0,bob=0,shine=0,drop=None,fork=None):
        p={"root":tr((x,y*sy,0),scale=(sx,sy,sx)),
           "shell":tr(scale=(w,h,w)),
           "eyes":tr(scale=(1,eye,1)),
           "mouth":tr(scale=(1,gape,1)),
           "prize":tr((0,bob-.25,-1.5-.075*spin),(0,14+spin*1.6,spin)),
           "glint":tr((0,shine,0),scale=1+shine*.14)}
        if drop:
            off,dy,r=drop
            p["drop"]=tr((off,dy,0),scale=r)
        if fork:
            spread,lift,r=fork
            for s,k in [(-1,"bud_a"),(1,"bud_b")]:
                p[k]=tr((s*spread,lift,0),scale=r)
        return p

    yield clip("idle",88,[
        (0,pose()),(18,pose(.96,1.09,spin=24,bob=1,shine=.7)),
        (35,pose(1.04,.94,spin=-3)),(38,pose(1.04,.94,eye=.14)),
        (42,pose()),(63,pose(.99,1.04,spin=-14,bob=.8,shine=-.6)),(88,pose())],True)
    # During the grounded half of a hop cancel the horizontal world motion.
    stride=(24,16,12)[i]
    d=stride/8
    yield clip("walk",32,[(0,pose(x=d)),
        (4,pose(1.16,.72,x=0,spin=-9),"linear"),
        (8,pose(.91,1.12,x=-d,spin=-15),"linear"),
        (16,pose(.96,1.02,y=5,x=d,spin=12,bob=-1),"out"),
        (24,pose(.92,1.09,x=3*d,spin=18,bob=1),"in"),
        (28,pose(1.13,.81,x=2*d,spin=8),"linear"),(32,pose(x=d),"linear")],True,stride=stride)
    yield clip("hurt",23,[(0,pose()),(4,pose(1.14,.71,eye=.2,spin=25),"out"),
        (10,pose(.88,1.11,eye=.52,spin=-13)),(17,pose(1.05,.94,spin=4)),(23,pose())])
    yield clip("down",45,[(0,pose()),(8,pose(.94,1.09,eye=.3,spin=21)),
        (17,pose(1.19,.23,eye=.12,spin=-12),"in"),
        (24,pose(1.05,.43,eye=.09)),(45,pose(1.14,.09,eye=.08))])
    yield clip("spawn",38,[(0,pose(.09,.12,16)),(12,pose(.75,1.21,5)),
        (19,pose(1.18,.58,eye=.3,spin=20),"in"),
        (26,pose(.94,1.07,spin=-8)),(38,pose())])
    yield clip("rage",36,[(0,pose(1.07,.94,eye=.53,gape=1.36,spin=-19)),
        (8,pose(.95,1.12,eye=.7,gape=1.6,spin=9,bob=.7,shine=1)),
        (17,pose(1.05,.95,eye=.46,gape=1.45,spin=22)),
        (25,pose(.94,1.09,eye=.76,gape=1.75,spin=4,bob=.6,shine=-.4)),
        (36,pose(1.07,.94,eye=.53,gape=1.36,spin=-19))],True)
    yield clip("slam",56,[(0,pose()),(12,pose(1.16,.58,eye=.55,spin=-16)),
        (18,pose(.84,1.18,y=3,spin=-7)),(26,pose(.92,1.02,y=9,bob=-1),"out"),
        (30,pose(1.1,.86,y=8,bob=.6)),(36,pose(1.19,.3,eye=.13,spin=15),"in"),
        (42,pose(.91,1.13,spin=-8),"out"),(49,pose(1.06,.94)),(56,pose())],release=36)
    yield clip("spit",50,[(0,pose(drop=(0,0,0))),
        (14,pose(.97,1.11,gape=1.85,spin=8,drop=(0,0,.4))),
        (22,pose(1.08,1.01,eye=.71,gape=2,spin=-9,drop=(0,0,1.25))),
        (26,pose(.92,1.06,eye=.45,gape=1.4,drop=(2,1,1.1))),
        (32,pose(1.04,.93,drop=(18,2,.93)),"linear"),
        (36,pose(1.06,.95,drop=(22,4,0))),(50,pose(drop=(22,4,0)))],release=26)
    if i!=2:
        yield clip("split",52,[(0,pose(fork=(1,1,0))),
            (12,pose(.82,1.16,eye=.68,spin=16,fork=(1,1,0))),
            (24,pose(1.09,.98,eye=.35,spin=-16,fork=(7,7,.95))),
            (32,pose(.68,.86,eye=.12,fork=(9,10,1.21))),
            (37,pose(.08,.18,fork=(10,8,1.43))),
            (43,pose(0,0,fork=(11,0,1.45)),"in"),(52,pose(0,0,fork=(11,0,1.38)))],release=37)


if __name__=="__main__":
    for index,name in enumerate(NAMES):
        save(name, sculpture(index), "Translucent shell over a floating prize.", list(clips(index)))
