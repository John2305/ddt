"""Twin swinging doors and a lock shaped like the last letter."""
from math import cos, sin, tau

from forms import COORD
from timepieces import Rig, SIDES
from forest import pose, size, rise, bend


def arch(a):
    x,y,z=COORD
    f=a.form("arch",0,40,0)
    f.orb("m",(0,33,0),(12,4.65,6.5),2.4)
    f.orb("e",(0,32,4),(11.7,4,3.2))
    f.line("y",(-6,35,4),(6,35,4),1.8)
    f.ring("z",(0,39,0),3.65,1.62)
    f.ring("y",(0,39,1),3.65,1.19)
    f.orb("H",(0,35,0),(4,2.25,3.9))
    f.orb("y",(0,32,7),(2.1,3,2.3))
    f.orb("W",(0,32,8.6),1.5)
    for side,n in SIDES:
        def path(pts,z=0):
            return [(side*x,y,z) for x,y in pts]
        rail=[(1,33),(10,32),(18,27),(21,19),(20,11),(17,5),(19,3)]
        f.path("e",path(rail),[4.2,4.56,4.85,4.48,4.4,3.74,3.0])
        f.path("i",path(rail,1.9),[3.69]*6+[2.94])
        f.path("m",path(rail,3.3),2.46)
        f.path("L",path(rail[1:-1],5.1),1.16)
        f.path("H",path(rail,-3.2),1.33)
        f.line("e",(side*20,18,-3),(side*18,18,8),2.38)
        f.path("m",path([(9,32),(15,35),(18,39)]),[3.3,2.36,1.03])
        f.line("y",(side*15.21,35,0),(side*18.2,39.1,0),2.1,1.1)
        f.line("n",(side*16.6,21,-3),(side*16,4,-4),1.47)
        f.orb("l",(side*8,30,5),(6.7,4.32,2.63))
        f.line("H",(side*3,31,6),(side*13.6,35,4),1.37,1.77)
        eye=a.form("eye_"+n,side*8,30,7,"arch")
        eye.orb("X",(side*8,30,7.31),(4.2,2.83,1.7))
        eye.mark("r",y>30+.48*(x*side-6),paint=True)
        eye.orb("j",(side*7,29.84,8.89),(1.44,2.1,1.02))
        eye.orb("w",(side*7-1,30.25,9.28),.97)
        brow=a.form("blaze_"+n,side*8,31,7,"arch",True)
        brow.path("Y",[(side*3,30.73,9),(side*12,33,8),(side*16,36,7)],
                  [1.65,2.16,1.05])
        foot=a.form("foot_"+n,side*19,4,0,"arch")
        foot.line("m",(side*13,3.1,0),(side*28,3.1,0),3.1)
        foot.mark("n",y<1.6,paint=True)
        foot.line("y",(side*13,3.33,2.1),(side*28,3.33,2.1),1.4)
        foot.orb("H",(side*29.4,3,0),(2.5,3,3.16),3.5)
        foot.orb("y",(side*29.4,5.5,0),(2.6,1.44,3.72))
        foot.line("i",(side*25,4,0),(side*28,8,0),1.85,1.26)
        foot.orb("y",(side*14,3,0),(1.69,2.92,3.32),3)
        door=a.form("gate_"+n,side*17,14,8,"arch")
        door.line("e",(side*16.5,4,8),(side*16.5,22,8),2)
        for h in (6,20):
            door.orb("L",(side*16.5,h,8),(2.56,1.79,2.38),3)
        door.path("f",[(side*17,21,8),(side*12,23.7,9),(side*1,25,10)],1.41)
        door.line("i",(side*16,4,8),(side*1.1,4,10),1.72)
        door.line("J",(side*11.2,5,9),(side*11.2,23,9),1.36)
        door.line("T",(side*6.45,4,10),(side*6.45,24.5,10),1.27)
        door.line("L",(side*6.4,6,10),(side*6.4,8,10),1.56)
        door.orb("y",(side*1.7,24.1,10),2.14)
        seal=a.form("pin_"+n,side*23,17,3,"arch",True)
        seal.path("K",[(side*20,22,5),(side*23,17,7),(side*21,9,5)],1.8)
        seal.orb("S",(side*23,17,7.9),(2,3.17,1.75),1.21)
        seal.line("K",(side*23,17,6),(side*30,17,4),1.57)
        seal.line("K",(side*29,14,4),(side*29,20,4),1.35)
    # The captive pendant is smaller than the one worn by its rescuer.
    gem=a.form("prize",0,22,0,"arch")
    gem.ring("y",(0,21.4,0),2,1)
    gem.path("L",[(0,20,0),(3,16,0),(0,11,0),(-3,16,0),(0,20,0)],1.19)
    gem.orb("K",(0,16,1),(3.05,4,1.8),1.16)
    gem.orb("W",(-.65,17,2.2),1.14)
    gem.line("y",(0,11,0),(0,9.5,0),1.05)
    for s,_ in SIDES:
        gem.line("0",(s*2.4,16,-1),(s*6,19,-1),1.77,1.05)
        gem.line("w",(s*2.3,15,-1),(s*5.3,15.4,-1),1.43,1.05)
    for i in range(4):
        p=a.form("link_"+str(i),0,4,0,None,True)
        p.ring("L" if i%2 else "T",(0,4,0),2.4,1.16)


def blink(c,t):
    for i,h in [(t-4,1),(t,.1),(t+4,1)]:
        c.key(i,eye_l=size((1,h,1)),eye_r=size((1,h,1)))


def gaze(c,t,squint):
    for s,n in SIDES:
        c.key(t,**{"eye_"+n:pose((0,0,s*squint),(0,-.02*squint,0))})


def spread(c,t,angle):
    c.key(t,gate_l=bend(0,-angle),gate_r=bend(0,angle))


def flash(c,t,r):
    c.key(t,blaze_l=size(r),blaze_r=size(r))


def play(a):
    for label,d in [("idle",120),("walk",48),("rage",64),("bound",72),("open",80)]:
        c=a.clip(label,d,True)
        for j in range(9):
            t=j*d//8
            q=j/8*tau
            b=sin(q)
            u=1-cos(q*2)
            if label=="walk":
                c.key(t,arch=pose((0,b*5,b*3.4),(0,5.6+.64*u,0)))
                for s,n in SIDES:
                    c.key(t,**{"foot_"+n:bend(0,0,s*15+13*b)})
            elif label=="rage":
                flash(c,t,1+b*.17)
                c.key(t,arch=pose((0,4*b,0),(0,.47*u,0)))
                gaze(c,t,9+5*b)
                spread(c,t,6*u)
            elif label=="bound":
                c.key(t,prize=pose(p=(0,3,0),s=.71),arch=rise(.22*u))
                spread(c,t,1.25*u)
                continue
            elif label=="open":
                spread(c,t,107+5*b)
                flash(c,t,1+.1*b)
                c.key(t,prize=pose(p=(0,5,0),s=.76))
                continue
            else:
                c.key(t,arch=pose((0,1.99*b,0),(0,.38*(1-cos(q)),0)))
            c.key(t,prize=bend(0,5*cos(q),15*b))
        blink(c,d//2+3)
    c=a.clip("spawn",60)
    c.key(0,arch=pose((0,-45,-9),(0,19,0),.08))
    c.key(20,"out",arch=pose((0,18,3),(0,9,0),1.03))
    c.key(32,"in",arch=pose(p=(0,-6,0),s=(1.09,.85,1)))
    spread(c,32,42)
    c.key(43,arch=rise(2))
    c.key(43,prize=bend(0,0,-21))
    c=a.clip("hurt",24)
    c.key(5,"out",arch=pose((9,-7,4),(0,4,-3),(.96,1.03,.9)),prize=bend(0,0,27))
    c.key(11,arch=pose((0,3,-2),(0,2,0)),prize=bend(0,0,-21))
    blink(c,6)
    c=a.clip("cage_shift",36,release=18)
    for t,x,y,k in [(8,-3,3,1),(16,1,7,.09),(20,0,7,.09),(28,1,4,1.06)]:
        c.key(t,arch=pose((0,13*x,4*x),(x,y,0),(k,1,k)))
    c=a.clip("cage_lock",32,release=12)
    c.key(6,arch=rise(5))
    c.key(12,"in",arch=rise(),pin_l=size(1.24),pin_r=size(1.24))
    c.key(18,pin_l=size(1),pin_r=size(1),prize=size(1.25))
    c.key(26,pin_l=size(1),pin_r=size(1))
    blink(c,15)
    c=a.clip("cage_drop",56,release=32)
    c.key(10,arch=pose((0,-13,4),(0,5,0),(.94,1.09,1)))
    c.key(21,arch=rise(18),foot_l=bend(0,0,-27),foot_r=bend(0,0,27))
    gaze(c,21,21)
    spread(c,16,55)
    spread(c,26,50)
    spread(c,32,0)
    c.key(32,"in",arch=pose(p=(0,-7,0),s=(1.11,.825,1.12)),
          foot_l=bend(),foot_r=bend(),prize=rise(3))
    c.key(37,"out",arch=rise(3))
    c.key(46,arch=rise(0))
    blink(c,34)
    c=a.clip("cage_swing",80,release=40)
    for i,r in enumerate([0,-13,-29,-37,-26,0,26,37,29,13,0]):
        t=i*8
        c.key(t,"linear",arch=bend(0,r*.32,r),prize=bend(0,0,-r*1.36))
    flash(c,24,1)
    flash(c,40,1.28)
    flash(c,55,1)
    c=a.clip("cage_open",72,release=32)
    c.key(13,arch=pose((0,0,0),(0,-4,0),(1.06,.9,1)),prize=size(1.23))
    c.key(29,"out",arch=rise(3),prize=pose(p=(0,5,0),s=.76))
    for t,d in [(15,3),(31,117),(38,100),(46,107),(72,107)]:
        spread(c,t,d)
    flash(c,32,1.5)
    flash(c,45,1)
    flash(c,72,1)
    c.key(72,prize=pose(p=(0,5,0),s=.76))
    c=a.clip("down",70,release=24)
    spread(c,0,107)
    spread(c,16,122)
    flash(c,0,1)
    flash(c,17,0)
    c.key(0,prize=pose(p=(0,5,0),s=.76))
    c.key(13,arch=pose((0,8,-5),(0,3,0)),prize=pose(p=(0,3,0),s=1.3))
    c.key(23,prize=pose(p=(0,-3,0),s=1.16))
    c.key(24,"step",prize=size(0),arch=rise(0))
    for s,n in SIDES:
        for t,k in [(24,0),(34,.4),(47,1),(55,.92),(70,1)]:
            c.key(t,**{"gate_"+n:pose((0,92*s,90*s*k),(s*7*k,-12*k,3*k),1 if t<55 else 0),
                       "foot_"+n:pose((0,0,-s*56*k),(s*10*k,3*sin(k*3.14),0),1 if t<55 else 0)})
    c.key(37,arch=pose((0,0,6),(0,2,0)))
    c.key(47,arch=pose((0,0,0),(0,-34.4,0),(1,.14,1)))
    c.key(64,arch=pose(p=(0,-40,0),s=0))
    for i in range(4):
        s=(-1)**i
        u=i//2
        name="link_"+str(i)
        for t,q in [(22,0),(26,.09),(33,.27),(43,.56),(55,.9),(61,1)]:
            c.key(t,"linear",**{name:pose((0,200*q,s*450*q),
                  (s*(6+(23-8*u)*q),12*(1-q)+(14+6*u)*4*q*(1-q),9),
                  0 if t in (22,61) else 1)})


if __name__=="__main__":
    cage=Rig("eclipse",2)
    arch(cage)
    play(cage)
    cage.save()
