"""Orchard hazards. The wall advances right. Launches are relative to the fruit."""
from forms import COORD
from forest import pose, rise, bend, size
from timepieces import Rig, SIDES


def fruit(up):
    a=Rig("fruit_up" if up else "fruit_down",.86)
    x,y,z=COORD
    f=a.form("fruit",0,0,0)
    f.orb("C" if up else "H",(0,12,0),(12.5,12,11.7),2.2)
    f.mark("B" if up else "c",y<7-.23*x,paint=True)
    f.mark("Q" if up else "d",y>17+.28*x+.055*(z-3)**2,paint=True)
    f.orb("v",(-6,20,7),(2.5,1.45,1.35))
    for s,_ in SIDES:
        f.orb("t",(s*8.4,9,8),(2.5,1.51,1.4))
    leaf=a.form("leaf",0,22,0,"fruit")
    leaf.line("E",(0,21,0),(3,29,0),1.65)
    leaf.path("B" if up else "C",[(2,26,0),(-4,27,2),(-10,24,2)],[1.6,3.6,1.16])
    leaf.line("A",(1,26,3),(-6,26,5),1.02)
    face=a.form("face",0,12,11,"fruit")
    eyes=a.form("eyes",0,13.4,11,"face")
    streak=a.form("streak",0,0 if up else 24,0,"fruit",True)
    bite=a.form("bite",0,12,11,"fruit",True)
    bite.orb("r",(0,8.9,11),(5.6,3.4,2.1))
    for s,_ in SIDES:
        eyes.orb("j",(s*5.4,13.4,10.8),(2.05,2.83,1.68))
        eyes.orb("w",(s*5.4-.65,14.5,12.1),1.16)
        for j,r in enumerate((1.68,1.2)):
            offset=3+j*5
            streak.orb("Q" if up else "d",(s*(6+j),-offset if up else 24+offset,-1),r)
        face.line("D",(0,8.7,11.6),(s*1.94,10,11.8),1.13)
        bite.line("j",(s*2.5,13.7,11.6),(s*8,17.2,9),2.2)
        bite.line("X",(s*3.5,13.55,13.2),(s*7,15.8,11),1.25)
        bite.line("S",(s*3.2,10.5,12.1),(s*2.6,8.2,12.6),1.41,.92)
    for loop,d in [("idle",88),("walk",40)]:
        m=a.clip(loop,d,True)
        for i,k in enumerate((0,1,0,-1,0)):
            t=d*i//4
            m.key(t,fruit=pose((0,4*k,0),s=(1-k*.018,1+.026*k,1)),
                  leaf=bend(8*k,3*k,16*k))
            if loop=="walk":
                m.key(t,root=rise(1.25*abs(k)))
        m.key(d//2-4,eyes=size(1))
        m.key(d//2,eyes=size((1,.13,1)))
        m.key(d//2+4,eyes=size(1))
    m=a.clip("rise" if up else "drop",48,release=19)
    m.key(10,leaf=bend(-8,0,24),fruit=size((1.05,.96,1)))
    m.key(13,face=size(1),bite=size(0))
    m.key(15,face=size(0),bite=size(1))
    m.key(16,fruit=size((1.18,.78,1)),leaf=bend(-14,0,-38))
    m.key(19,"out",fruit=size((.92,1.13,1)),leaf=bend(12,0,36))
    # A short impulse only. The world actor owns the rest of the vertical path.
    m.key(18,streak=size(0))
    m.key(19,"out",root=rise())
    m.key(22,streak=size(1))
    m.key(25,"linear",root=rise(6 if up else -6))
    m.key(29,streak=size(0))
    m.key(30,"in",root=rise(),fruit=size((1.17,.68,1)),leaf=bend(31,0,-23))
    m.key(34,face=size(0),bite=size(1))
    m.key(36,face=size(1),bite=size(0))
    m.key(38,fruit=size((.96,1.07,1)))
    m=a.clip("hurt",23)
    m.key(4,"out",fruit=size((1.2,.76,1)),leaf=bend(12,0,-34),eyes=size((1,.16,1)))
    m.key(10,fruit=size((.93,1.12,1)),leaf=bend(-11,0,27))
    m.key(16,fruit=size((1.03,.96,1)),eyes=size(1))
    m=a.clip("down",32)
    m.key(6,face=size((1,.1,1)),leaf=bend(12,0,37),fruit=size((.8,1.28,1)))
    m.key(13,"in",fruit=size((1.32,.26,1)),leaf=bend(-31,0,-37))
    m.key(19,fruit=size((1.18,.42,1)))
    m.key(32,fruit=size((.12,.04,.1)))
    a.save()


def spikes():
    a=Rig("spike",1.)
    base=a.form("base",0,0,0)
    base.orb("7",(0,2,0),(14,2,5),6)
    base.orb("e",(0,3,0),(12,1.8,3),5)
    for s in (-1,1):
        base.orb("L",(s*10,2,5),1.46)
    for x,name in [(-8,"left"),(0,"middle"),(8,"right")]:
        p=a.form(name,x,3,0,"base")
        h=23 if not x else 18
        p.line("i",(x,6,0),(x+1,h,0),3.99,1.03)
        p.line("T",(x-1,6,1),(x+.4,h-1,1),3,1)
        p.line("w",(x-2,7,3),(x+.3,h-1,1),1.3,1)
        p.orb("7",(x,5,0),(4,1.5,4))
    def pins(m,t,h,e="smooth"):
        pose=size((1,h,1))
        m.key(t,e,left=pose,middle=pose,right=pose)
    m=a.clip("buried",24,True)
    pins(m,0,.03)
    m.key(0,base=size((1,.12,1)))
    for n,d in [("idle",60),("walk",24)]:
        m=a.clip(n,d,True)
        for i,k in enumerate(["left","middle","right"]):
            m.key(i*d//6,**{k:size(1)})
            m.key((i+1)*d//6,**{k:size((1,.88,1))})
            m.key((i+2)*d//6,**{k:size(1)})
    m=a.clip("stab",35,release=12)
    m.key(0,base=size((1,.12,1)))
    m.key(7,base=size(1))
    pins(m,0,.03)
    pins(m,8,.09)
    pins(m,12,1.21,"out")
    pins(m,18,.91)
    pins(m,25,1.04)
    m=a.clip("hurt",18)
    pins(m,5,.56)
    m.key(5,left=bend(0,0,16),right=bend(0,0,-16))
    pins(m,11,1.07)
    m=a.clip("down",26)
    pins(m,6,1.1)
    pins(m,15,.03,"in")
    m.key(15,base=size(1))
    m.key(26,base=size((1,.04,1)))
    a.save()


def wall():
    a=Rig("thorn_wall",3.2)
    f=a.form("vine",0,0,0)
    f.path("A",[(0,3,0),(-3,16,0),(1,24,0),(-3,38,0),(0,46,0)],3.33)
    f.path("g",[(-4,2,0),(0,8,2),(-5,19,1),(1,34,3),(-4,42,2),(-2,49,1)],2.1)
    f.orb("U",(-2,3,0),(7,3,5))
    for i in range(5):
        y=6+i*9
        f.path("N",[(-2,y-3,0),(1,y,1),(1,y+2,0)],2.83)
        f.line("B",(-3,y,2),(-9,y+4,2),2.66,1.14)
        p=a.form("barb_"+str(i),1,y,1,"vine")
        p.line("N",(2,y,1),(13,y+3,1),3.97,1.1)
        p.line("O",(6,y,3),(13,y+3,1),2.1,1.04)
    for n,d in [("idle",80),("walk",30),("advance",42),("hurt",20),("down",42)]:
        m=a.clip(n,d,n in ("idle","walk"),15 if n=="advance" else None)
        for i in range(5):
            label="barb_"+str(i)
            if n in ("idle","walk"):
                sign=(-1)**i
                m.key(d//4,**{label:bend(0,0,sign*12)})
                m.key(3*d//4,**{label:bend(0,0,-sign*13)})
            elif n=="advance":
                m.key(8,**{label:bend(0,0,24)})
                m.key(15,"out",**{label:pose(r=(0,0,-11),s=(1.31,1,1))})
                m.key(31,**{label:bend(0,0,-8)})
            else:
                m.key(5,**{label:bend(0,0,36)})
                m.key(16,**{label:bend(0,0,-19)})
        if n=="advance":
            m.key(8,vine=bend(0,0,6))
            m.key(15,"out",vine=bend(0,0,-9))
            m.key(32,vine=bend(0,0,-5))
        if n=="hurt":
            m.key(5,vine=bend(0,0,8))
        if n=="down":
            m.key(12,vine=size((1.1,.42,1)))
            m.key(19,vine=size((1,.58,1)))
            m.key(42,vine=size((.7,.03,.6)))
    a.save()


if __name__=="__main__":
    fruit(False)
    fruit(True)
    spikes()
    wall()
