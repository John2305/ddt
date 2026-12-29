"""Fruit terraces, mill, hedge and a honey-coloured orchard lane."""
from math import sin,cos,pi
from forms import Form, save


def tree():
    f=Form()
    f.line("E",(0,2,0),(-2,23,0),4.3,2.8)
    for s in (-1,1):
        f.line("E",(0,4,0),(s*7,1,2),3,1.25)
        f.path("F",[(0,13,1),(s*9,19,1),(s*11,26,1)],[2.6,2.2,1.32])
    f.line("F",(-2,2,3),(-4,16,1),1.35)
    for x,y,z,r in [(-11,24,-2,10),(9,25,0,11),(1,24,4,10),(-6,32,0,11),(6,35,-2,10)]:
        f.orb("B",(x,y,z),(r,r*.96,r))
        f.orb("C",(x-1,y+r*.36,z-1),(r*.93,r*.78,r*.96))
    for x,y,z in [(-15,23,7),(-9,28,9),(-3,32,11),(-1,21,14),(5,26,13),
                  (9,19,9),(15,27,9),(6,37,8),(-7,20,10)]:
        f.line("A",(x,y,z),(x+2,y+4,z),1.25)
        f.orb("c",(x,y,z),(2.8,3,2.55))
        f.orb("d",(x-.6,y+1,z+1),1.47)
    save("pippin",[f])


def farm():
    f=Form()
    f.orb("C",(0,0,0),(25,16,19))
    f.orb("B",(-19,0,2),(20,10,12))
    f.orb("B",(18,0,4),(18,12,15))
    save("terrace",[f])
    f=Form()
    f.line("v",(0,5,0),(0,31,0),10,6)
    f.orb("G",(0,4,0),(11,4,11),5)
    f.line("E",(0,0,10),(0,7,10),2.7)
    f.line("P",(0,12,8),(0,17,8),1.9)
    f.line("M",(0,31,0),(0,43,0),9,1.9)
    f.orb("F",(0,30,0),(10,2.1,10))
    for j in range(4):
        t=pi*.31+j*pi*.5
        x,y=cos(t),sin(t)
        def p(l,w=0):
            return x*l-y*w,30+y*l+x*w,12
        f.line("E",p(0),p(22),1.35)
        for w in (2,4):
            f.line("w",p(8,w),p(21,w),1.38)
        for i in (9,16,21):
            f.line("G",p(i),p(i,4.7),1.05)
    f.orb("H",(0,30,12),3.2)
    save("windmill",[f])
    f=Form()
    for y in [4,10]:
        f.line("G",(-15,y,0),(15,y,0),1.52)
    for x in range(-12,13,6):
        f.line("v",(x,0,2),(x,14,2),2.35,1.8)
        f.line("v",(x,14,2),(x,17,2),1.8,.9)
        f.orb("z",(x,10,4),1.22)
    save("pickets",[f])
    f=Form()
    f.orb("F",(0,6,0),(13,6,9),4)
    for h in [3,7,11]:
        f.orb("G",(0,h,0),(14,1.4,10),5)
    for x in [-9,0,9]:
        f.line("z",(x,1,9),(x,11,9),1.2)
    for x,y,z in [(-9,12,2),(-4,16,0),(1,13,4),(4,14,-2),(8,13,1)]:
        f.orb("H",(x,y,z),4.15)
        f.line("C",(x,y+3,z),(x+4,y+5,z),1.8,1)
    save("bushel",[f])


def flowers():
    f=Form()
    f.line("B",(0,1,0),(2,10,0),1.45)
    f.line("C",(0,2,0),(-6,6,0),2.35,1.06)
    for i in range(5):
        t=(i+.25)*pi*.4
        f.orb("w",(2+cos(t)*3.9,10+sin(t)*3.9,0),2.58)
    f.orb("y",(2,10,2),2.7)
    save("daisy",[f])
    f=Form()
    for x,y,z in [(-7,8,1),(-1,12,-1),(4,9,0),(8,4,3)]:
        f.line("B",(0,0,0),(x,y,z),2.78,1.08)
        f.orb("C",(x*.8,y*.81,z),2.24)
    save("clover",[f])
    f=Form()
    f.orb("t",(0,0,0),(5,3,2)).orb("s",(-2,1,1),(2.4,2,1.4))
    save("petal",[f])
    f=Form()
    f.orb("G",(0,0,0),(5,8,4))
    f.line("F",(-1,-6,4),(0,5,4),1.43)
    save("kernel",[f])
    f=Form()
    f.orb("7",(0,4,0),(10,4,6),6)
    f.orb("8",(0,6,0),(10,3,6),6)
    f.line("9",(-7,7,4),(-2,7,5),1.12)
    save("block_stone",[f])


if __name__=="__main__":
    tree()
    farm()
    flowers()
