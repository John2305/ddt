"""Static details for the five head-to-head backdrops."""
from math import cos, sin, pi
from forms import Form, save


def mill():
    f=Form()
    f.line("v",(0,7,0),(0,34,0),11,7)
    f.orb("G",(0,4,0),(12,4,11),6)
    f.line("E",(0,0,11),(0,8,11),2.8)
    for x in (-5,5):
        f.line("P",(x,14,8),(x,19,8),1.9)
    f.line("M",(0,35,0),(0,48,0),10,2.4)
    f.orb("F",(0,34,0),(11,2,11))
    for j in range(4):
        a=pi*.33+j*pi*.5
        x,y=cos(a),sin(a)
        def blade(length,width,z=13):
            return x*length-y*width,34+y*length+x*width,z
        f.line("D",blade(0,0),blade(27,0),1.15)
        for w in (2,4,6):
            f.line("w",blade(11,w*.39,12),blade(26,w,12),1.28)
        f.line("M",blade(24,1,13),blade(24,6,13),1.47)
        f.line("E",blade(9,1,14),blade(26,1,14),1.22)
    f.orb("x",(0,34,14),3.64)
    f.orb("L",(0,34,16),2.21)
    save("sail_mill",[f])


def sandstone():
    f=Form()
    f.line("E",(0,6,0),(0,28,0),9,6.3)
    for x,y,h,c in [(0,2,12,"F"),(0,9,10,"p"),(-1,14,8,"E"),(-1,22,7,"x"),
                    (1,28,8,"F"),(1,32,9,"p"),(1,35,8,"H")]:
        f.orb(c,(x,y,0),(h,3.2,h*.8),4)
    f.orb("G",(1,37,0),(7.8,2,6.5),5)
    save("hoodoo",[f])
    f=Form()
    f.line("q",(0,2,0),(0,25,0),3.4)
    f.line("u",(-1,2,3),(-1,25,3),1.14)
    for s,h in [(-1,19),(1,14)]:
        f.path("u",[(0,h-7,0),(s*7,h-6,0),(s*9,h-3,0),(s*9,h,0)],2.44)
        f.orb("M",(s*9,h+2,0),(3.1,2.4,2.2))
        f.orb("L",(s*10,h+3,1),1.5)
    save("cactus",[f])
    f=Form()
    f.orb("G",(0,0,0),(10,3,3))
    for s in (-1,1):
        f.orb("v",(s*8,2,0),3.8)
        f.orb("v",(s*8,-2,0),3.8)
    save("fossil",[f])


def summit():
    f=Form()
    f.line("i",(0,6,0),(0,39,0),16,2)
    f.line("e",(-7,4,-3),(-9,23,0),10,2)
    f.line("T",(0,29,0),(0,40,0),6.83,2.2)
    f.line("S",(-2,30,2),(0,39,1),5.7,2.39)
    f.line("T",(-9,18,0),(-9,24,0),4.9,1.55)
    save("snowpeak",[f])
    f=Form()
    f.line("D",(0,0,0),(0,27,0),2.26)
    for y,r in [(11,11),(19,9),(26,6)]:
        f.line("g",(0,y,0),(0,y+10,0),r,r*.18)
        f.line("I",(0,y+3,0),(0,y+11,0),r*.81,r*.17)
        f.orb("S",(0,y+6,0),(r*.64,4,r*.65))
    save("snow_fir",[f])
    f=Form()
    for x,h in [(-6,8),(0,16),(5,11)]:
        f.line("J",(0,1,0),(x,h,0),2.7,1.2)
        f.line("I",(x*.5,h*.5,1),(x,h,1),2.11,1.36)
        f.orb("w",(x,h,1),1.4)
    save("ice_shard",[f])


def watch():
    f=Form()
    f.line("e",(0,4,0),(0,35,0),5.4,4.6)
    for x in [-3,0,3]:
        f.line("f",(x,3,4),(x,36,4),1.2)
    for y in [3,36]:
        f.orb("i",(0,y,0),(7.2,3,7.2),7)
        f.orb("z",(0,y+1,0),(7.68,1.22,7.68),8)
    f.orb("P",(0,36,6),(3,3,2),3)
    f.orb("I",(0,36,7),(1.75,2,1.5))
    save("azurite_column",[f])
    f=Form()
    f.orb("7",(0,2,0),(6,2.5,5),5)
    f.orb("2",(0,4,0),(6,2,5))
    f.orb("3",(-2,5,1),(4,1.8,4))
    save("moss_cap",[f])
    f=Form()
    f.line("I",(-2,-4,0),(1,5,1),1.23)
    save("raindrop",[f])


if __name__=="__main__":
    mill()
    sandstone()
    summit()
    watch()
