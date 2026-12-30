"""Brass, velvet, inlaid wood and playing cards for the felt table."""
from math import pi, sin, cos

import numpy as np

from forms import COORD, Form, save


X,Y,Z = COORD
R = np.hypot(X,Z)
SUITS = {
    # ink, masonry, eaves, trim
    "spade":   ("j","e","m","i"),
    "heart":   ("M","r","M","t"),
    "diamond": ("b","E","x","L"),
    "club":    ("o","g","q","h"),
}


def prop(name, f, origin="Ground centre"):
    save("card_"+name, [f], origin+". Face +Z.")


def box(f, ink, center, radius, power=7):
    return f.orb(ink,center,radius,power)


def suit_shape(kind, x, y):
    """Local coordinates range from -1 to +1 around the centre of the pip."""
    if kind == "diamond":
        return abs(x)+abs(y)*.84 < .91
    if kind in ("spade","heart"):
        h = -y if kind=="spade" else y
        c = -.19 if kind=="spade" else .11
        lobes = (abs(x)-.45)**2+(h-.28-c)**2 <= .476**2
        tip = (h<.24+c) & (h>-.94+c) & (abs(x)<(h+.94-c)*.87)
        if kind=="heart":
            return lobes | tip
        stem = (y<.11) & (y>-.99) & (abs(x)<.21+.46*np.maximum(-y-.45,0))
        return lobes | (tip & (y<1.06)) | stem
    dots = ((abs(x)-.5)**2+(y+.12)**2<.49**2) | (x*x+(y-.5)**2<.51**2)
    stem = (y<.18) & (y>-.99) & (abs(x)<.22+.39*np.maximum(-y-.45,0))
    return dots | stem


def cards():
    # Same trimmed stock, pivots and thickness for the front and back.
    stock = (abs(X)<9) & (abs(Y)<14) & (abs(X)+abs(Y)<22.25) & (abs(Z)<1)
    f = Form().mark("w",stock)
    f.mark("M",suit_shape("heart",X/6.72,Y/6.81),paint=True)
    for s in (-1,1):
        corner = suit_shape("heart",(X+5*s)/2.53,(Y-10*s)*s/2.48)
        f.mark("M",corner,paint=True)
    prop("face",f,"Card centre, 18 by 28 by 2. Roll 90 degrees for a bridge")
    f = Form().mark("v",stock)
    f.mark("m",(abs(X)<7.5)&(abs(Y)<12.5),paint=True)
    f.mark("P",(abs(X)<6.3)&(abs(Y)<11.5),paint=True)
    frame = abs(X)+.61*abs(Y)
    f.mark("e",((frame<6.4)|(frame>9)) & (abs(X)<7.5) & (abs(Y)<12.5),paint=True)
    f.mark("L",((frame>=5)&(frame<6.4))|(abs(X)+.77*abs(Y)<3.17),paint=True)
    prop("back",f,"Card centre, 18 by 28 by 2. Roll 90 degrees for a bridge")


def lamp():
    f = Form()
    f.ring("E",(0,-4,0),2.92,1.31)
    f.line("z",(0,-6,0),(0,-14,0),1.67)
    f.ring("L",(0,-11,0),3.08,1.24,1)
    f.orb("H",(0,-14,0),(5.27,3.63,5.27),3)
    radius = np.interp(Y,[-26,-24,-22,-18,-16,-13],[18,18,17,12,8,5])
    f.mark("z",(R<radius)&(Y>=-26)&(Y<-13))
    rib = np.cos(12*np.arctan2(Z,X))
    f.mark("H",rib>.52,paint=True)
    f.mark("L",(R>radius-2.4)&(rib>.92),paint=True)
    f.ring("y",(0,-23,0),16.9,1.33,1)
    f.ring("E",(0,-25,0),17.42,1.43,1)
    f.orb("0",(0,-27,0),(16.54,2.31,16.54),5)
    f.orb("X",(0,-27,0),(10.64,6.43,10.64))
    f.orb("W",(0,-29,0),(8.1,5.12,8.1))
    for a in np.arange(8)*pi/4:
        f.orb("0",(15*cos(a),-21,15*sin(a)),1.48)
    prop("lamp",f,"Hanging point above the brass shade")


def cabinet():
    f = Form()
    for side in (-1,1):
        box(f,"D",(side*13,4,0),(2.4,4,5))
    box(f,"D",(0,22,0),(16,17,6))
    box(f,"l",(0,28,5),(13.91,10.2,2.3))
    for y in (6,17,27,39):
        box(f,"E",(0,y,1),(17.82 if y in (6,39) else 15.45,1.63,7.31))
    for s in (-1,1):
        box(f,"E",(s*7.04,11.7,6),(6.5,4.61,1.4))
        f.orb("z",(s*4,12,8),1.54)
        box(f,"F",(s*15,23,5),(1.22,14.94,1.68))
    for x,h,ink in [(-11,6,"g"),(-8,5,"f"),(-5,7,"r"),(-2,6,"i")]:
        box(f,ink,(x,18+h*.5,6),(1.37,h*.5,1.36))
        f.line("G",(x,20,7),(x+1,20,7),.82)
    for x,y,ink in [(6,21,"g"),(3,32,"P"),(-8,32,"E")]:
        f.orb(ink,(x,y,5.8),(3.21,3.34,2.01),2.83)
        f.line("G",(x,y+2,5.8),(x,y+4.67,5.8),1.37)
    box(f,"z",(0,40,0),(17,1,6.47))
    prop("cabinet",f)


def window():
    f = Form()
    u = np.hypot(X,np.maximum(0,Y-27))
    shape = (Y>=1)&(u<18)&(abs(Z)<2.1)
    f.mark("e",shape)
    f.mark("m",(u<15)&(Y>3),paint=True)
    f.mark("f",(u<13)&(Y>20),paint=True)
    f.mark("i",((X+6)**2+(Y-28)**2<5.94**2)&((X+4)**2+(Y-30)**2>5.43**2),paint=True)
    f.line("D",(0,2,2),(0,43,2),1.12)
    for y in (14,27):
        f.line("D",(-15,y,2),(15,y,2),1.12)
    for s in (-1,1):
        f.path("z",[(s*16,2,2),(s*16,28,2),(s*14,36,2),(s*8,41,2),(0,43,2)],1.33)
        f.path("r",[(s*16,5,4),(s*15,18,4),(s*15,29,4),(s*11,38,4),(s*6,43,4)],
               [5.1,3.75,4.31,5.87,4.22])
        f.path("M",[(s*13,3,6),(s*16,16,6),(s*12,29,6),(s*6,37,6),(0,40,6)],
               [1.62,1.67,2.06,2.48,2.11])
        f.line("G",(s*12,15,8),(s*19,17,7),1.55)
        f.line("L",(s*13,15,8),(s*11,10,8),1.33)
    box(f,"E",(0,1.5,2),(21.36,1.52,5.66))
    f.orb("z",(0,43,4),(4.27,3.7,2.67))
    prop("window",f)


def skyline():
    f = Form()
    # Receding silhouettes alternate peaked roofs and gaps under leaning cards.
    for x,h in [(-28,10),(-17,17),(-4,23),(10,13),(23,18)]:
        w = 4.5+h*.09
        box(f,"l",(x,h*.5,0),(w,h*.5,3.2))
        box(f,"e",(x,h,0),(w+1.51,1.44,3.78))
        for j in range(0,h//9):
            f.line("f",(x-2,4+7*j,3),(x-2,6+7*j,3),1.07)
        for s in (-1,1):
            f.line("e",(x+s*(w-1),h,0),(x,h+10,0),1.68)
        f.orb("i",(x,h+10,0),1.4)
    box(f,"l",(0,1.51,0),(34.66,1.52,4.27))
    prop("skyline",f)


def palace(suit):
    ink,wall,tile,trim = SUITS[suit]
    f = Form()
    # Open entrance, flanking turrets, a gilt arcade and a high suit crest.
    box(f,wall,(0,13,0),(14.31,13,6.24))
    box(f,trim,(0,15,5),(15.36,1.68,2.53))
    box(f,tile,(0,25,0),(15.87,2.14,7.28))
    for s in (-1,1):
        x = s*16
        box(f,wall,(x,11,0),(5.23,11,5.82))
        box(f,tile,(x,21,0),(6.4,1.95,6.15))
        for y in (5,12):
            f.line("L",(x,y,5.5),(x,y+2.15,5.5),1.29)
        f.line(trim,(x+s*3.4,1.5,5),(x+s*3.4,20,5),1.19)
        f.line("z",(x-5,21,6),(x+5,21,6),1.25)
        if suit=="heart":
            f.orb(tile,(x,25,0),(6.5,6.53,5.71))
            f.line("L",(x,29,0),(x,33,0),1.23)
        elif suit=="club":
            for dx in (-3,3):
                f.orb(tile,(x+dx,24,0),(3.6,3.82,4.01))
            f.orb(trim,(x,29,0),3.68)
        elif suit=="diamond":
            f.mark(tile,(abs(X-x)+abs(Y-27)*.8+.53*abs(Z)<6.6))
            f.line("L",(x,27,5),(x,34,0),1.11)
        else:
            f.line(tile,(x,22,0),(x,35,0),6.26,1.41)
            f.line(trim,(x,22,5),(x,35,0),1.25)
        f.orb("G",(x,22,0),1.7)
    box(f,trim,(0,1,0),(22.12,1,6.02))
    arch = np.hypot(X,np.maximum(Y-6,0))
    f.mark("z",(arch<7.82)&(Z>4),paint=True)
    f.mark(".",(arch<5.35)&(Y>=0)&(abs(Z)<9))
    f.orb("z",(0,27,4),(12.51,13.11,5.72))
    f.orb("v",(0,27,6),(10.96,11.54,4.8))
    f.mark(ink,suit_shape(suit,X/8.41,(Y-27)/8.31)&(Z>5),paint=True)
    box(f,"z",(0,39,0),(8.54,2.1,3.5))
    for x,h in [(-7,44),(0,47),(7,44)]:
        f.line("L",(x*.64,38,0),(x,h,0),3.3,1.42)
        f.orb("y",(x,h,0),1.97)
    prop("palace_"+suit,f)


def table():
    f = Form()
    # Tilted cards in pairs. Let a little of each face show through the stack.
    for cx,cy in [(-10,0),(10,0),(0,16)]:
        for s in (-1,1):
            height = Y-cy
            t = Z*s
            span = X-cx-s*(8.8-.572*height)-.68*Z
            side = (height>0)&(height<14.4)&(abs(t)<5.8)&(abs(span)<1.33)
            f.mark("v",side)
            field = side & (abs(t)<4.9)&(height>1)&(height<13)
            f.mark("r" if s>0 else "P",field)
            f.mark("G",field & (abs(Z)+.67*abs(height-7)<2.45))
    box(f,"v",(0,15,0),(19.43,1.21,6.17))
    f.mark("M",(Y>14)&(Y<15)&(abs(Z)>3.6),paint=True)
    prop("house",f)
    f = Form()
    for i in range(6):
        ink = ["m","m","M","P","P","M"][i]
        radius = np.hypot(X,Z)
        rim = (radius<8.8)&(Y>=3.99*i)&(Y<3.99*i+4)
        wedge = np.cos(8*np.arctan2(X,Z)+i*.9)>.28
        f.mark(ink, rim)
        f.mark("v", rim & wedge & (radius>6.5))
        f.mark("D", rim & (Y<3.99*i+1))
    f.ring("G",(0,23,0),5.16,1.22,1)
    prop("chips",f)
    f = Form()
    # Three marked faces in an open mahogany card box.
    for i,(s,kind) in enumerate([(-1,"spade"),(1,"heart"),(0,"diamond")]):
        angle = pi*s/4.75
        top = 20 if s!=0 else 21
        u = X*cos(angle)-(Y-4)*sin(angle)
        v = X*sin(angle)+(Y-4)*cos(angle)
        q = (abs(u)<6.7)&(v>=0)&(v<top)&(abs(Z-2.75*i+3)<1.21)
        f.mark("v",q)
        f.mark(SUITS[kind][0],q & suit_shape(kind,u/4.2,(v-top+5.6)/4.2))
    box(f,"E",(0,4.5,-4),(12.7,4.5,1.66))
    box(f,"F",(0,5,5),(12.7,5,1.67))
    for s in (-1,1):
        box(f,"E",(12*s,4.5,0),(1.86,4.5,6.15))
    f.line("G",(-12,9,6),(12,9,6),1.24)
    f.orb("E",(0,5,7),(4.2,3.14,1.3))
    f.orb("L",(0,5,8),(2.67,1.92,1.33))
    prop("deck",f)
    f = Form()
    f.mark("z",(np.hypot(X,Y)<7.78)&(abs(Z)<2))
    f.ring("L",(0,0,1),6.47,1.26)
    f.mark(".",(abs(X)+.81*abs(Y)<3.48)&(abs(Z)<4))
    prop("token",f,"Inset centre")
    f = Form()
    f.mark("0",(abs(X)+.65*abs(Y)<2.43)&(abs(Z)<1))
    prop("confetti",f,"Floating mote centre")


def build():
    cards()
    lamp()
    cabinet()
    window()
    skyline()
    for kind in SUITS:
        palace(kind)
    table()


if __name__ == "__main__":
    build()
