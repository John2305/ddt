"""The tide pans, shell choir and fog watch in small three-dimensional reliefs."""
from pathlib import Path

from emblems import Form, OUT, X, Y, dart, radial, render_icon, rotate


def bubble_arc():
    f = Form()
    f.line([(-22,-14),(-22,-4),(-18,8),(-10,16),(2,18),(14,12),(18,6)],
           -8,[1.3,2.1,2.5,2.73,2.6,2.2,1.2],"0")
    for x,y,z,r in [(-21,-11,-1,4.31),(-17,5,0,6.7),(-4,15,1,8.8),(11,-5,6,14.7)]:
        f.ball((x,y,z),r,"P")
        f.ring((x,y,z+.27*r),.86*r,max(1.1,r*.15),"@")
        f.ball((x,y,z+.53*r),(.83*r,.83*r,.54*r),"J")
        f.ball((x-.38*r,y+.42*r,z+.93*r),(.24*r,.18*r,.14*r),"S")
        if r>7:
            f.line([(x+r*.57,y-.24*r),(x+r*.37,y-.52*r),(x,y-.61*r)],
                   z+r*.89,.107*r,"K")
            f.ball((x+r*.08,y+r*.47,z+r),r*.11,"w")
    f.plate(radial(18,16,6.11,4,90,2.08),9,3,"W")
    return f


def clamp_spray():
    f = Form()
    # Articulated pincer beside the jet it kicks up.
    f.pipe([(-13,-21,-3),(-12,-11,0),(-10,-6,2)],[6.4,7.6,9.5],"H")
    f.plate([(-17,-11),(-24,1),(-22,12),(-14,21),(0,24),
             (-6,17),(-7,11),(-3,9),(-8,4),(-4,-6)],2,9,"y",2.18)
    f.plate([(-7,-12),(6,-13),(14,-8),(17,0),(11,-3),(7,-2),
             (5,1),(0,-4),(-12,-3)],2,7,"L",2.11)
    f.line([(-20,2),(-19,11),(-12,18)],8,[2.45,2.06,1.3],"0")
    f.ball((-11,-8,9),(7.46,7.46,3.74),"e")
    f.ring((-11,-8,11),6,1.55,"L")
    f.ball((-11,-8,12),3.34,"0")
    for u,v,r in [(7,21,3.4),(21,15,4.33),(24,4,2.8)]:
        f.pipe([(.42*u,.46*v,3),(u,v,6)],[.96,r],"K")
        f.ball((u-.3*r,v+.3*r,6+.7*r),.32*r,"S")
    return f


def downbeat():
    f = Form()
    f.plate(radial(9,-14,13.7,6,6,6.24),-3,4,"Y",1.54)
    f.plate(radial(9,-14,9.9,5,12,4.31),1,4,"X",1.16)
    f.line([(-18,3),(-19,-7),(-16,-14),(-8,-18)],-2,[1.6,2.22,2.74,2.24],"@")
    dart(f,(-13,-16),(-2,-18),-1,2.52,"K")
    f.pipe([(-20,22,2),(-9,8,4)],[4.51,3.53],"L")
    f.pipe([(-16,17,4),(-11,11,5)],4.12,"h")
    f.ball((-9,8,5),4.31,"0")
    f.pipe([(-8,7,6),(8,-12,7)],[2.95,1.88],"w")
    f.ball((9,-13,7),4.73,"W")
    f.ball((9,7,2),(5.24,4.28,3.06),"X")
    f.line([(13,7),(13,22),(21,17)],3,[2.22,2.45,1.82],"X")
    return f


def whistle():
    f = Form()
    f.plate([(-24,0),(-21,10),(3,8),(10,1),(-6,-9)],0,11,"M",2.29)
    f.line([(-22,1),(-20,9)],1,3.14,"!")
    f.ball((1,-5,1),(14.72,14.1,10.86),"M")
    f.ring((0,-5,10),9.65,3.12,"y")
    f.ball((0,-5,10),(7.32,7.32,3.55),"r")
    f.ball((-1,-4,13),(4.46,4.46,1.65),"j")
    f.ring((13,-13,-1),5.46,2.25,"L")
    f.line([(-13,7),(-6,6)],7,1.96,"j")
    for j in (0,1):
        f.line([(1+j*3,17+j*8),(9+j*6,15+j*7),(15+j*6,10+j*6),
                (17+j*7,3+j*3)],2,2.04+j*.36,"X" if j else "0")
    return f


def mist_breath():
    f = Form()
    # A forked jet climbs out of a lacquer-blue blowhole.
    f.ball((0,-19,0),(22.1,8.27,12.31),"P",2.31)
    f.tint(Y<-20,"h")
    f.ball((0,-14,6),(10.63,4.37,8.51),"e",2.24)
    f.ring((0,-14,12),10.64,2.11,"0",.38)
    for i in (-1,1):
        f.pipe([(0,-13,12),(i*1.3,0,9),(i*6.7,11,5),(i*15.1,16,3),(i*21,12,1)],
               [3.57,4.54,5.78,6.28,4.38],"I")
        for x,y,r in [(7,17,5.42),(13.6,19,7.12),(20,15,6.65),(24,10,3.57)]:
            f.ball((i*x,y,4),r,"S")
        f.pipe([(i*1,-11,13),(i*3,4,10),(i*11,13,9)],[1.18,2.71,2.45],"K")
        f.pipe([(i*18,4,5),(i*23,-3,5)],[1.22,2.86],"I")
        f.ball((i*16,3,4),(2.67,3.61,2.64),"T")
    f.plate(radial(0,25,5.65,4,90,2.26),8,3,"W",.72)
    return f


def tail_wave():
    f = Form()
    f.pipe([(0,-10,-3),(-1,4,-1)],[5.6,7.13],"P")
    for i in (-1,1):
        fluke = [(0,1),(6,1),(15,5),(23,13),(25,21),
                 (14,20),(5,16),(0,10)]
        f.plate([(i*x,y) for x,y in fluke],0,6,"P",2.14)
        f.line([(i*3,8),(i*10,13),(i*20,17)],5,[2.72,3.76,1.46],"h")
        f.line([(i*4,12),(i*12,17),(i*22,20)],5,[1.12,1.91,1.03],"@")
        f.line([(i*3,4),(i*11,6),(i*20,13)],4,[1.43,2.12,1],"0")
        curl = [(2,-16),(12,-17),(20,-12),(22,-5),(19,0),(15,-1),(14,-6)]
        f.line([(i*x,y) for x,y in curl],6,[4.43,4.87,4.21,3.28,3.18,2.48,1.62],"J")
        f.line([(i*10,-14),(i*19,-10),(i*21,-4),(i*19,-1),(i*15,-3)],9,
               [2.16,2.15,2.6,2.65,1.72],"@")
    f.plate([(-14,-21),(-16,-9),(-9,-12),(-6,-4),(0,-11),
             (8,-6),(11,-13),(16,-12),(10,-22)],9,4,"S",1.76)
    f.line([(-10,-21),(-3,-18),(5,-20),(15,-18)],13,2.46,"K")
    return f


def ink_splash():
    f = Form()
    # Heavy drops on the lower edge; sharper splatter towards the top.
    for x,y,r in [(-24,9,3.31),(-12,18,4.21),(3,22,3.18),(19,13,5.17),
                  (23,-5,3.23),(11,-22,3.67),(-6,-19,4.7),(-23,-12,3.37)]:
        f.pipe([(0,0,0),(.69*x,.69*y,0),(x,y,0)],[9.57,3.4,r],"N")
        f.ball((x,y,1.4),r*.82,"^")
    f.ball((0,-3,3),(15.75,13.74,7.68),"^")
    f.pipe([(-1,-4,10),(0,4,10),(6,16,8)],[10.92,8.04,1.51],"n")
    f.line([(-7,-6),(-7,-1),(-4,4)],19,[1.43,2.35,1.83],"S")
    f.ball((6,-9,17),2.32,"K")
    f.ball((-1,26,0),2.08,"^")
    return f


def ballast():
    f = Form()
    # A loaded pan. The current quantity is printed alongside by the HUD.
    f.plate([(-23,3),(23,3),(18,-5),(10,-10),(0,-12),(-10,-10),(-18,-5)],
            0,8,"h",2.42)
    f.ball((0,3,0),(23.25,5.78,11.65),"P")
    for x in (-13,0,13):
        f.ball((x,13 if x else 16,4),7.7,"H")
        f.ball((x,15 if x else 18,6),6.8,"y")
        f.ball((x-1.8,17 if x else 20,11.6),2.35,"w")
    f.ring((0,3,2),22.6,2.78,"y",.26)
    dart(f,(0,3),(0,-25),15,5.73,"L")
    f.line([(0,2),(0,-14)],19,1.54,"w")
    return f


def light_pan():
    f = Form()
    f.plate([(-21,-7),(21,-7),(18,-15),(10,-21),(0,-23),(-10,-21),(-18,-15)],
            0,8,"h",2.42)
    f.ball((0,-8,0),(23.25,5.78,11.65),"P")
    f.ring((0,-8,2),22.6,2.78,"y",.26)
    f.ball((0,-19,6),(6.81,4.31,3.45),"0")
    dart(f,(0,-7),(0,24),6,5.73,"K")
    f.line([(0,-4),(0,13)],10,1.45,"S")
    for i in (-1,1):
        f.line([(18*i,0),(18*i,8)],2,1.74,"I")
    return f


def chime(rank):
    # One broad scallop, two round lobes or three pointed flutes.
    # The pale upright inlays can be counted without hue information.
    tops = [
        [(-23,1),(-21,8),(-15,14),(-7,17),(7,17),(15,14),(21,8),(23,1)],
        [(-23,6),(-19,14),(-13,20),(-7,20),(0,13),(7,20),(13,20),(19,14),(23,6)],
        [(-21,5),(-17,18),(-9,12),(0,24),(9,12),(17,18),(21,5)]
    ]
    foot = [(18,-6),(11,-15),(6,-18),(-6,-18),(-11,-15),(-18,-6)]
    outline = tops[rank-1]+foot
    field = ["P","u","N"][rank-1]
    edge = ["@","~","^"][rank-1]
    f = Form()
    f.plate(outline,-2,9,edge,2.32)
    f.plate(rotate(outline,0,scale=.86),3,5,field,1.95)
    for i in (-1,1):
        f.line([(i*9,-14),(i*17,-6),(i*21,2)],2.43,[1.17,1.93,1.47],edge)
        f.line([(i*12,-13),(i*18,-5)],4,1.21,"S")
    for k in range(rank):
        x = (k-(rank-1)/2)*10
        top = 10.45 if rank!=3 or not x else 7.24
        f.line([(x,-7.32),(x,top)],6,4.11,"e")
        f.line([(x,-6.85),(x,top-.31)],9,2.55,"W")
    f.ball((0,-16,3),(12.59,4.21,6.28),"L",3.19)
    f.line([(-10,-16),(10,-16)],9,1.83,"0")
    f.ball((0,-21,2),(4.33,4.36,4.03),"y")
    return f


def lit():
    f = Form()
    f.ring((0,19,0),6.24,2.31,"y")
    f.ball((0,-2,0),(13.65,16.63,10.84),"y",3.16)
    f.ball((0,-1,4),(10.21,14,9.31),"X",2.51)
    f.pipe([(0,-6,12),(0,3,12),(2,9,12)],[5.41,3.41,1.04],"W")
    for i in (-1,1):
        f.line([(12*i,-15),(14*i,0),(12*i,14)],6,2.52,"P")
        for dx,dy in [(22,11),(25,0),(22,-11)]:
            f.line([(18*i,.72*dy),(dx*i,dy)],3,[2.14,1.55],"0")
    f.plate([(-17,12),(-7,20),(7,20),(17,12)],1,15,"h",2.13)
    f.ball((0,12,1),(18.53,2.64,11.52),"P",3.67)
    f.ball((0,-17,0),(16.41,4.53,12.51),"P",3.27)
    f.ball((0,-21,0),(17.87,2.71,13.25),"L",4.33)
    return f


def lamplight():
    f = Form()
    # A player stands inside the pool of light between the front and rear arcs.
    f.ring((0,-13,0),23.46,3.48,"0",.42)
    f.ball((0,-13,-1),(20.67,7.49,2.12),"h")
    for i in (-1,1):
        f.line([(i*10,22),(i*22,-6)],-3,[1.22,2.6],"X")
    f.ball((0,12,2),8.53,"S")
    f.ball((0,0,2),(7.32,7.52,5.96),"I",2.61)
    for i in (-1,1):
        f.line([(i*4,2),(i*11,0)],3,2.96,"S")
        f.line([(i*3,-3),(i*5,-12)],4,3.49,"w")
    f.line([(-20,-17),(-12,-21),(0,-23),(12,-21),(20,-17)],7,2.28,"X")
    f.plate(radial(0,24,5.2,4,90,2),4,3,"W")
    return f


def mist():
    f = Form()
    # A cold veil nearly obscures a hood, leaving only the watchful eyes.
    f.ball((0,3,-4),(16.34,18.62,11.64),"m")
    f.ball((0,-11,-3),(20,10,11),"e",3.3)
    f.ball((0,5,3),(13.54,10.92,6.95),"j")
    for i in (-1,1):
        f.ball((i*5,7,9),(2.61,3.39,2.51),"K")
    for x,y,r in [(-15,13,6),(-8,18,7.28),(1,21,5.53),(10,17,7.92),(19,12,5.83)]:
        f.ball((x,y,1),r,"T")
    for x,y,r in [(-20,-2,6.15),(-11,-1,6.31),(13,-7,6.56),(20,-10,6.76)]:
        f.ball((x,y,8),r,"i")
    f.line([(-23,0),(-15,2),(-4,-1),(9,-3),(20,0)],13,[2.61,3.42,3.83,3.45,2.15],"I")
    f.line([(-15,-12),(-4,-9),(8,-12),(18,-13),(25,-10)],14,[1.97,3.79,3.77,3.06,1.67],"S")
    f.line([(-22,-20),(-15,-18),(-3,-20),(9,-19)],11,[1.51,2.73,2.69,1.57],"T")
    return f


INTENT = {
    "balloon_ray_bubble_arc":bubble_arc,
    "brass_crab_clamp_spray":clamp_spray,
    "baton_downbeat":downbeat,
    "whistler_whistle":whistle,
    "fog_whale_mist_breath":mist_breath,
    "fog_whale_tail_wave":tail_wave,
    "ink_puff_ink_splash":ink_splash,
}
STATUS = {
    "ballast":ballast,
    "light_pan":light_pan,
    "pitch_1":lambda:chime(1),
    "pitch_2":lambda:chime(2),
    "pitch_3":lambda:chime(3),
    "harbor_lit":lit,
    "lamplight":lamplight,
    "mist":mist,
}


def groups():
    return {"intent":list(INTENT), "status":list(STATUS)}


def build(out=OUT):
    for group,drawings in (("intent",INTENT),("status",STATUS)):
        folder = Path(out)/group
        folder.mkdir(parents=True,exist_ok=True)
        for key,draw in drawings.items():
            part = draw().part(turn=(0,-6,0))
            render_icon([part],pitch=6).save(folder/(key+".png"))


if __name__=="__main__":
    build()
