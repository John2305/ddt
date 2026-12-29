"""A procession of split lintels, carved guardians and lamps at dusk."""
import math
from forms import Form, save, COORD

x,y,z=COORD


def slab(f,a,h,r,shade="8",bev=7):
    f.orb(shade,a,(r[0],h,r[1]),bev)


def vine(f,a,b,c):
    f.path("A",[(a,b,c),(a-3,b-8,c),(a+1,b-18,c),(a,b-23,c)],1.35)
    for i in range(5):
        sign=1 if i%2 else -1
        h=b-5-i*4
        u=a+sign*3-2*(i<3)
        f.line("BC"[i%2],(u,h,c),(u+sign*2.3,h-3,c),2.1,1.1)


def wall():
    f=Form()
    for layer,n in enumerate([3,3,3,2,2,1,1]):
        for i in range(n):
            a=i*17-17+(layer%2)*4
            slab(f,(a,4+8*layer,0),4.1,(8.5,7),"787898"[(layer+i)%6])
    slab(f,(-15,57,0),3,(11,9),"9")
    slab(f,(-15,60,0),2.5,(10,9),"B")
    slab(f,(19,24,0),2.5,(9,8),"A")
    vine(f,-17,62,9)
    vine(f,0,39,8)
    save("ruin_wall",[f])
    f=Form()
    for i in range(6):
        a=i*5
        slab(f,(a,i*5+2.5,0),2.6,(33-a,13),"78"[i%2])
        slab(f,(a,i*5+5,0),1.2,(33-a,13.5),"9")
    for a,b in [(-29,6),(-15,11),(8,22),(29,30)]:
        f.line("A",(a,b,12),(a-2,b+3,12),2.4,1.4)
        f.line("B",(a,b,12),(a+4,b+4,12),2.3,1.4)
    save("ruin_steps",[f])
    f=Form()
    for a in [-17,17]:
        slab(f,(a,24,0),24,(4,4),"7")
        for b in [4,12,39,46]:
            slab(f,(a,b,0),1.8,(5,5),"G" if b==39 else "9")
    slab(f,(0,49,0),4,(25,6),"8")
    for i in range(4):
        w=32-i*5
        slab(f,(0,54+i*4,0),2.4,(w,11-i),"7" if i else "g")
        for s in [-1,1]:
            f.line("7",(s*(w-5),54+i*4,0),(s*(w+4),58+i*4,0),2.4,1.35)
    slab(f,(0,69,0),2,(16,7),"z")
    f.orb("y",(0,73,0),(3,5,3))
    f.orb("G",(0,48,6),(6,6,2)).ring("z",(0,48,7),4,1.4)
    vine(f,18,53,8)
    save("sanctuary",[f])


def beast():
    f=Form()
    slab(f,(0,3,0),3,(19,16),"7")
    slab(f,(0,6,0),2,(17,15),"9")
    f.orb("8",(0,18,-4),(11,15,11))
    f.path("7",[(5,13,-9),(16,14,-11),(18,23,-10),(14,25,-10)],(3,3,3.5,2.6))
    for s in [-1,1]:
        f.orb("9",(s*6,16,6),(4,11,4))
        f.orb("8",(s*6,10,8),(5,4,6))
        f.orb("7",(s*9,40,3),(4,6,4))
        f.orb("9",(s*9,40,6),(3,4,2.5))
        for j in range(4):
            f.orb("7",(s*11,22+j*4,0),(5,5,6))
    f.orb("8",(0,32,3),(13,12,10),3)
    f.orb("9",(0,28,11),(9,6,6))
    f.orb("7",(0,30,16),(4,3,2))
    for s in [-1,1]:
        f.orb("7",(s*6,35,12),(3,3,2)).orb("G",(s*6,35,14),1.55)
        f.line("9",(s*2,36,13),(s*11,40,9),2.3,2.8)
        f.line("v",(s*6,27,14),(s*7,22,14),2,1.2)
    f.ring("z",(0,18,10),4,1.8).orb("y",(0,18,11),2)
    f.orb("A",(1,43,1),(7,3,6)).orb("B",(3,44,3),(5,3,5))
    save("watch_lion",[f])


def lights():
    f=Form()
    f.line("E",(0,2,0),(0,42,0),3,2)
    f.line("E",(-5,38,0),(20,38,0),2)
    f.line("F",(0,29,0),(11,38,0),1.6)
    f.line("z",(16,38,0),(16,31,0),1.25)
    f.orb("Y",(16,23,0),(7,9,7),2.7)
    f.orb("X",(16,23,0),(6,7,7.5),2.7)
    for a in [12,20]:
        f.line("H",(a,16,5),(a,30,5),1.25)
    for b in [15,31]:
        f.orb("E",(16,b,0),(7,2,7),3)
    f.line("y",(16,14,0),(16,7,0),1.2,1.7)
    save("lamp_post",[f])
    f=Form().orb("z",(0,5,0),(6,6,2)).ring("L",(0,5,2),4.5,1.3)
    f.orb("D",(0,5,1),(2,2,2),6)
    save("votive",[f])
    f=Form().orb("Q",(0,0,0),(2,2.4,2)).orb("W",(0,-1,0),1.5)
    for s in [-1,1]:
        f.line("v",(0,1,0),(s*3,3,-1),1.2)
    save("firefly",[f])


if __name__=="__main__":
    wall()
    beast()
    lights()
