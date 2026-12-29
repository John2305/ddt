"""Vegetation with the broad crown and knotted roots of the shared rainforest."""
from forms import Form, save, COORD
import math
import numpy as np

x,y,z=COORD


def make():
    seed=Form().orb("E",(0,0,0),(3.25,3.35,3.45))
    seed.mark("G",(abs(x)<1)|(y>2),paint=True).orb("Q",(0,2,1),1.55)
    save("seed",[seed])
    rock=Form().orb("7",(0,0,0),(5.6,5.4,5.25),2.8)
    rock.mark("8",y>-1,paint=True).mark("9",y>3,paint=True).mark("3",(z<0)&(y>1),paint=True)
    save("rock",[rock])
    fern=Form()
    for i in range(7):
        a=2*math.pi*i/7
        h,w=[(9,10),(14,7),(18,6)][i%3]
        u,v=w*math.cos(a),w*math.sin(a)
        fern.path("ABC"[i%3],[(0,1,0),(u*.55,h*.7,v*.55),(u,h,v)],(1.75,2.75,1.15))
    save("fern",[fern])
    f=Form()
    for i in range(5):
        a=math.pi*2*i/5
        f.orb("v",(4*math.cos(a),8+4*math.sin(a),1),(3,3,1.8))
    f.orb("y",(0,8,2),3).line("A",(0,0,0),(0,9,0),1.45)
    save("meadow_flower",[f])
    f=Form().orb("E",(0,6,0),(5,5.7,4.6))
    f.orb("G",(0,10,0),(6,3.5,5)).line("D",(0,11,0),(3,15,0),1.4)
    f.line("F",(-2,2,3),(-2,8,4),1)
    save("acorn",[f])
    f=Form().orb("A",(0,8,0),(13,7,8)).orb("B",(-6,10,1),(7,7,7))
    f.orb("B",(5,9,3),(8,6,6)).orb("C",(1,15,0),(8,6,6))
    for a,b in [(-9,9),(-3,7),(6,13)]:
        f.orb("H",(a,b,7),2.35)
    save("thicket",[f])
    t=Form().path("E",[(0,5,0),(-3,22,0),(2,44,0),(1,54,0)],(10,7,5,4))
    for i in range(6):
        a=2*math.pi*i/6
        u,v=math.cos(a),math.sin(a)
        t.path("DE"[i%2],[(0,14,0),(u*9,4,v*9),(u*19,1,v*19)],(5,4,1.6))
        h=27+i*3
        t.path("EF"[i%2],[(0,h,0),(u*13,h+4,v*13),(u*20,h+14,v*20)],(4.8,3.5,2.5))
    t.orb("D",(-1,19,6),(4,6,4)).orb("F",(-1,19,7),(3,4,3))
    t.path("B",[(-15,48,8),(-12,28,9),(-10,27,10),(-8,47,12)],(1.6,1.35,1.35,1.4))
    for a,h,v,r in [(-20,41,1,17),(19,46,2,18),(0,49,14,16),(1,58,-5,24),(-6,65,3,19)]:
        t.orb("A",(a,h,v),(r,r*.61,r*.78))
        t.orb("B",(a-2,h+4,v+3),(r*.94,r*.6,r*.76))
        t.orb("C",(a-4,h+7,v+5),(r*.7,r*.47,r*.57))
    for a,h,v in [(-24,39,14),(22,47,15),(6,49,26),(-9,65,23),(-17,47,16)]:
        t.orb("c",(a,h,v),3.25).orb("d",(a-1,h+1,v+1.3),2.35)
    save("grove",[t])
    t=Form()
    for a,b,w in [(-11,36,12),(0,54,15),(15,29,9)]:
        t.orb("7",(a,0,0),(w,b,11),3.5).orb("A",(a,b-3,0),(w,6,11))
        t.orb("B",(a-2,b,1),(w*.9,5,10))
    save("karst",[t])
    t=Form()
    for a,b,c in [(-14,11,13),(5,16,16),(18,11,11)]:
        t.orb("T",(a,b,0),(c,b,9)).orb("w",(a,b+3,2),(c*.95,b*.91,9))
    save("cloud",[t])
    save("pollen",[Form().orb("Q",(0,0,0),2.1).orb("W",(0,1,1),1.4)])


if __name__=="__main__":
    make()
