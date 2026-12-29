"""Five supply cases, a tethered balloon and the three wearable status effects."""
from pathlib import Path

import numpy as np
from clay import ASSETS, Clay, X, Y, Z, R, TURN, ball, box, build, curve, pick, tube, write

ROOT = Path(ASSETS)
CASES = ("heal", "plane", "damage", "stamina", "shield")


def emit(name, parts, note, motion):
    write(build(name, parts, note))
    (ROOT / "anim" / (name+".txt")).write_text(motion.strip()+"\n", encoding="utf-8", newline="\n")


def stroke(part, points, radius, ink):
    part.add(tube(points, [radius] * len(points)), ink)


def case(kind):
    # Handle shapes, lid profiles and materials differ even in silhouette.
    body = Clay("case", (0, 0, 0))
    badge = Clay("badge", (0, 7, 7), "case")
    inlay = Clay("inlay", (0, 7, 7), "badge")
    if kind == "heal":
        stroke(body, [(-4,13,0),(-4,16,0),(4,16,0),(4,13,0)], 1.4, "g")
        body.add(ball(0,7,0,8,7,5.8,5), "u")
        body.paint((Y < 2) | (Y > 11), "q")
        body.paint((abs(X)>6) & (Y>3) & (Y<9), "h")
        body.paint((abs(X)>5) & (Y>9) & (Y<12), "G")
        body.paint((Y>11) & (Y<13) & (abs(X)<5), "R")
        badge.add(box(-6,5,5,8,5,7) | box(-2,1,1,12,5,7), "w")
        badge.paint(Z>6, "S")
    elif kind == "plane":
        body.add(ball(0,7,0,8,7,5.8,6), "P")
        body.paint((Y<2) | (Y>11), "e")
        body.paint((abs(X)>6) & (abs(Z)<5), "I")
        body.paint((abs(X)>6) & (abs(Z)<5) & ((Y+Z)%6<3), "M")
        body.paint((Y>12) & (abs(X)<2),"v")
        body.paint((Y>12) & (abs(X)<2) & ((X+Z)%6<3),"M")
        # Folded letter in relief. A blue shadow separates the two wings.
        wing = (Z>=5) & (Z<8) & (X>=-7) & (X<=7) & (Y<13)
        badge.add(wing & (Y<11+.30*X) & (Y>5.2+.1*abs(X+2)) & (Y>7.5+.82*X),"w")
        badge.add(wing & (X>-4) & (Y>3.6+.93*X) & (Y<=7.5+.82*X), "I")
        lower = (Z>=7) & (Z<10) & (Y<13) & (Y>2+.5*abs(X-3))
        inlay.add(lower & (Y<6+.95*X) & (Y>4*X-13), "S")
    elif kind == "damage":
        body.add(ball(0,6.5,0,7.8,6.5,5.8,7), "D")
        body.paint((Y<2) | (Y>11), "F")
        body.paint((abs(X)>5) & (abs(Z)>2), "H")
        body.paint((abs(X)>5) & (Y<3), "D")
        body.paint((abs(X)>5) & (Y>10), "z")
        for s in (-1,1):
            stroke(body, [(s*5,11,-4),(s*5,14,-4),(s*5,14,4),(s*5,11,4)], 1.3, "y")
        fire = (abs(X - curve(Y, (8,0),(12,1),(16,-1))) < curve(Y,(2,2),(4,4.5),(7,5),(11,3),(17,1)))
        flame = fire & (Y>2) & (Y<16) & (Z>5) & (Z<8)
        badge.add(flame, "c")
        stroke(badge, [(-4,6,6),(-5,11,6)], 1.35, "c")
        inlay.add(ball(0,6.2,8,3.05,3.6,1.6,2), "X")
        stroke(inlay, [(0,7,8),(1,10,8)], 1.2, "y")
        inlay.paint((abs(X)<1.7) & (Y<6) & (Z>8), "W")
    elif kind == "stamina":
        body.add(ball(0,7,0,7.7,7,5.9,4), "N")
        body.paint((Y<2) | (Y>11),"m")
        body.add(ball(0,14,0,3.6,2.3,3.2,4), "L")
        body.paint(Y>15,"y")
        body.paint((abs(X)>6) & (Y>3) & (Y<11) & (abs(Z)<3), "I")
        # Lightning bolt with a horizontal jump at its midpoint.
        stripe = ((Y>=7) & (Y<14) & (abs(X-(Y-10)*.68+1)<2.2))
        stripe |= (Y>=1) & (Y<8) & (abs(X-(Y-5)*.72-1)<2)
        stripe |= (Y>=6) & (Y<9) & (abs(X)<4.4)
        badge.add(stripe & (Z>5) & (Z<9),"y")
        badge.paint((Y>7) & (Z>7),"X")
    else:
        body.add(ball(0,7,0,8,7,6,5), "n")
        body.paint((Y<2) | (Y>11), "f")
        body.paint((abs(X)>5) & (abs(Z)<5), "T")
        body.add((abs(X)>4) & (abs(X)<8) & (abs(Z)<5) & (Y>11) & (Y<15),"i")
        field = (abs(X) < curve(Y, (1,1),(4,4),(8,6),(12,6))) & (Y>1) & (Y<14-.32*abs(X))
        badge.add(field & (Z>4) & (Z<8), "S")
        field &= (abs(X) < curve(Y, (3,0),(6,3),(9,4))) & (Y>3) & (Y<12-.32*abs(X))
        inlay.add(field & (Z>7) & (Z<10), pick(X,"K",0,"J"))
    if kind == "heal":
        rest = """clip idle
length 360
loop
key 0
  badge rot 0 0 0
key 360 linear
  badge rot 0 0 -360

clip still
length 1
loop
key 0
  badge rot 0 0 0"""
    else:
        rest = """clip idle
length 96
loop
key 0
  badge pos 0 0 0
key 48
  badge pos 0 0 0.35"""
    parts = [body,badge] + ([inlay] if inlay.full.any() else [])
    emit("box_"+kind,parts,"Supply case. Front +z. Anchor at bottom centre.",rest + """

clip enter
length 18
key 0
  root scale 0.04
key 8 out
  root scale 1.07 1.17 1.07
key 12
  root scale 1.08 0.87 1.08
key 18
  root scale 1

clip break
length 20
key 0
  case scale 1 pos 0 0 0
  badge pos 0 0 0
key 4
  case scale 1.1 0.79 1.1
key 10 out
  case scale 0.9 1.13 0.9 pos 0 3 0
  badge pos 0 2 1
key 20 in
  case scale 0.01 pos 0 22 0
  badge pos 0 3 1""")


def balloon():
    tether = Clay("tether",(0,13,0))
    for s in (-1,1):
        stroke(tether, [(s*5,13,0),(s*2,21,0),(0,25,0)], 1.05, "G")
    bag = Clay("bag",(0,24,0),"tether")
    bag.add(ball(0,34,0,8,9.6,8), "c")
    bag.add((Y>24) & (Y<31) & (R<(Y-24)*.92+2),"c")
    bag.paint(np.cos(np.radians(TURN)*3.0)<-.2,"v")
    bag.paint((abs(X+3)<1.7) & (Z>4) & (Y>36) & (Y<40),"w")
    bag.add(ball(0,24,0,2.5,1.7,2.5), "y")
    bag.add(ball(0,43,0,2.3,1.7,2.3), "H")
    emit("balloon",[tether,bag],"Use at the case origin. The line is anchored to the lid.","""
clip idle
length 120
loop
key 0
  tether rot 0 0 -7
  bag rot 0 -6 3 scale 1
key 34
  bag scale 1.04 0.98 1.04
key 60
  tether rot 0 0 7
  bag rot 0 6 -3 scale 1
key 96
  bag scale 0.98 1.03 0.98

clip enter
length 18
key 0
  root scale 0.04
key 8 out
  root scale 1.07 1.17 1.07
key 12
  root scale 1.08 0.87 1.08
key 18
  root scale 1

clip break
length 20
key 0
  tether pos 0 0 0 scale 1
  bag scale 1
key 4
  tether pos 0 -2 0
  bag scale 1.13
key 9 out
  bag scale 0.01
key 20 in
  tether pos 0 8 0 scale 0.01
""")


def cage():
    base = Clay("roots",(0,0,0))
    angle = np.radians(TURN)
    twist = 2.6 + np.sin(5*angle)
    base.add((np.hypot(R-17,Y-twist)<2.25) & (Y>0),"E")
    base.add((np.hypot(R-17,Y-4+np.sin(5*angle))<1.6) & (Z>-3),"B")
    # An open sightline between the two foreground ribs keeps both eyes visible.
    crown = Clay("knot",(0,43,0),"roots")
    crown.add(ball(0,45,0,6.2,3.4,5.0),"A")
    crown.add((np.hypot(R-4.7,Y-46)<1.5),"C")
    for s in (-1,1):
        stroke(crown,[(0,47,0),(s*5,50,0),(s*9,51,0)],1.35,"B")
        crown.add(ball(s*8,51,0,4.4,2.2,3), "C")
    crown.add(ball(0,49,0,3.3,5.7,3.3),"N")
    crown.paint((Y>51)&(abs(X)<3),"O")
    parts = [base,crown]
    for s,side in [(-1,"left"),(1,"right")]:
        half = Clay(side,(s*15,2,0),"roots")
        for i,(x,z) in enumerate([(10,14),(17,0)]):
            points = [(s*x,3,z),(s*(x+2),12,z),(s*x,24,z),(s*(x+1),34,z),
                      (s*x*.75,40,z*.67),(s*2,45,z*.24)]
            half.add(tube(points,[2.35,2,1.7,1.8,2.1,1.9]),"A" if i else "B")
            v = [(a-s*1.25*(-1)**j,b,c+1.25) for j,(a,b,c) in enumerate(points)]
            stroke(half,v,1.23,"C" if not i else "B")
        for h,a in [(23,18),(34,17)]:
            half.add(tube([(a*s,h,0),((a+5)*s,h+4,0)],(2.4,1.05)),"N")
            half.paint((abs(X)>21) & (Y>h),"O")
        for y in [11,32]:
            half.add(ball(14*s,y,15,3.3,1.75,1.8),"C")
        parts.append(half)
    emit("cage",parts,"Living prison. Paired ribs grow from the root ring and meet above the captive.","""
clip idle
length 90
loop
key 0
  left rot 0 0 1
  right rot 0 0 -1
  knot rot 0 -7 0
key 45
  left rot 0 0 -0.8
  right rot 0 0 0.8
  knot rot 0 7 0

clip enter
length 28
key 0
  roots scale 0.1
  left scale 1 0.04 1 rot 0 0 15
  right scale 1 0.04 1 rot 0 0 -15
  knot scale 0.01
key 8 out
  roots scale 1
key 20 out
  left scale 1 rot 0 0 2
  right scale 1 rot 0 0 -2
  knot scale 0.01
key 24
  knot scale 1.2
  left rot 0 0 -2
  right rot 0 0 2
key 28
  knot scale 1
  left rot 0 0 0
  right rot 0 0 0

clip break
length 22
key 0
  roots scale 1
  left rot 0 0 0 scale 1
  right rot 0 0 0 scale 1
  knot pos 0 0 0 scale 1
key 8 out
  left rot 0 0 29 scale 0.84
  right rot 0 0 -29 scale 0.84
  knot pos 0 6 0 scale 0.68
key 12
  roots scale 1
key 22 in
  left rot 0 0 70 scale 0.01
  right rot 0 0 -70 scale 0.01
  knot pos 0 14 0 scale 0.01
  roots scale 0.01
""")


def ice_block():
    # Clear regions are holes in the mesh. No sorting or alpha texture needed.
    floor = Clay("base",(0,0,0))
    edge = np.maximum(np.maximum(abs(X),abs(Z)*1.25),(abs(X)+abs(Z))/1.42)
    floor.add((edge>15)&(edge<19.7)&(Y>=0)&(Y<5.3)&(Z>0),pick(Y,"J",2,"I",4,"K"))
    lid = Clay("lid",(0,42,0))
    lid.add((edge>14.8)&(edge<19.7)&(Y>=40)&(Y<44)&(Z>0),pick(Y,"I",42,"S"))
    for x,h in [(-14,10),(-8,6),(5,5),(10,9),(15,6)]:
        lid.add(tube([(x,42,10),(x+x*.18,42+h,10)],(3.3,1)),"I")
    lid.paint(Y>48, "K")
    for x in (-11,9):
        lid.add(tube([(x,42,13),(x+1,35,13)],(2.4,.95)),"K")
    parts=[floor,lid]
    for s,side in [(-1,"left"),(1,"right")]:
        wall = Clay(side,(17*s,20,0))
        xx = X*s
        wall.add((edge>=16.5)&(edge<19.5)&(Y>2)&(Y<42)&(xx>12)&(Z>3),
                 pick(Z,"J",7,"I",12,"K"))
        wall.paint((Z>4)&((Y-xx*.8-s*Z*.4)%19<4),"S")
        wall.add(tube([(s*16,5,7),(s*23,20,6)],(4,1.2)),"I")
        wall.add(tube([(s*13,3,11),(s*10,14,14)],(4,1.35)),"I")
        wall.paint((abs(X)>18) & (Y<12), "J")
        stroke(wall,[(s*18,29,6),(s*11,33,14)],1.4,"S")
        parts.append(wall)
    crest = Clay("crystal",(0,8,18))
    for a in np.deg2rad([30,90,150]):
        r = 7.8*np.cos(a)
        y = 7.8*np.sin(a)
        stroke(crest,[(-r,8-y,18),(r,8+y,18)],1.3,"S")
        for s in [-1,1]:
            for d in [-1,1]:
                tip = (s*r*.88-y*d*.24,8+s*y*.88+r*d*.24,18)
                stroke(crest,[(s*r*.58,8+s*y*.58,18),tip],1.07,"I")
    crest.add(ball(0,8,18,2.8,2.8,2.8),"K")
    parts.append(crest)
    emit("ice_block",parts,"Clear ice shell with a crystalline seal. Anchor at the captive's feet.","""
clip idle
length 96
loop
key 0
  crystal scale 0.92 rot 0 0 -3
key 48
  crystal scale 1.05 rot 0 0 3

clip enter
length 22
key 0
  root scale 0.9 0.02 0.9
  crystal scale 0.01
key 14 out
  root scale 1.04 1.03 1.04
  crystal scale 0.5
key 18
  crystal scale 1.24
key 22
  root scale 1
  crystal scale 0.92

clip break
length 22
key 0
  crystal scale 1
  base scale 1
  lid scale 1 pos 0 0 0 rot 0 0 0
  left scale 1 pos 0 0 0 rot 0 0 0
  right scale 1 pos 0 0 0 rot 0 0 0
key 4
  crystal scale 1.21
  base scale 1.03
key 10 out
  left pos -10 5 1 rot -12 15 32
  right pos 10 3 -1 rot 11 5 -26
  lid pos 0 7 0 rot 24 0 -7
  crystal scale 0.01
key 22 in
  left scale 0.01 pos -18 -15 4 rot -32 83 96
  right scale 0.01 pos 19 -15 4 rot 37 72 -84
  lid scale 0.01 pos 7 -3 0 rot 51 32 35
  base scale 0.01
""")


def shield():
    field = Clay("shell",(0,21,0))
    pearl = Clay("pearl",(0,8,15),"shell")
    # Gilded rim and swept side wings curve away from the face.
    for s in (-1,1):
        ribbon=[(0,45,0),(s*11,42,0),(s*21,39,0),(s*21,25,1),
                (s*18,15,4),(s*12,9,8),(0,4,15)]
        stroke(field,ribbon,1.75,"y")
        liner=[(x*.91,21+(y-21)*.87,z-.3) for x,y,z in ribbon]
        stroke(field,liner,1.35,"K")
        for j in range(3):
            field.add(tube([(20*s,27-j*4,1),((29-j*2)*s,32-j*5,0)],(2.35,1.16)), "S")
        field.add(ball(20*s,37,1,2.5,2.7,2.6),"w")
    emblem = (abs(X)<curve(Y,(2,1),(5,4),(8,5.5))) & (Y>=2) & (Y<13-.34*abs(X))
    pearl.add(emblem & (Z>=13) & (Z<17),"y")
    inner=(abs(X)<curve(Y,(4,1),(7,3.3))) & (Y>=4) & (Y<11-.34*abs(X))
    pearl.add(inner & (Z>=16) & (Z<19), pick(X,"K",0,"J"))
    emit("shield",[field,pearl],"Gilt shield. Open face with stepped wing guards.","""
clip idle
length 108
loop
key 0
  shell scale 1
  pearl scale 1
key 54
  shell scale 1.05
  pearl scale 1.1

clip enter
length 20
key 0
  shell scale 0.01
  pearl scale 0.01
key 11 out
  shell scale 1.1
  pearl scale 1.3
key 20
  shell scale 1
  pearl scale 1

clip break
length 18
key 0
  shell scale 1
  pearl scale 1
key 5
  shell scale 1.09
  pearl scale 1.15
key 10
  pearl scale 0.01
key 18 in
  shell scale 0.01 0.01 0.01
""")


def icons():
    from preview import actor, fitted
    folder = ROOT.parent / "icons" / "box"
    folder.mkdir(parents=True, exist_ok=True)
    for kind in CASES:
        parts = actor("box_"+kind, turn=16)
        icon = fitted(parts,256,256,pitch=13,ss=4,pad=.98)
        icon.save(folder / (kind+".png"))


if __name__ == "__main__":
    for k in CASES:
        case(k)
    balloon()
    cage()
    ice_block()
    shield()
    icons()
