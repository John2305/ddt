"""Raised ink and animated ornaments. Keep glyphs upright in the plane of the page."""
import math
import numpy as np
from forms import COORD, Form, save
from forest import Motion, SIDES, bend, pose, rise, size


x,y,z=COORD


class Rune:
    def __init__(self,name,scale):
        self.name=name
        self.scale=scale
        self.parts={}
        self.moves=[]
        self.model=self

    def part(self,name,pivot,parent=None,hide=False):
        p=Form(name,pivot,parent,hide)
        self.parts[name]=p
        return p

    def clip(self,name,end,loop=False,stride=None,release=None):
        c=Motion(name,end,loop,stride,release)
        self.moves.append(c)
        return c

    def export(self):
        save(self.name,self.parts.values(),"Front +Z. Preserve glyph orientation when turning.",
             ["\n".join(c.encode(self)) for c in self.moves])


def face(g,ey,ez,fx,ink):
    for s,n in SIDES:
        a=4.25*s
        p=g.part("eye_"+n,(a,ey,ez),"body")
        p.orb("n",(a,ey,ez-.3),(4.38,5.35,2.1))
        p.orb("w",(a,ey+.15,ez+1),(3.94,4.68,2.25))
        pupil=g.part("pupil_"+n,(a,ey,ez+3),"eye_"+n)
        pupil.orb("j",(a,ey,ez+3),(2.32,3.37,1.65))
        pupil.orb("w",(a-.7,ey+1.7,ez+4.3),1.14)
        foot=g.part("foot_"+n,(fx*s,5,0))
        foot.orb(ink,(fx*s,4,0),(4,3,4))
        foot.orb("z",(fx*s,2.4,1.1),(5,2.42,5.9),2.6)
        foot.orb("y",(fx*s,3.8,2.3),(4.8,2.85,5.15),2.5)


def eyes(h=1,w=1):
    return {"eye_"+n:size((w,h,1)) for _,n in SIDES}


def look(dx=0,dy=0):
    return {"pupil_"+n:rise(dy,0,dx) for _,n in SIDES}


def sway(a,b):
    return {"adder_l":bend(-3,5,a),"adder_r":bend(6,-8,b)}


def basic(g,serpent):
    c=g.clip("idle",116,True)
    for t,lean,blink,dx,dy in [(24,-3,1,-1,.2),(40,-2,1,1,.6),(46,0,.07,0,.6),
                                (50,1,1,0,0),(72,3,1,0,-.5),(99,-1,1,-1,.5)]:
        extra=sway(lean*4,lean*3-8) if serpent else {"jewel":bend(1,0,-lean*3)}
        c.key(t,body=pose((0,lean*2,lean),(0,.1*lean,0),(1,1+lean*.009,1)),
              **eyes(blink),**look(dx,dy),**extra)
    c=g.clip("walk",32,True,12)
    for s,n in SIDES:
        for t in range(33):
            a=(t+16*(s>0))%32
            if 0<a<16:
                continue
            u=math.pi*(a-16)/16
            dx=3 if a==0 else -3*math.cos(u)
            lift=0 if a==0 else 3.2*math.sin(u)
            c.key(t,"linear",**{"foot_"+n:rise(lift,0,dx)})
    for t in [4,8,12,16,20,24,28]:
        tilt=math.sin(t*math.pi/16)
        extra=sway(11*tilt,8*tilt) if serpent else {"jewel":bend(0,0,-15*tilt)}
        c.key(t,body=pose((1.5*tilt,4*tilt,2.5*tilt),(0,1.1*tilt*tilt,0)),**look(.9),**extra)
    c=g.clip("hurt",25)
    c.key(4,"out",body=pose((-12,-8,9),(-2,-.8,0),(1.1,.9,1)),**eyes(.09))
    c.key(11,body=pose((3,2,-4),(0,.2,0),(.98,1.05,1)),**eyes(1.12))
    c.key(18,body=bend(2,0,1))
    if serpent:
        c.key(6,**sway(-28,32))
        c.key(16,**sway(12,-14))
    else:
        c.key(7,jewel=bend(0,-34,29))
        c.key(16,jewel=bend(0,21,-14))
    c=g.clip("down",53)
    c.key(9,body=pose((-8,2,-8),(0,.8,0),(.92,1.06,.95)),**eyes(.6))
    c.key(21,"in",body=pose((0,0,4),(0,-2,0),(1.14,.32,1)),**eyes(.08))
    c.key(27,"out",body=pose(p=(0,-1,0),s=(1.07,.48,1)),root=size(1))
    c.key(40,"in",body=pose(p=(0,-2,0),s=(1.15,.16,1)),root=size(.95))
    c.key(53,"in",root=size(0))
    c=g.clip("spawn",58)
    c.key(0,root=size(0))
    c.key(12,"out",root=size((.93,.15,.85)),**eyes(.08))
    c.key(23,"out",root=size((.89,1.09,.9)),**eyes(1.15))
    c.key(31,root=size((1.04,.91,1)),**eyes(1))
    c.key(43,root=size((.98,1.02,1)))
    if serpent:
        c.key(15,**sway(-54,54))
        c.key(29,**sway(31,-31))
        c.key(38,**sway(-8,8))
    else:
        for t in range(0,37,9):
            c.key(t,"linear",jewel=bend(0,t*10))
        c.key(37,"step",jewel=bend())


def medusa():
    g=Rune("medusa",.73)
    m=g.part("body",(0,6,0))
    m.path("u",[(-17,10,0),(-17,50,0),(0,27,0),(17,50,0),(17,10,0)],5.55)
    m.mark("q",z<-.5,paint=True).mark("g",y<11,paint=True)
    m.mark("y",((y>12)&(y<15))|((y>47)&(y<50)&(abs(x)>12)),paint=True)
    m.line("C",(-17,53,0),(-12,47,0),3.4,2.7,True)
    m.line("C",(17,53,0),(12,47,0),3.4,2.7,True)
    m.orb("g",(0,25,4),(4,2.5,2))
    m.orb("j",(0,24,6),(3,1.2,1.2))
    face(g,30.5,5.5,16,"q")
    for s,n in SIDES:
        p=g.part("adder_"+n,(s*17,50,0),"body")
        p.path("C",[(s*17,50,0),(s*20,57,0),(s*16,61,1),(s*12,62,3)],(3,3.2,2.45,3.4))
        p.orb("B",(s*11,62,3),(5.6,4.1,4))
        p.orb("C",(s*11,63,4),(5.4,3.6,3.65))
        p.orb("Q",(s*10,63,7),1.92).orb("j",(s*10,63,8.3),(1.1,1.55,1.15))
        p.line("M",(s*8,61,5),(s*4,59,6),1.05)
        p.mark("B",((y>54)&(y<56)),paint=True)
        p=g.part("blaze_"+n,(s*4.25,30.5,10),"body",True)
        p.orb("O",(s*4.25,30.5,10),(3.75,4.5,1.7))
        p.orb("W",(s*4.25,30.5,11),(1.1,3.4,1.24))
    p=g.part("crown",(0,30,10),"body",True)
    for i in range(8):
        a=math.tau*i/8
        p.line("O",(math.cos(a)*14,30+14*math.sin(a),10),(math.cos(a)*21,30+21*math.sin(a),10),1.8,1.15)
    p=g.part("stone",(0,24,7),"body",True)
    p.orb("7",(0,24,7),(6,5.5,5.25),2.8)
    p.mark("8",y>23,paint=True).mark("9",x+y>26,paint=True)
    p=g.part("coil",(0,13,6),"body",True)
    p.path("C",[(-6,9,6),(-2,6,6),(5,7,6),(6,11,6),(-5,15,6),(-5,19,6),(1,21,6),(6,19,6)],2.4)
    p.orb("w",(4,19,8),1.65).orb("j",(4,19,9),1.12)
    basic(g,True)
    c=g.clip("summon",72,release=39)
    c.key(10,body=bend(4),**look(0,-.8),**sway(-23,23))
    c.key(20,**sway(-37,37),body=pose((9,0,0),(0,-.7,0),(1.06,.86,1)),
          coil=pose((0,0,60),(0,-4,2),0))
    c.key(31,**sway(28,-28),body=pose((-7,0,0),(0,.4,0),(.99,1.02,1)),
          coil=pose((0,0,-12),(1,1,8),1.1))
    c.key(39,**sway(8,-6),**look(1),coil=pose((0,0,9),(13,2,9),1.32))
    c.key(48,"out",coil=pose((0,0,-18),(28,1,10),.92),body=bend(2,6,-4))
    c.key(53,coil=pose((0,0,-19),(31,0,10),0))
    c.key(56,**sway(-18,13))
    c=g.clip("stone",59,release=32)
    c.key(7,**eyes(.08))
    c.key(13,body=bend(6),**sway(-23,23),stone=pose(p=(0,0,1),s=0))
    c.key(23,body=pose((-12,-4,5),(0,.2,0),(1,1.05,1)),stone=pose(p=(0,0,4),s=1.15))
    c.key(30,"in",body=pose((3,28,-6),(1,-.3,0),(1.1,.92,1)),stone=pose(p=(0,0,7),s=1))
    c.key(32,"out",stone=pose(p=(3,3,14),s=1),**sway(12,-13))
    c.key(38,stone=pose(p=(27,13,22),s=1))
    c.key(39,"step",stone=size(0))
    c.key(44,**eyes(.09),body=bend(0,-6,2))
    c.key(52,**eyes(.54))
    c=g.clip("gaze",78,release=36)
    c.key(10,**eyes(.08),**sway(-12,12))
    c.key(26,**eyes(.08),body=pose((8,0,0),(0,-.7,0),(1,.94,1)),**sway(-30,30))
    c.key(31,blaze_l=size(0),blaze_r=size(0),crown=size(0))
    c.key(36,"out",body=pose((-3,0,0),(0,.38,0),(.98,1.04,1)),**eyes(1.27,1.16),
          blaze_l=size(1.23),blaze_r=size(1.23),crown=size(.98),**sway(35,-35))
    c.key(46,crown=pose((0,0,13),s=1.49),blaze_l=size(1),blaze_r=size(1))
    c.key(58,**eyes(1.08),**sway(13,-17),crown=pose((0,0,18),s=0),blaze_l=size(.92),blaze_r=size(.92))
    c.key(68,**eyes(.14),blaze_l=size(0),blaze_r=size(0))
    c=g.clip("rage",45,True)
    c.key(0,**sway(18,-12),**eyes(.8),blaze_l=size(.52),blaze_r=size(.52))
    c.key(10,**sway(-18,22),body=bend(4,-5,2),blaze_l=size(.85),blaze_r=size(.85))
    c.key(22,**sway(21,-19),body=bend(-3,0,0),**eyes(1.07),blaze_l=size(.58),blaze_r=size(.58))
    c.key(35,**sway(-19,18),body=bend(3,4,-2),blaze_l=size(.8),blaze_r=size(.8))
    return g


def mirror():
    g=Rune("mirror",.55)
    a=g.part("body",(0,6,0))
    pts=[(23*math.cos(t),33+23*math.sin(t),0) for t in np.linspace(-.32,5.45,37)]
    a.path("I",pts,4.15).ring("I",(-1,34,0),9.4,3.65)
    a.path("I",[(8,44,0),(8,28,0),(11,24,0),(17,24,0),(21,28,0)],3.5)
    a.mark("J",z<-.5,paint=True).mark("K",((z>2)&(x+y>36)),paint=True)
    a.mark("S",(z>2)&(x+y>48)&(x+y<51),paint=True)
    face(g,56,4,9,"J")
    a.path("y",[(-13,14,3),(-7,10,5),(0,9,6),(7,10,5),(13,14,3)],1.32)
    jewel=g.part("jewel",(0,10,6),"body")
    jewel.orb("z",(0,8,6),(6.75,6.95,2.25))
    jewel.ring("y",(0,8,7),5.5,1.8)
    jewel.orb("N",(0,8,8),(4.42,4.5,2.25))
    jewel.mark("O",(abs(x)+abs(y-8)<4)&(z>=8),paint=True)
    jewel.orb("w",(-1.6,10,9.5),1.52)
    ring=g.part("lens",(0,8,10),"body",True)
    ring.ring("z",(0,8,10),9,1.6)
    ring.line("X",(-6,8,10),(6,8,10),1.5)
    ring.path("X",[(1,12,10),(6,8,10),(1,4,10)],1.55)
    ball=g.part("echo",(0,8,9),"body",True)
    ball.orb("I",(0,8,9),5).orb("K",(0,9,11),4).orb("w",(-1,10,13),2.25)
    twin=g.part("twin",(0,8,9),"body",True)
    twin.orb("N",(0,8,9),5).orb("O",(0,9,11),4).orb("w",(-1,10,13),2.25)
    stone=g.part("stone",(0,8,9),"body",True)
    stone.orb("7",(0,8,9),(6,6,5.5),2.7)
    stone.mark("8",y>7,paint=True).mark("9",x+y>10,paint=True)
    for i in range(3):
        p=g.part("brick_"+str(i),(0,0,0),None,True)
        p.orb("7",(0,0,0),(10.5,6.5,4.5),5)
        p.mark("8",y>-3,paint=True).mark("9",y>4,paint=True)
        p.path("D",[(-3,5,4),(1,1,4),(-2,-2,4),(3,-6,4)],1.3)
    basic(g,False)
    c=g.clip("aim",90)
    for t in (0,15,30,45,60,75,90):
        u=math.radians(t)
        c.key(t,"linear",body=bend(-t*.08,4,-3),jewel=bend(0,0,t-10),
              lens=pose((0,0,t),(20*math.cos(u),4+20*math.sin(u),7),1),
              **look(1.1*math.cos(u),1.2*math.sin(u)))
    for name,count in (("copy",1),("double",2)):
        c=g.clip(name,62+24*(count-1),release=34)
        c.key(9,body=bend(1,-8,8),jewel=bend(0,0,18),**look(-1))
        c.key(10,lens=pose((0,0,163),(-28,14,6),0))
        c.key(16,lens=pose((0,0,147),(-20,14,6),1.15),**look(-.3,1))
        if count==2:
            c.key(8,twin=pose(p=(-17,9,9),s=0))
            c.key(16,twin=pose(p=(-15,26,9),s=1.2))
            c.key(25,twin=pose(p=(4,29,9),s=1.16))
            c.key(34,twin=pose(p=(12,32,9),s=.96))
            c.key(46,twin=pose(p=(4,14,9),s=1))
            c.key(54,twin=pose(p=(18,18,10),s=0))
        for i in range(count):
            t=34+24*i
            a=24+i*25
            c.key(t-10,body=pose((-4,-8,7),(0,.4,0),(1,.94,1)),
                  lens=pose((0,0,a+46),(0,10,6),.83),echo=pose(p=(0,1,2),s=0),
                  jewel=pose((0,0,-16),s=1.24),**eyes(.67),**look(0,-1))
            c.key(t-3,body=bend(-3,8,-5),lens=pose((0,0,a),(18,11+i*7,7),1.15),
                  echo=pose(p=(13,10+i*7,3),s=.88),jewel=pose((0,0,23),s=.8),**look(1,.55))
            c.key(t,"in",body=pose((-1,4,6),(-1,0,0),(1.06,1,1)),**eyes(1.1),
                  lens=pose((0,0,a),(21,13+i*8,7),1.36),echo=pose(p=(26,17+i*9,12),s=1.07))
            c.key(t+6,"out",echo=pose(p=(43,24+i*14,12),s=.97),
                  lens=pose((0,0,a),(23,14+i*10,6),.2),body=bend(0,-4,5),jewel=bend(0,0,-12))
            c.key(t+7,"step",lens=size(0),echo=size(0))
            c.key(t+10,**eyes(.86))
    c=g.clip("rock",60,release=31)
    c.key(9,body=bend(3,-6,4),**look(0,-1),jewel=bend(0,0,-10),stone=pose(p=(0,0,2),s=0))
    c.key(20,body=pose((2,-6,3),(0,-.5,0),(1.05,.84,1)),**eyes(.52),
          stone=pose((0,0,-12),(5,14,2),1.09),jewel=size(.74))
    c.key(28,body=bend(-7,3,-7),**look(1,.8),stone=pose((0,0,-62),(18,19,6),1.15))
    c.key(31,"out",body=pose((-3,11,3),(-1,0,0),(.94,1.05,1)),**eyes(1.1),
          stone=pose((0,0,-93),(28,26,10),1))
    c.key(36,stone=pose((0,0,-146),(40,35,12),1))
    c.key(37,"step",stone=size(0))
    c.key(44,body=bend(0,-3,6),jewel=bend(0,0,-21))
    c=g.clip("collapse",80,release=40)
    c.key(14,**look(0,1.25),body=bend(-7),jewel=size(1.2))
    c.key(28,body=pose((-6,0,0),(0,.45,0),(.92,1.06,1)),**eyes(1.1),jewel=bend(0,0,45))
    c.key(40,"in",body=pose((7,0,0),(0,-.8,0),(1.13,.77,1)),**eyes(.08),jewel=size(.81))
    c.key(54,body=pose(s=(1,.84,1)),**eyes(.1))
    c.key(62,body=bend(-5,7,0),**look(1),**eyes(1.04))
    for i,u in enumerate((-1,0,1)):
        n="brick_"+str(i)
        t=39+i*3
        c.key(12+3*i,**{n:pose((0,0,19*u),(29*u,61,8),0)})
        c.key(t-8,**{n:pose((0,0,-8*u),(26*u,72,8),.87)})
        c.key(t,**{n:pose((0,0,14*u),(27*u,69,8),1.12)})
        c.key(t+12,"in",**{n:pose((3,6,54*u+20),(32*u,9,13),1)})
        c.key(t+17,"out",**{n:pose((4,21,100*u+31),(35*u,15,13),.74)})
        c.key(t+24,"in",**{n:pose((32,18,130*u+43),(36*u,2,13),0)})
    c=g.clip("rage",52,True)
    for t,u in [(0,0),(13,1),(26,0),(39,-1)]:
        c.key(t,body=pose((0,u*8,u*5),(0,abs(u),0)),jewel=pose((0,0,22*u),s=1.17),
              lens=pose((0,0,45+u*22),(u*11,6,4),.7*abs(u)),**eyes(.77),**look(u))
    return g


if __name__=="__main__":
    medusa().export()
    mirror().export()
