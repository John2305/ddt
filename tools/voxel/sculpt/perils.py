"""Relief icons for expedition penalties. Render with the common studio light."""
from pathlib import Path

from emblems import OUT, Form, X, Y, Z, heart, radial, render_icon, rotate, stone_ball


KEYS = ["scar", "plated", "closing", "misfire", "narrow", "toll", "volatile",
        "nameless", "shadow", "bleed", "calamity"]


def scar():
    f = Form()
    # A single reserve of warmth under an old dressing.
    heart(f,0,0,-2,22,"M")
    f.tint(Y < -9,"!")
    f.tint((abs(Y+8)<1.2)&(Z>0),"r")
    f.ball((-13,13,6),(4.43,2.34,2.1),"t")
    f.ball((-11.4,14,7.4),(2.43,1.37,1.46),"w")
    edge = [(-17,-4.8),(-17,4.8),(17,4.8),(17,-4.8)]
    f.plate(rotate(edge,35,(1,-.5)),9.2,3.7,"G",2.6)
    f.plate(rotate([(-5,-5),(-5,5),(5,5),(5,-5)],35,(1,-.5)),12,2.4,"w",1.94)
    for side in (-1,1):
        for x,y in ((10,-2.1),(10,2.1),(14,0)):
            i,j = rotate([(x*side,y)],35,(1,-.5))[0]
            f.ball((i,j,13),1.45,"E")
    return f


def plated():
    f = Form()
    # A shell stops dead against the first layer.
    rim = [(-19,14),(-10,16),(0,21),(10,16),(19,14),
           (18,1),(14,-10),(8,-17),(0,-22),(-8,-17),(-14,-10),(-18,1)]
    f.plate(rotate(rim,4,(-3,0)),0,7,"T",2.68)
    f.plate(rotate(rim,4,(-3,0),.84),4.1,4,"e",1.78)
    f.plate(rotate(rim,4,(-3,.5),.71),6.7,3,"P",1.63)
    f.plate([(-4,15),(-.9,7),(.2,-7),(-2.1,-15),(-5,-9),(-7,8)],9,3,"S",1.34)
    for x,y in ((-17,10),(-14,-3),(8,-4)):
        f.ball((x,y,9.3),1.94,"0")
    f.plate(radial(9.5,8,12.8,7,86,5.2),11,3,"X",1.1)
    stone_ball(f,17,15,13,8.49,"m","L")
    return f


def closing():
    f = Form()
    # Sand has almost run out. The two steps rise after the last grain.
    for s in (-1,1):
        f.line([(-18,s*21),(10,s*21)],0,3.58,"L")
        f.line([(-16,s*21),(8,s*21)],2.8,1.71,"0")
        f.plate([(x,y*s) for x,y in [(-16,17),(8,17),(6,11),(-2,0),(-6,0),(-14,11)]],
                0,6.4,"I",2.2)
        f.plate([(x,y*s) for x,y in [(-13,16),(5,16),(4,11),(-4,1),(-12,11)]],
                3.5,3,"m",1.36)
    f.line([(-4,9),(-4,-11)],5.8,1.32,"X")
    f.plate([(-12,-16),(-10,-12),(-4,-8),(1,-12),(4,-16)],6,3,"0")
    f.plate([(-9,10),(1,10),(-4,5)],6,2,"0")
    for y in (-13,1):
        f.line([(6,y),(15,y+8),(24,y)],10,3.52,"!" if y<0 else "L")
    return f


def misfire():
    f = Form()
    # The streak of the missed shot clears the top of the target.
    for i,(radius,ink) in enumerate(((17.85,"M"),(13.91,"w"),(9.98,"M"),(6.24,"w"),(3.11,"M"))):
        f.ball((-3,-9,-7+i*2),(radius,radius,5.74),ink)
    for i in (-1,0,1):
        f.line([(-23+abs(i)*7,20+5*i),(8,20+5*i)],4,[1.25,2.41],"0" if i else "!")
    stone_ball(f,15,20,4,8.05,"e","0")
    return f


def narrow():
    f = Form()
    # Only the two outer choices are still available.
    card = [(-8,-14),(-8,14),(8,14),(8,-14)]
    for s in (-1,1):
        pt = (s*15.6,-3)
        f.plate(rotate(card,-s*21,pt),-3,4.1,"y",2.15)
        f.plate(rotate(card,-s*21,pt,.9),-.5,2.66,"S",1.42)
        f.ball((s*17.94,-1,2.24),(4.02,6.13,2.65),"P",1.33)
    f.plate(rotate(card,0,(0,6)),6.24,4.38,"i",2)
    f.plate(rotate(card,0,(0,6),.92),8.54,3.61,"n",1.47)
    for s in (-1,1):
        f.line([(-6,6-8*s),(6,6+8*s)],12,3.24,"!")
    return f


def toll():
    f = Form()
    # A faceted relic changing hands.
    f.plate([(-26,-9),(-18,-4),(-10,-18),(-19,-24)],-3,9,"m",2.3)
    f.line([(-18,-5),(-11,-19)],1,2.24,"0")
    f.plate([(-15,-6),(-8,-4),(2,-8),(13,-7),(22,-1),(24,-3),(17,-13),
             (5,-19),(-10,-17)],0,7,"v",2.38)
    f.line([(-13,-8),(-6,-6),(2,-9),(7,-9)],4.6,[3.5,4.05,3.4,2.76],"w")
    f.line([(9,-10),(17,-6),(23,0)],.7,[4.1,3.81,2.86],"S")
    gem = [(-14,13),(-7,21),(8,21),(15,13),(1,-1)]
    f.plate(gem,2,6.1,"N",1.64)
    f.plate([(-14,13),(-7,21),(8,21),(14,13)],5,3,"^")
    f.plate([(-6,13),(0,20),(6,13),(1,1)],7,2,"%")
    f.line([(-7,18),(-3,18)],8,1.53,"w")
    for x in (-18,19):
        f.line([(x,14),(x*1.22,17)],5,1.68,"X")
    return f


def volatile():
    f = Form()
    blast = [(0,28),(6,15),(19,22),(16,9),(28,5),(18,-2),
             (25,-16),(10,-13),(4,-25),(-2,-17),(-17,-22),
             (-15,-11),(-28,-7),(-19,2),(-25,17),(-11,12),(-9,23)]
    f.plate(blast,-4,6,"!",1.64)
    f.plate(rotate(blast,0,(0,0),.79),.5,4,"X",1.68)
    f.ball((0,1.5,4),(15.9,13.5,4.63),"r")
    f.ball((0,1.5,8),(12.94,11.42,6.34),"w")
    f.ball((0,-9,8),(8.06,5.83,4.9),"v",3.7)
    for s in (-1,1):
        f.ball((s*5.5,2.35,13.1),(3.93,4.43,2.15),"j")
        f.line([(s*3,-14),(s*3,-10)],12.1,1.16,"r")
    f.ball((0,-4.5,13.4),(1.71,2.13,1.43),"j",1.34)
    return f


def nameless():
    f = Form()
    # A blank overhead plate and a pair of pointed ears below it.
    for s in (-1,1):
        f.line([(s*11,-7),(s*17,1),(s*18,4)],-2,[6.5,3.34,1.32],"h")
    f.ball((0,-10,0),(16.63,11.71,9.08),"q",2.31)
    for s in (-1,1):
        f.ball((s*6.34,-9,8),(2.64,3.84,2.15),"X")
    f.ball((0,15,0),(22.75,6.76,3.87),"i",5)
    f.ball((0,15,2.84),(20.81,4.73,2.28),"S",6)
    for x in (-16,16):
        f.ball((x,15,5.45),1.8,"P")
    f.line([(-8,6),(9,24)],7,3.34,"!")
    return f


def shadow():
    f = Form()
    # A pair of eyes surfaces in a pool of shadow.
    f.ring((0,-14,-5),23.48,2.75,"^",.36)
    f.ball((0,-14,-4),(21.88,7.93,3.52),"n")
    wisp = [(-15,-14),(-17,-3),(-14,8),(-7,16),(5,22),(2,13),
            (9,9),(14,15),(13,3),(17,-3),(13,-13),(6,-17),(-8,-13)]
    f.plate(wisp,0,6,"N",2.17)
    f.plate(rotate(wisp,0,(0,-2),.93),3.8,5,"m",1.48)
    f.ball((0,-3,6),(14.86,10.15,4.42),"j")
    for s in (-1,1):
        f.line([(s*4,-4),(s*9,0)],10.6,[2.03,2.88],"@")
    f.line([(-17,-14),(-12,-17),(-5,-17)],8,[1.38,2.41,1.4],"%")
    return f


def bleed():
    f = Form()
    f.line([(-3,23),(-3,12),(-3,-6)],0,[1.53,7.4,16.1],"M")
    f.ball((-3,-6,0),(16.03,16.16,15.73),"M")
    f.tint((Y<-11)&(Z>0),"r")
    f.line([(-10,-5),(5,-5)],15.2,3.05,"S")
    f.line([(-9,6),(-6,11)],8.15,[2.26,1.36],"t")
    f.line([(17,16),(17,8)],1,[1,5.14],"!")
    f.ball((16,-12,0),3.17,"!")
    return f


def calamity():
    f = Form()
    # Storm cloud with two falling shards and a split lightning stroke.
    for x,y,r in [(-14,8,10.3),(9,10,10.64),(20,6,6.98),(0,14,12.48)]:
        f.ball((x,y,0),r,"i")
    f.ball((0,5,0),(23.47,7.63,8.86),"f",3.2)
    f.ball((-5,13,3),10.16,"T")
    for s in (-1,1):
        f.ball((s*16,6,4),7.44,"P")
        f.line([(s*18,-6),(s*13,-15)],4,[2.9,1.6],"K")
    bolt = [(1,11),(-10,-6),(-1,-5),(-6,-26),(12,0),(4,-1),(10,11)]
    f.plate(bolt,12,4.7,"y",1.82)
    f.plate(rotate(bolt,0,(0,0),.8),15.11,2.35,"X",1.16)
    return f


def build(out=OUT/"curse"):
    out = Path(out)
    out.mkdir(parents=True,exist_ok=True)
    sculpts = (scar,plated,closing,misfire,narrow,toll,volatile,nameless,shadow,bleed,calamity)
    for key,make in zip(KEYS,sculpts):
        icon = render_icon([make().part(turn=(0,-5,0))],6)
        icon.save(out/(key+".png"))


if __name__ == "__main__":
    build()
