"""The furnace guardian. Scale is applied once, to the root of each performance."""
import numpy as np

from forms import Form, save, COORD
from forest import Motion, bend, pose, size, rise, gait, SIDES

x,y,z=COORD


class Guardian:
    scale=2.31

    def __init__(self):
        self.parts={}
        self.moves=[]

    def part(self,*args):
        p=Form(*args)
        self.parts[p.name]=p
        return p

    def clip(self,name,length,repeat=False,stride=None,release=None):
        c=Motion(name,length,repeat,stride,release)
        self.moves.append(c)
        return c

    def export(self):
        self.model=self
        save("drake",self.parts.values(),"Crowned guardian of the two springs. Faces +z.",
             ["\n".join(c.encode(self)) for c in self.moves])


def sculpt():
    g=Guardian()
    rib=g.part("torso",(0,8,-4))
    rib.orb("a",(0,13,-3),(11,12.25,13.5),2.3)
    # Overlapping rows are sculpted in relief, including their recessed borders.
    for i,(b,a) in enumerate([(10,5),(15,5),(20,4),(24,3)]):
        for j in range(-a,a+1):
            angle=j*.49+(i%2)*.24
            d=(1-abs((b-13)/12.7)**2.3)**(1/2.3)
            u,v=10.5*d*np.sin(angle),-3-13*d*np.cos(angle)
            rib.orb("a",(u,b-.6,v),(3.6,4,3.7))
            rib.orb("bc"[(j+i)%2],(u,b+.8,v),(3.6,3.2,3.7))
    for i in range(4):
        rib.orb("d",(0,6+i*4,5+(2,5,5.6,4.6)[i]),(8.5,3.7,3.5),2.3)
        rib.orb("G",(0,7+i*4,5+(2,5,5.6,4.6)[i]),(8.7,3.1,3.5),2.3)
    # The first heat spot spreads out under the plates, followed by a yellow core.
    heat=g.part("heat",(0,13,14),"torso",True)
    for i,d in enumerate([7.7,10.8,11.55,10.18]):
        heat.orb("V",(0,6+i*4,d),(9.45,3.75,3.9),2.35)
    heat.mark("Z",(abs(y-13)<6)&(abs(x)<7),paint=True)
    heat.mark("H",(abs(y-9)<1)|(abs(y-17)<1),paint=True)
    hot=g.part("core",(0,13,15),"torso",True)
    hot.orb("Y",(0,12.5,13),(7.2,5,3.35))
    hot.orb("X",(0,13,14.7),(4.5,2.55,1.75))
    hot.mark("H",(y<10)|(y>16),paint=True)
    tail=g.part("tail",(0,10,-10),"torso")
    tail.path("b",[(0,10,-10),(-2,7,-17),(-4,6,-22),(-6,8,-27),(-6,12,-29)],(6,5,3.7,2.4,1.3))
    for i in range(4):
        tail.line("H",(-i*2,11-i*.6,-15-i*3),(-i*2,15-i*.6,-18-i*3),2.3,1.1)
    tail.orb("y",(-6,12,-29),(2.4,3.1,2.1))
    neck=g.part("neck",(0,19,5),"torso")
    neck.path("b",[(0,17,4),(0,23,8),(0,27,13)],(7.5,6.7,6.4))
    neck.line("d",(0,18,10),(0,23,16),4,3)
    head=g.part("head",(0,27,12),"neck")
    head.orb("b",(0,30,16),(9.6,8.4,8.3),2.4)
    head.orb("H",(0,25,23.5),(8.1,4.1,6.7),2.9)
    jaw=g.part("jaw",(0,23,17),"head")
    jaw.orb("a",(0,21,22.5),(7.3,2.45,6.5),2.7)
    jaw.orb("r",(0,22,23),(6,1.75,5.7))
    tongue=g.part("tongue",(0,22,23),"jaw",True)
    tongue.path("M",[(0,22,23),(0,22,28),(0,20,31),(0,17,31)],(2.1,2.4,2.2,1.6))
    for s,n in SIDES:
        head.path("v",[(s*7,34,13),(s*11,37,9),(s*12,41,5)],(3.8,2.6,1.1))
        head.line("a",(s*6,31,15),(s*14,34,9),4,1.2)
        head.line("H",(s*6,28,15),(s*13,29,10),3.6,1.2)
        head.line("v",(s*5,24,27),(s*5,19,26),2,1.05)
        head.orb("D",(s*3.6,26.5,29),(1.45,1.4,1.6))
        eye=g.part("eye_"+n,(s*6,31,22),"head")
        eye.orb("j",(s*6,31,22),(2.35,3.35,2.35))
        eye.orb("w",(s*6-.6,32.5,23.5),1.22)
        head.line("j",(s*3,33,23),(s*9,36,20),1.48,1.8)
        head.line("H",(s*4,35,22),(s*9,37,18),1.55,1.8)
        hind=g.part("leg_"+n,(s*9,10,-6))
        hind.orb("a",(s*9,8,-6),(5.85,7.7,6.6))
        hind.orb("b",(s*10,9,-5.5),(5,6.3,6.1))
        hind.orb("H",(s*10,3,-2),(5.5,3,7),2.7)
        arm=g.part("arm_"+n,(s*8.5,18,5),"torso")
        arm.path("b",[(s*8,18,5),(s*11,13,5),(s*11,10,10)],(3.9,3.55,3.4))
        arm.orb("H",(s*11,10,11),(3.6,3.6,3.5))
        for j in range(-1,2):
            hind.line("v",(s*10+3*j,3,2),(s*10+3*j,1.2,6-abs(j)),1.65,1.05)
            arm.line("v",(s*11+j*2.4,10,13),(s*11+j*2.4,8,15-abs(j)),1.4,.98)
        wing=g.part("wing_"+n,(s*7,20,-6),"torso")
        # One curved sheet per wing, three arched bays between the radial spars.
        def wp(v,b):
            return (s*(8-.49*(v+6)+.08*(b-20)),b,v)
        a,b,c=wp(-6,20),wp(-11,34),wp(-14,36)
        tip=wp(-22,21)
        u=(z+6)/-16
        top=36-(z+14)**2*.17
        edge=19+3.6*abs(np.sin(np.pi*3*u))
        wing.mark("r",(u>=0)&(u<=1)&(y<=top)&(y>=edge)&(abs(x-wp(z,y)[0])<1.35))
        wing.mark("b",(y>edge+2)&(y<top-1.5),paint=True)
        wing.path("a",[a,b,c,wp(-19,32),tip],(3.1,2.6,2.6,2.1,1.25))
        wing.line("v",c,wp(-15,39),1.95,1.12)
        for v in (-11,-17,-22):
            wing.line("a",b,wp(v,19),2,1.6)
            wing.mark("H",(abs(z+11-(34-y)*(v+11)/15)<1.1)&(y>=20)&(y<34),paint=True)
    for j in range(3):
        head.orb("HyH"[j],(0,34.5+j*1.9,23-j*2),(3.5-j*.35,2,2))
    head.orb("n",(0,38,16),(5.6,2.3,5.6))
    head.orb("K",(0,39.5,16),(4.9,3.0,4.7))
    head.orb("S",(-1,41.5,16),(2.7,1.55,2.7))
    flame=g.part("flame",(0,20,24),"head",True)
    flame.path("Z",[(0,20,24),(0,20,34),(0,20,41),(0,21,46)],(1.85,3.65,4.4,1.2))
    flame.mark("X",abs(y-20)<2.1,paint=True)
    flame.line("Y",(0,20,33),(0,26,42),2.25,1.2)
    flame.line("Y",(0,20,34),(0,14,44),2.2,1.2)
    return g


def motion(g):
    def eyes(h):
        return {f"eye_{n}":size((1,h,1)) for _,n in SIDES}

    def flap(pitch,yaw,roll=0):
        return {f"wing_{n}":bend(pitch,-yaw*s,roll*s) for s,n in SIDES}

    def reach(angle,out=0):
        return {f"arm_{n}":bend(angle,s*out) for s,n in SIDES}

    c=g.clip("idle",128,True)
    c.key(28,torso=pose(p=(0,.35,0),s=(1,1.04,1.04)),neck=bend(-4,4),tail=bend(6,12),**flap(3,6))
    c.key(52,torso=rise(-.35),head=bend(4,-9,-5),jaw=bend(9),tail=bend(-4,1))
    c.key(62,**eyes(1))
    c.key(66,**eyes(.1))
    c.key(70,**eyes(1))
    c.key(78,torso=rise(.35),neck=bend(-3,-3),jaw=bend(),tail=bend(9,-11),**flap(-7,8))
    c.key(91,head=bend(-5,-4,4),**flap(9,-4))
    c.key(103,head=bend(2),tail=bend(1,-3),**flap(2,3))

    c=g.clip("walk",40,True,10)
    gait(c,[(s,"leg_"+n) for s,n in SIDES],10,2.4)
    for t,s in [(10,1),(30,-1)]:
        c.key(t-6,torso=rise(-.3),neck=bend(3),**flap(-3,-2))
        c.key(t,torso=pose((0,s*5,s*5),(0,.92,0)),neck=bend(-6,-s*4),
              arm_l=bend(s*18),arm_r=bend(-s*18),tail=bend(7,16*s),**flap(7,6))
        c.key(t+6,torso=rise(-.25),neck=bend(2))

    c=g.clip("wind",82,release=38)
    c.key(13,torso=rise(-.6),neck=bend(8),tail=bend(7),**flap(-15,12,-11))
    c.key(26,torso=rise(.7),head=bend(-8),jaw=bend(9),**flap(26,32,24),**reach(-21,18))
    c.key(32,neck=bend(-6),tail=bend(-6),**flap(42,26,36))
    c.key(38,"in",torso=bend(7),head=bend(2),jaw=bend(20),**flap(8,62,-29),**reach(9))
    c.key(44,"out",torso=bend(9),neck=bend(4),tail=bend(11),**flap(-14,77,-33))
    c.key(54,torso=rise(.5),neck=bend(-4),jaw=bend(7),**flap(23,28,17))
    c.key(61,"in",torso=bend(5),**flap(-9,64,-28))
    c.key(75,torso=bend(-2),**flap(5,-7,3))

    full=dict(torso=pose((-4,0,0),(0,.5,0),(1.1,1.06,1.14)),neck=bend(-12),
              head=bend(5),jaw=bend(4),heat=size(1),core=size(1),tail=bend(11),
              **reach(-26,26),**flap(7,14,8))
    c=g.clip("inhale",84,release=54)
    c.key(11,torso=pose((7,0,0),s=(1,.92,.95)),neck=bend(5),jaw=bend(9),**flap(-7,6,-9))
    c.key(19,heat=size(.05),core=size(0),**eyes(1))
    c.key(26,neck=bend(-18),head=bend(-8),jaw=bend(34),heat=size(.38),
          torso=pose((-2,0,0),s=(1.05,1,1)),**reach(-21,22),**eyes(.18))
    c.key(36,heat=size(.82),jaw=bend(23),core=size(.03),tail=bend(4),**flap(10,10,13))
    c.key(45,core=size(.68),**eyes(1))
    c.key(54,**full)
    c.key(68,**full)
    c.key(78,heat=size(.48),core=size(.04))

    c=g.clip("fire",78,release=25)
    c.key(0,**full)
    c.key(14,torso=pose((-8,0,0),(0,.8,0),(1.11,1.06,1.14)),head=bend(-7),
          jaw=bend(21),heat=size(1),core=size(1.18),tail=bend(7),**flap(1,17))
    c.key(21,flame=size(0),neck=bend(-3),**eyes(1))
    c.key(25,"in",torso=bend(6),neck=bend(10),head=bend(-5),jaw=bend(46),
          flame=size((1,1,.53)),heat=size(.98),core=size(.94),**reach(-17,20),**flap(-11,6))
    c.key(30,"out",torso=bend(3),neck=bend(8),head=bend(-7),jaw=bend(39),
          flame=size((1.13,1.2,1.16)),tail=bend(12),**eyes(.53))
    c.key(37,flame=size((1,1,.88)),head=bend(-6,-6),heat=size(.92),core=size(.58))
    c.key(44,flame=size((1.2,1.3,1.23)),head=bend(-4,7),jaw=bend(43),**flap(-3,9))
    c.key(51,flame=size((.89,.93,.91)),head=bend(-8),**eyes(1))
    c.key(56,flame=size(0),heat=size(.36),core=size(0),jaw=bend(29),neck=bend(9))
    c.key(65,heat=size(0),torso=bend(-3),jaw=bend(4),tail=bend(-3))

    tired=dict(torso=pose((10,0,0),(0,-.25,0),(1.04,.88,1)),neck=bend(32),
               head=bend(-24),jaw=bend(17),tail=bend(-14),tongue=size(.76),
               **reach(-36,14),**flap(-22,12,-11),**eyes(.18))
    c=g.clip("rest",96,release=40)
    c.key(13,neck=bend(-3),jaw=bend(24),**flap(5,2))
    c.key(29,"in",**tired)
    c.key(33,neck=bend(26),jaw=bend(11),tongue=size(.53))
    c.key(40,**tired)
    c.key(51,neck=bend(27),jaw=bend(27),tongue=size(.91),**flap(-19,8,-14))
    c.key(62,**tired)
    c.key(73,neck=bend(23),jaw=bend(8),tongue=size(0),**eyes(.34))
    c.key(88,torso=bend(-1),neck=bend(-6),**flap(7,4))

    c=g.clip("hurt",27)
    c.key(6,"out",torso=bend(-6,-8),head=bend(-13,-24,13),neck=bend(-7,4),
          jaw=bend(17),tail=bend(13),**flap(9,7,11),**eyes(.07))
    c.key(15,torso=bend(4,4),neck=bend(6),head=bend(3,7,-4),jaw=bend(4),**eyes(1))

    c=g.clip("down",75)
    c.key(12,torso=bend(-8),jaw=bend(31),head=bend(-16),tail=bend(8),**flap(14,19),**eyes(.05))
    c.key(35,"in",**tired)
    c.key(42,neck=bend(30),tail=bend(-9))
    c.key(50,**tired)
    c.key(56,root=size(1))
    c.key(75,"in",root=size(0))

    c=g.clip("spawn",83)
    c.key(0,root=pose(p=(0,72,0),s=.01),neck=bend(8),tail=bend(-5),**flap(-18,37,-23))
    c.key(23,root=pose(p=(0,17,0),s=.91),neck=bend(6),**flap(19,31,7))
    c.key(34,"in",root=pose(p=(0,0,0),s=1),torso=pose((6,0,0),(0,-.4,0),(1.03,.88,1.04)),
          neck=bend(11),tail=bend(9),**flap(-17,47,-19))
    c.key(46,"out",torso=rise(.55),neck=bend(-8),head=bend(-14),jaw=bend(37),**flap(7,4,9))
    c.key(59,neck=bend(-5),head=bend(-10),jaw=bend(32),tail=bend(3))
    c.key(68,jaw=bend(5),neck=bend(4),**flap(-5,4))

    c=g.clip("rage",68,True)
    c.key(0,neck=bend(10),head=bend(-6),jaw=bend(18),tail=bend(12),**flap(3,17))
    c.key(14,torso=rise(.5),head=bend(-9,-8),jaw=bend(33),**flap(14,24,6),**reach(-23,14))
    c.key(30,torso=rise(-.3),neck=bend(15),jaw=bend(6),tail=bend(-1,13),**flap(-3,18),**reach(3))
    c.key(45,torso=rise(.45),neck=bend(5),head=bend(-3,7),jaw=bend(28),**flap(9,21,5),**reach(-18,8))
    c.key(56,tail=bend(5,-11),jaw=bend(9))


if __name__=="__main__":
    dragon=sculpt()
    motion(dragon)
    dragon.export()
