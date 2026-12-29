"""The night watch. Front-facing escapement and living pulse meter."""
import math

import numpy as np

from forms import Form, COORD, save
from forest import Motion, bend, pose, rise, size

SIDES=((-1,"l"),(1,"r"))


class Rig:
    def __init__(self,name,scale):
        self.scale=scale
        self.name=name
        self.parts={}
        self.model=self
        self.actions=[]

    def form(self,n,x,y,z,parent=None,hide=False):
        self.parts[n]=p=Form(n,(x,y,z),parent,hide)
        return p

    def clip(self,name,d,loop=False,release=None):
        c=Motion(name,d,loop,None,release)
        self.actions.append(c)
        return c

    def save(self):
        save(self.name,list(self.parts.values()),"Face +Z, use the root scale.",
             ["\n".join(c.encode(self)) for c in self.actions])


def gear(g,x,y,z,r=6):
    u,v,w=[k-p for k,p in zip(COORD,(x,y,z))]
    radius=np.hypot(u,v)
    teeth=np.cos(8*np.arctan2(u,v))>.1
    g.mark("y",(abs(w)<2)&(radius>=2.12)&((radius<r-1.3)|((radius<r+1)&teeth)))
    g.mark("H",(w<.1)|(radius<3.1),paint=True)
    g.orb("e",(x,y,z-1.5),(2.8,2.8,1.3))


def clock():
    a=Rig("clock",1.57)
    f=a.form("case",0,27,0)
    x,y,z=COORD
    r=np.hypot(x,y-27)
    f.mark("E",(r<15)&(abs(z)<5))
    f.ring("z",(0,27,-4),14,2).ring("H",(0,27,4),14,2.05)
    f.mark("v",(r<13.1)&(z>=4)&(z<6))
    f.ring("y",(0,27,6),13.5,1.05)
    for i in range(12):
        t=i*math.pi/6
        def tick(d):
            return (math.cos(t)*d,27+math.sin(t)*d,6)
        f.line("E",tick(9.6 if i%3==0 else 10.75),tick(11.6),1.03)
    for i,s in SIDES:
        f.orb("j",(i*4.5,23,6.5),(2.03,2.5,1.75))
        f.orb("w",(i*4.5-.45,24,8),1)
        f.line("H",(i*7,37,0),(i*11,40,0),1.9)
        cap=a.form("bell_"+s,i*11,41,0,"case")
        cap.orb("y",(i*11,41,0),(6,3.7,5))
        cap.orb("x",(i*11,39,0),(6.5,1.48,5.4),3)
        cap.orb("L",(i*11,44,0),1.5)
        gear(a.form("wheel_"+s,i*13,14,2,"case"),i*13,14,2)
        ring=a.form("alarm_"+s,i*10,41,0,"case",True)
        ring.path("X",[(i*13,48,0),(i*18,46,0),(i*20,42,0)],1.25)
        ring.path("Y",[(i*16,51,0),(i*21,48,0),(i*24,43,0)],1.37)
        f.line("E",(i*7,19,-2),(i*13,14,-2),2.7)
    f.line("z",(0,27,4),(0,27,10),1.71)
    f.orb("y",(0,27,10),2.2)
    f.orb("X",(0,27,12),1.3)
    f.orb("H",(0,13,6),2.7)
    a.form("hour",0,27,8,"case").line("e",(0,27,8),(-6,32,8),1.42)
    a.form("minute",0,27,9,"case").line("e",(0,25,9),(0,37,9),1.17).orb("J",(0,36,9),1.59)
    swing=a.form("weight",0,13,5,"case")
    swing.line("z",(0,13,5),(0,5,5),1.55).orb("y",(0,5,5),(4.9,4.85,2.8))
    swing.orb("L",(0,5,7),3).orb("W",(0,5,9),1.6)
    f.orb("H",(0,39,-1),3)
    f.ring("H",(0,27,-6),9,1.7)
    f.line("z",(0,27,-4),(0,27,-11),2.25)
    f.ring("y",(-2.5,27,-11),2.3,1.2)
    f.ring("y",(2.5,27,-11),2.3,1.2)
    a.form("hammer",0,40,0,"case").line("z",(0,40,0),(0,45,0),1.3).orb("e",(0,45,0),(3,2,2))
    for i in range(3):
        gear(a.form("rain_"+str(i),0,27,12,"case",True),0,27,12)
    for label,d,energy in [("idle",96,1),("walk",64,1.3),("rage",56,1.6)]:
        c=a.clip(label,d,True)
        for t,k in enumerate([0,1,0,-1,0]):
            c.key(t*d//4,case=pose((0,k*4,-k*energy),(0,abs(k)*energy,0)),
                  weight=bend(0,0,32*k*energy),hammer=bend(0,0,-22*k*energy))
            for i,s in SIDES:
                c.key(t*d//4,"linear",**{"wheel_"+s:bend(0,0,i*90*t)})
                if energy>1.4:
                    c.key(t*d//4,**{"bell_"+s:rise(2*abs(k))})
        c.key(d,"linear",minute=bend(0,0,-360))
        c.key(d//2,hour=bend(0,0,-17))
    c=a.clip("dial",12)
    c.key(12,"linear",minute=bend(0,0,-360),hour=bend(0,0,-30))
    c=a.clip("pendulum",60,release=32)
    for t,roll,lift,stretch in [(10,64,2,1),(24,110,4,1.22),(32,-8,5,1.38),
                                (40,-95,3,1.1),(54,18,1,1)]:
        c.key(t,case=pose((0,0,roll*.09),(0,lift,0)),
              weight=pose((0,0,roll),s=(stretch,stretch,1)))
    c=a.clip("gears",76,release=36)
    c.key(18,case=rise(3))
    c.key(36,case=rise(.08))
    for i in range(3):
        k="rain_"+str(i)
        dx=(i-1)*24
        for t,h,s,xoff in [(9,4,0,0),(25,19,.94,dx*.8),(36,23,1.27,dx),(51,-18,1.3,dx),(55,-26,0,dx)]:
            c.key(t,"linear",**{k:pose((0,0,12*t),(xoff,h,0),s)})
    c=a.clip("strike",56,release=24)
    for t,q in [(13,0),(20,.55),(24,.99),(29,.73),(34,1),(39,.75),(43,.94),(50,0)]:
        c.key(t,alarm_l=size(q),alarm_r=size(q))
    c.key(18,case=rise(4),hammer=bend(0,0,42),minute=bend(0,0,-333))
    for t,k in [(24,1),(29,-1),(34,1),(39,-1),(45,.4)]:
        c.key(t,hammer=bend(0,0,-63*k),bell_l=bend(0,0,19*k),bell_r=bend(0,0,-19*k),
              case=pose((0,0,6*k),(0,2,0)),minute=bend(0,0,-360))
    c.key(56,minute=bend(0,0,-360))
    common(a,"case")
    a.save()


def common(a,p):
    c=a.clip("hurt",24)
    c.key(4,"out",**{p:pose((12,-22,-17),(0,3,-2),(.87,1.08,1))})
    c.key(12,**{p:bend(-5,6,7)})
    c=a.clip("spawn",54)
    c.key(0,**{p:pose((0,-300,0),(0,-19,0),.01)})
    c.key(30,"out",**{p:pose((0,17,0),(0,4,0),1.06)})
    c.key(42,**{p:bend(0,-8,0)})
    c=a.clip("down",54)
    c.key(13,**{p:pose((0,-12,17),(0,5,0))})
    drop=4 if p=="core" else 0
    c.key(27,**{p:pose((-27,0,-32),(0,-11+drop,0),(.89,.47,1.05))})
    c.key(34,**{p:pose((-21,0,-19),(0,-9+drop,0),(.85,.61,.9))})
    c.key(54,**{p:pose((-26,0,-61),(0,-22+drop,0),.09)})


def heart():
    a=Rig("heart",1.6)
    f=a.form("core",0,20,0)
    x,y,z=COORD
    u,v,w=x/17,(y-18)/16,z/11
    mask=(u*u+v*v+w*w-1)**3 < (u*u+.1*w*w)*v**3
    f.mark("M",mask)
    f.mark("r",(y<14+.18*x)|(z<-2),paint=True)
    f.mark("t",((x+10)**2/18+(y-31)**2/12<1)&(z>5),paint=True)
    line=[(-19,20,5),(-12,20,10),(-8,20,12),(-4,27,12),(2,12,12),
          (7,20,12),(12,20,10),(19,20,5)]
    f.path("r",line,2.35).path("W",[(x,y,z+1.83) for x,y,z in line],1.64)
    for i,s in SIDES:
        f.line("j",(i*12,30,9),(i*6,27,10),2.3)
        f.line("X",(i*11,29,11),(i*7,27,12),1.24)
        arm=a.form("guard_"+s,i*4,6,1,"core")
        arm.path("H",[(i*3,5,1),(i*13,11,4),(i*19,19,3),(i*19,25,0)],[2,2.8,1.8,1])
        arm.path("y",[(i*5,5,3),(i*13,11,6),(i*18,19,5)],1.45)
        arm.orb("L",(i*18,20,5),2.35).orb("X",(i*18,20,7),1.55)
        shell=a.form("shield_"+s,i*17,20,1,"core",True)
        shell.orb("J",(i*9,20,13),(9.8,15,4.2),3)
        shell.orb("I",(i*9,20,14),(8.6,13,4.55),3)
        shell.path("S",[(i*14,28,18),(i*9,30,18),(i*4,28,18)],1.3)
        shell.path("e",[(i*8,14,18),(i*4,10,18),(0,9,18)],1.25)
    # The dark track and left-anchored light move with the same joint.
    f.orb("e",(0,44,0),(17,2.45,2),5)
    a.form("available",-15,44,2,"core").orb("X",(0,44,2),(15,1.4,1.4),6)
    a.form("wave",0,20,13,"core",True).ring("O",(0,20,13),15,1.4)
    for j in range(12):
        p=a.form("thorn_"+str(j),0,20,0,"core",True)
        p.line("N",(0,26,0),(0,17,0),1.5,1.2)
        p.line("O",(0,20,0),(0,9,0),3.58,1)
        p.line("W",(0,18,2),(0,11,1),1.32,.89)
        p.orb("L",(0,26,0),1.55)
    for label,d,force in [("idle",72,1),("walk",56,.8),("rage",36,1.38)]:
        c=a.clip(label,d,True)
        for frac,b in [(0,0),(.11,-.57),(.19,1),(.31,-.27),(.4,.63),(.63,0),(1,0)]:
            j=math.sin(frac*math.tau)
            c.key(round(frac*d),core=pose((0,6*j,2*j),(0,j*1.2+1.75*b,0),1+.089*b*force),
                  guard_l=bend(0,0,8*b),guard_r=bend(0,0,-8*b))
        if label=="rage":
            c.key(8,wave=size(.08))
            c.key(18,wave=size(1.24))
            c.key(22,wave=size(1.48))
            c.key(23,wave=size(0))
    c=a.clip("limit",90)
    c.key(90,"linear",available=size((0,1,1)))
    c=a.clip("pulse",54,release=24)
    c.key(15,core=size(.7),guard_l=bend(0,0,-27),guard_r=bend(0,0,27))
    c.key(18,wave=size(.2))
    c.key(24,core=pose(p=(0,4,0),s=1.18),wave=size(1.23),
          guard_l=bend(0,0,18),guard_r=bend(0,0,-18))
    c.key(30,wave=size(1.62))
    c.key(31,wave=size(0))
    c.key(36,core=size(.84))
    c=a.clip("spikes",78,release=31)
    c.key(23,core=pose(p=(0,3,0),s=.74))
    c.key(35,core=pose(p=(0,2,0),s=1.07))
    for j in range(12):
        dx=(j%6-2.5)*8
        delay=j//6*9
        k="thorn_"+str(j)
        for t,y,q in [(5,1,0),(22,17,1),(31,19,1),(43,-13,1),(48,-15,0)]:
            c.key(t+delay,**{k:pose((0,0,-dx*.32 if t<31 else 0),
                                    (dx+j//6*3-1,y,14-j//6*22),q)})
    c=a.clip("shield",64,release=27)
    c.key(15,guard_l=bend(0,0,22),guard_r=bend(0,0,-22))
    for t,d,s in [(5,3,0),(20,10,.75),(27,0,1.08),(33,0,1),(50,0,1),(61,14,0)]:
        c.key(t,shield_l=pose(p=(-d,0,0),s=s),shield_r=pose(p=(d,0,0),s=s))
    common(a,"core")
    a.save()


if __name__=='__main__':
    clock()
    heart()
