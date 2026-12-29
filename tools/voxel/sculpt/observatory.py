"""Stone vaults, copper observatory roofs and instruments for the four landings."""
from math import pi, cos, sin
from forms import Form, save, COORD


def skyline():
    f=Form()
    f.orb("v",(0,16,0),(16,16,6))
    x,y,z=COORD
    f.grid[((x-6)**2+(y-20)**2<14.2**2)[:,:,0]]=0
    f.cross("W",(8,19,0),4.3,1.5)
    save("crescent",[f])
    f=Form()
    for x,y,r in [(-22,1,1.3),(-19,11,2.3),(-16,4,1.4),(-12,14,1.5),(-7,11,1.3),
                  (-6,18,1.7),(5,6,1.3),(10,16,1.5),(14,18,1.4),(22,12,1.3)]:
        f.orb("I",(x,y,0),r)
    f.cross("W",(0,7,0),3,1.3)
    save("star_field",[f])
    # The copper roof and oriel windows echo the pointed arches in the foreground.
    f=Form()
    f.orb("e",(0,13,0),(9,14,8),7)
    for x in (-6,0,6):
        f.line("i",(x,0,7),(x,26,7),1.45)
    for x in (-3,3):
        for y in (6,16):
            f.line("l",(x,y-2,8),(x,y+3,8),2)
            f.line("L",(x,y-2,9),(x,y+2,9),1.25)
    f.orb("7",(0,25,0),(11,2.6,10),6)
    f.orb("g",(0,26,0),(10,11,10))
    f.orb("P",(0,30,0),(9,7,9))
    f.line("z",(0,34,0),(0,43,0),3,1.1)
    f.orb("y",(0,40,0),1.9)
    save("cupola",[f])
    f=Form()
    f.line("e",(0,4,0),(0,43,0),6,5)
    f.line("e",(0,41,0),(0,61,0),8,1.25)
    f.orb("i",(0,41,0),(9,2,9),5)
    f.orb("z",(0,59,0),2)
    f.orb("7",(0,22,0),(8,2,8),4)
    for x in (-3,3):
        f.line("L",(x,29,5),(x,36,5),1.22)
    save("steeple",[f])


def arcade():
    f=Form()
    for s in (-1,1):
        x=s*19
        f.line("l",(x,2,0),(x,36,0),3.8)
        f.line("f",(x,3,2),(x,35,2),2.5)
        for y in (3,34):
            f.orb("e",(x,y,0),(5,3.1,5),6)
            f.orb("z",(x,y+1,0),(5.2,1.2,5.2),6)
        curve=[(s*x,y,0) for x,y in [(19,35),(18,42),(14,49),(7,55),(0,59)]]
        f.path("l",curve,3.9)
        f.path("i",[(x,y,2) for x,y,_ in curve],1.85)
        f.path("z",[(x*1.09,y+1,2.1) for x,y,_ in curve],1.12)
        f.path("f",[(s*19,41,0),(s*12,47,0),(s*6,47,0),(0,43,0)],1.4)
    f.ring("z",(0,51,0),5.6,1.44)
    f.line("z",(0,59,0),(0,42,0),1.44)
    f.orb("P",(0,51,1),(3,4,2))
    f.orb("I",(0,52,2),(2,2,1.3))
    f.orb("l",(0,2,0),(20,2,4),8)
    save("sky_arch",[f])
    f=Form()
    f.orb("e",(0,3,0),(16,3,3),7)
    f.orb("i",(0,18,0),(18,2,3),7)
    for x in range(-15,16,6):
        f.line("f",(x,4,0),(x,17,0),1.35)
        f.orb("i",(x,10,0),(2,3.4,2))
    save("balusters",[f])


def machines():
    f=Form()
    f.ring("z",(0,18,0),15,1.75)
    f.ring("P",(0,18,0),11,1.4,0)
    f.path("L",[(-12,5,0),(0,18,0),(12,31,0)],1.24)
    f.orb("y",(0,18,0),4)
    f.line("z",(-11,24,3),(11,12,-3),1.4)
    f.orb("I",(-12,25,4),3)
    f.orb("M",(11,12,-4),2.6)
    f.orb("e",(0,2,0),(9,2,7),6)
    save("orrery",[f])
    f=Form()
    f.ring("z",(0,0,0),7,2.3)
    for i in range(8):
        a=i*pi/4
        f.line("L",(8*cos(a),8*sin(a),0),(10*cos(a),10*sin(a),0),1.9)
    f.line("y",(-6,0,0),(6,0,0),1.36)
    f.line("y",(0,-6,0),(0,6,0),1.36)
    f.orb("e",(0,0,0),2.5)
    save("brass_gear",[f])
    f=Form()
    f.line("N",(0,-11,0),(0,6,0),1.2,3.7)
    f.orb("K",(0,5,0),(2,4,2))
    f.cross("I",(0,4,0),6,1.3)
    save("thorn_ray",[f])
    f=Form().orb("h",(0,0,0),(6,5,6))
    f.orb("I",(-1,2,4),(2,2,1.6))
    f.line("u",(-3,0,-3),(-7,2,-8),3.2,1.15)
    save("glue_drop",[f])


def floor():
    f=Form()
    for x,y in [(-5,7),(0,12),(6,9)]:
        f.line("P",(0,1,0),(x,y,0),2,1.2)
        f.orb("I",(x,y,0),(1.9,2.5,2))
    save("frost_fern",[f])
    f=Form().orb("e",(0,3,0),(6,3,4),5)
    f.orb("z",(0,4,0),(5,2,5))
    f.orb("L",(0,6,0),(2,1.2,2))
    save("stud",[f])
    f=Form().cross("I",(0,0,0),6,1.26)
    f.orb("W",(0,0,0),2.5)
    save("glint",[f])


if __name__=="__main__":
    skyline()
    arcade()
    machines()
    floor()
