"""Small armoured hedgehog. Facing +Z, travelling right, mirror x for left."""
from math import cos, sin, radians, tau

from forms import COORD
from forest import bend, pose, rise, size
from timepieces import Rig


TURN = (177, 145, 111, 77)
PAWS = ("fore", "fore_far", "hind", "hind_far")
SCALE = 1.4
CENTER = 12
RADIUS = 10


def body(a):
    x,y,z = COORD
    f = a.form("ball",0,CENTER,0)
    f.orb("e",(0,CENTER,0),RADIUS)
    f.mark("f",(abs((x+y)%8-4)<1.67)|(abs((x-y)%8-4)<1.67),paint=True)
    f.mark("i",(abs(z)>8)&(y<11),paint=True)
    f.mark("y",((abs(x+2.4)<1)&(z>7)&(y<10))|(z<0)&(abs(y-12)<1),paint=True)
    # Forehead, cream cheek ruff and the blunt projecting nose.
    head = a.form("head",4,12,5,"ball")
    head.orb("F",(5,12,6),(8,7.8,6.69))
    head.orb("d",(5.7,11,7.4),(7.88,6.25,6.1))
    head.orb("v",(7,10,10),(6.91,4.72,5.16))
    head.orb("w",(9,11,13),(4.8,3.68,3.4))
    head.orb("t",(2,10,13),(2.28,1.53,1.61))
    head.orb("t",(12,10,11),(1.92,1.55,1.44))
    head.line("F",(1,16,10),(4,16.8,12),1.16)
    head.line("F",(9,16.6,12),(11.55,15.78,10),1.06)
    head.path("E",[(7,9.23,15),(9.52,8.15,15.41),(11.13,9.2,15.63)],1.04)
    for name,x1,y1,z1 in [("eye",4,13.65,13.38),("eye_far",11,13.5,12)]:
        p = a.form(name,x1,y1,z1,"head")
        p.orb("j",(x1,y1,z1), (1.81,2.24,1.62))
        p.orb("S",(x1-.6,y1+.72,z1+1.19),.97,paint=True)
    nose = a.form("nose",11,11.8,16,"head")
    nose.orb("j",(11.7,11.6,16.4),(3.06,2.62,2.63))
    nose.orb("i",(11,12.7,18.25),1.09,paint=True)
    for name,dx,dz in [("ear",-1,9),("ear_far",10.5,4)]:
        ear = a.form(name,dx,16,dz,"head")
        ear.orb("E",(dx,17,dz),(3.46,3.93,2.27))
        ear.orb("t",(dx+.3,17,dz+1.26),(2.13,2.47,1.47))
    for i,name in enumerate(PAWS):
        dx,dz = (6 if i<2 else -5),(4.35 if i%2==0 else -4.35)
        foot = a.form(name,dx,6,dz)
        foot.line("F",(dx,6,dz),(dx,3,dz),2.44,1.94)
        foot.orb("d",(dx+1,2,dz),(3.44,2.13,2.47),2.8)
        foot.mark("E",y<1,paint=True)
        foot.line("G",(dx+2.31,1,dz),(dx+3.4,1,dz),1.17)


def quills(a):
    for i,theta in enumerate(TURN):
        u,v = cos(radians(theta)),sin(radians(theta))
        def knot(r,s=0,z=0):
            return (r*u-s*v,CENTER+r*v+s*u,z)
        armor = a.form("plate_"+str(i+1),*knot(8),"ball")
        armor.line("e",knot(8,0,-3.6),knot(8,0,4.3),3.36)
        armor.line("i",knot(9.75,0,-3),knot(9.75,0,4.8),3.21)
        armor.line("T",knot(9.5,0,1.5),knot(14.3,1.66,0),3.34,1.19)
        armor.line("S",knot(12.25,1.12,1.4),knot(14.3,1.66,0),1.47,1.04)
        armor.line("f",knot(11.15,-1.54,4),knot(8,-2.52,6),1.44)
        armor.orb("z",knot(9.83,0,7),1.77)
        armor.orb("0",knot(9.83,0,7.93),1.32)
        # Flush pins project out of the rivets only once a plate latches.
        pin = tuple(round(v) for v in knot(9.83,0,9))
        lamp = a.form("lock_"+str(i+1),*pin,"plate_"+str(i+1),True)
        lamp.orb("@",pin,(1,1,1))
    # The hubs are only visible once the feet tuck away.
    hub = a.form("hub",0,CENTER,8,"ball",True)
    hub.ring("i",(0,CENTER,8),6.15,1.35)
    hub.orb("L",(0,CENTER,9),(3.66,3.66,1.75),2.4)
    hub.line("X",(0,CENTER+3,10),(0,CENTER+7,8),1.63)
    hub.orb("e",(0,CENTER,11),1.77)
    pebble = a.form("pebble",12,3,8,None,True)
    pebble.orb("8",(12,3,8),(3.92,3.44,3.19),2.66)
    pebble.orb("9",(11,4.5,9),(2.58,1.89,2))
    pebble.orb("7",(13,2,9.8),(2.29,1.86,1.17))
    pebble.mark("S", (COORD[1]>4)&(COORD[2]>9),paint=True)


def blink(c,t):
    for frame,h in [(t-4,1),(t,.16),(t+4,1)]:
        c.key(frame, eye=size((1,h,1)), eye_far=size((1,h,1)))


def locomotion(a):
    c = a.clip("idle",120,True)
    for t,h in [(22,.66),(43,.18),(62,.83),(83,0),(102,.52)]:
        c.key(t,ball=rise(h),head=bend(-4*h,5*h,3*h),ear=bend(0,0,-7*h))
    for t,h in [(41,0),(46,.91),(51,-.25),(57,.73),(63,0)]:
        c.key(t,nose=pose(p=(.46*h,.68*h,0),s=1+.12*h),ear_far=bend(-16*h,0,-14*h))
    blink(c,90)
    c = a.clip("walk",32,True)
    c.stride = 10
    # At constant root speed the two planted paws cancel displacement exactly.
    for i,name in enumerate(PAWS):
        offset = 16 if i in (1,2) else 0
        for t in range(0,33,4):
            k = (t+offset)%32
            if k<=16:
                x,h = 2.5-k*10/32,0
            else:
                ang = (k-16)*tau/32
                x,h = -2.5*cos(ang),1.85*sin(ang)
            c.key(t,"linear",**{name:rise(h,0,x)})
    for t in range(0,33,4):
        u = sin(t*tau/32)
        c.key(t,ball=pose((3*u,0,-2.3*u),(0,abs(u)*.86,0)),
              head=bend(0,3.1*u,2.14*u),ear=bend(8*u,0,-9*u),nose=rise(-.5*abs(u)))


def armour(a):
    # Freeze at 0, 10, 20, 30, 40 ticks for zero through four or more impacts.
    # Only the four plates override the current pose. Reset on the next action.
    c = a.clip("hog_plate",40,release=10)
    for i,theta in enumerate(TURN):
        u,v = cos(radians(theta)),sin(radians(theta))
        for t,q in [(10*i,0),(10*i+6,1.09),(10*i+10,1),(40,1)]:
            c.key(t,**{"plate_"+str(i+1):pose((0,0,59*q),
                  (-1.1*u*q,-1.1*v*q,1.46*q), (1-.21*q,1-.21*q,1+.23*q)),
                  "lock_"+str(i+1):size((3.7 if q>1 else 2.28)*q)})


def tumble(a):
    # One turn over ticks 20..56, covering 2*pi*RADIUS*SCALE world voxels.
    c = a.clip("hog_roll",76,release=20)
    for t,angle,h,sy in [(7,8,-1.34,.94),(14,-9,1.43,1.03),(20,0,-2,1),
                         (56,-360,-2,1),(62,-368,1.25,1.02),
                         (68,-354,-1.14,.93),(76,-360,0,1)]:
        c.key(t,"linear" if t==56 else "smooth",
              ball=pose((0,0,angle),(0,h,0),(1.97-.97*sy,sy,1)))
    for t,q in [(6,0),(17,1),(58,1),(67,0)]:
        c.key(t,head=pose((18*q,0,-12*q),(-2*q,0,-5*q),1-.86*q))
        for name in PAWS:
            c.key(t,**{name:pose(p=(0,4.8*q,0),s=1-.84*q)})
    for t,q in [(9,0),(18,1),(58,1),(67,0)]:
        c.key(t,hub=size(q))
        for i,theta in enumerate(TURN):
            u,v = cos(radians(theta)),sin(radians(theta))
            c.key(t,**{"plate_"+str(i+1):pose((0,0,61*q),
                  (-3.1*u*q,-3.1*v*q,0),1-.8*q)})


def stone(a):
    # Scoop in the near paw, raise, lob, follow through. Hand off at release.
    c = a.clip("trench_stone",58,release=34)
    for t,lean,x,h in [(10,-8,.78,-1.06),(19,1,0,0),(28,17,-1.52,.8),
                       (34,5,.54,.68),(40,-9,1.45,-.82),(49,3,-.35,.14)]:
        c.key(t,ball=pose((0,-.54*lean,lean),(x,h,0)),
              head=bend(-.27*lean,.44*lean,-.4*lean),ear=bend(lean,0,-lean))
    for t,angle,x,y,z in [(10,14,1.8,1.08,4.63),(17,44,2.17,1.83,8.18),
                          (23,99,3.12,3.52,9.83),(28,130,1.63,5.58,9.8),
                          (31,137,1.83,6.72,9.63),(34,118,3.58,6.5,9.6),
                          (37,94,5.18,4.92,7.85),(40,68,5.36,3.17,5.47),
                          (47,39,2.21,2.18,3.81)]:
        c.key(t,fore=pose((-1.7*z,0,angle),(x,y,z),(1,1+.31*y/6.5,1)))
    for t,x,y,z,s in [(4,12,3,11,0),(10,13.6,3.8,12,1),(17,15.58,7.31,17.32,1),
                      (23,16.55,14.52,18.5,1),(28,12.4,19.92,18,1),
                      (31,11.86,21.43,18,1),(34,17.7,20.36,18,1)]:
        c.key(t,pebble=pose((0,0,3*(t-10)),(x-12,y-3,z-8),s))
    c.key(35,"step",pebble=size(0))
    blink(c,40)


def impacts(a):
    c = a.clip("hurt",24)
    for t,q in [(5,1),(12,-.27),(17,.11)]:
        c.key(t,"out" if t==5 else "smooth",
                ball=pose((0,0,22*q),(-3.55*q,1.87*q,0),(1+.06*q,1-.06*q,1)),
                head=bend(-8*q,-7*q,12*q),ear=bend(0,0,49*q),
              ear_far=bend(0,0,17*q),nose=rise(.27*q,-.69*q,-.52*q))
        for name in PAWS[:2]:
            c.key(5,"out",**{name:pose((0,0,31),(0,2,0))})
    blink(c,6)
    c = a.clip("down",48)
    for t,r,h,y in [(7,11,1.02,1.05),(16,-16,-1.7,.88),
                    (23,-8,-1,.94),(32,-15,-1.71,.89),(48,-16,-1.83,.87)]:
        c.key(t,ball=pose((0,0,r),(0,h,0),(2-y,y,1)),ear=bend(0,0,-2*r),
              head=bend(-r*.21,0,r*.23))
    for t,q in [(6,0),(16,1),(23,.75),(34,1),(48,1)]:
        for i,name in enumerate(PAWS):
            dx = 2 if i<2 else -1
            c.key(t,**{name:pose(p=(dx*q,-3.6*q,0),s=(1,1-.6*q,1))})
    c.key(6,eye=size((1,.15,1)),eye_far=size((1,.15,1)))
    c.key(33,root=size(1))
    c.key(48,"in",root=size(0))


def build():
    a = Rig("iron_hog",SCALE)
    body(a)
    quills(a)
    locomotion(a)
    armour(a)
    tumble(a)
    stone(a)
    impacts(a)
    a.save()


if __name__ == "__main__":
    build()
