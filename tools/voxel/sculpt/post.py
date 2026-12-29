"""The messenger. A peaked cap, a weathered dispatch bag and five loose letters."""
from clay import Clay, X, Y, Z, R, TURN, ball, box, build, curve, pick, tube, write
import numpy as np


def portrait():
    face = Clay("head", (0, 19, 0), "body")
    skull = ball(0, 26.2, 0, 7.6, 7.4, 6.8, 3.15) & (Z < 6)
    face.add(skull & (abs(X) < curve(Y, (19.5, 3.6), (21, 6.4), (23, 7.6))), "s")
    cut = curve(X, (-8, 24), (-6, 27), (-4, 28), (-2, 26), (-1, 25),
                (0, 27), (2, 29), (4, 27.4), (6, 27), (8, 24))
    locks = 20.4 + 2.1 * np.sin(TURN * .21 + Y * .18)
    ink = pick(np.cos(TURN * .22 + Y * .20) + (Y-26)*.14, "j", -.35, "l", 1.3, "f")
    fringe = ball(0, 26.6, -.9, 8.7, 8, 8.1, 3.4)
    face.add(fringe & (Y > np.where(Z < 0, locks, cut)) & (Z < 7), ink)
    for s in [-1, 1]:
        face.add(ball(s*7.5, 23.6, -.4, 1.7, 2, 1.6), "s")
        face.paint((X*s > 8) & (Y < 24) & (Z > -1), "t")
        face.add(tube([(s*7.3, 28, 3), (s*7.7, 25, 2), (s*7, 22, 1.6)], [1.65,1.3,.6]), ink)
        face.add(tube([(s*7.6, 25, -3.6), (s*8.6, 22.5, -5), (s*9.8, 21.8, -5.8)],
                      [1.8,1.3,.55]), ink)
    face.picture(["kkk", "kwk", "kkk", "lkl"], -5, 26, z=5)
    face.picture(["kkk", "kwk", "kkk", "lkl"], 2, 26, z=5)
    face.picture(["tt........tt", ".....rr....."], -6,22)
    # The eyes sit on one plane, so the animated expressions cover both completely.
    lids = []
    for name, rows in [("glad", ["sss","sks","ksk","sss"]),
                       ("dizzy",["ksk","sks","ksk","sss"])]:
        lid = Clay(name,(0,24,6),"head",hidden=True)
        for x in [-5,2]:
            lid.picture(rows,x,26,z=6)
        lids.append(lid)
    cap = Clay("cap", (0,29,0), "head")
    dome = ball(0,30.8,0,10.2,5.9,9.4,3)
    welt = 29 + .21*Z
    cap.add(dome & (Y > welt - 1), pick(Y-.12*Z,"j",29,"e",33,"f"))
    cap.paint((Y < welt + .15), "l")
    cap.paint((Y < welt + 1.3) & (Y > welt + .15), "G")
    panel = abs(X) < .7
    cap.paint(panel & (Y > 33) | ((abs(X) > 6) & (abs(Z) < 1) & (Y > 31)), "e")
    cap.add(ball(0,36.8,-1,2,1.1,2), "e")
    cap.add((abs(X)>9) & (abs(X)<11) & (Z>0) & (Z<3) & (Y>28) & (Y<31), "L")
    brim = ball(0,30.4,7,9,1.25,6,2.5) & (Z>3)
    cap.add(brim, pick(Y, "l",30,"e")).paint(brim & (Z>11) & (Y>30),"f")
    cap.picture(["yyyyyyyy","yDwwwwDy","ywDwwDwy","ywwDDwwy","yyyyyyyy"], -4,35,z=9)
    cap.under(box(-4,3,30,35,6,8),"e")
    return [face, *lids, cap]


def uniform():
    body = Clay("body",(0,14,0))
    width = curve(Y, (7,6.4), (11,5.4), (14,4.7), (17,5.6), (20,3.7))
    coat = (abs(X/width)**3 + abs(Z/4.2)**3 < 1) & (Y>7) & (Y<20)
    body.add(coat,pick(Y,"o",8,"q",16,"u"))
    body.paint((abs(X)<1) & (Z>0),"o")
    for y in (9,12,15):
        body.picture(["L","z"],1,y+1,z=4)
    body.paint((Y > 8) & (Y < 9),"u")
    # Leather belt and shoulder strap go round the back too.
    body.add(coat & (abs(X-(Y-14)*1.04) < 1.2),"E")
    body.picture(["........FF",".......FF.","......FF..",".....FF...","....FF....",
                  "...LL.....","..FL......",".FF.......","FF........"], -6,18,z=4)
    body.add(ball(0,18.3,-.2,6.3,2.6,5.6,3.5), "v")
    body.paint((Y > 18) & (Z > 2), "w")
    body.add(ball(3.9,17.7,-4.6,2.6,2,2.4), "G")
    scarf = Clay("scarf",(4,18,-4),"body")
    scarf.add(tube([(4,18,-5),(6,16,-8),(8,16,-12),(10,13,-15)], [2,2.3,2,1.4]), "v")
    scarf.paint((Z < -12) & (Z > -14),"G")
    scarf.add(tube([(4,17,-5),(4,13,-7),(5,10,-8)], [1.7,1.6,1.4]),"w")
    pieces = [body,scarf]
    for s,side in [(-1,"r"), (1,"l")]:
        arm = Clay("arm_"+side,(4.8*s,17,0),"body")
        arm.add(tube([(s*5.6,17,.2), (s*7,14.5,1.8), (s*7.6,12.2,3.6)], [2.1,2,2.2]),
                pick(Y,"o",12,"u",13,"q",17,"u"))
        arm.under(ball(s*7.6,10.5,4.2,1.65,2,1.75,2.7),"s")
        arm.paint((Y>11) & (Y<12) & (abs(X)>8),"L")
        leg = Clay("leg_"+side,(s*2.6,9,0))
        leg.add(box(-5,4,1,9,-2,1) & (X*s>1), "n")
        leg.add((abs(X-s*3)<2) & (Z>-2) & (Z<curve(Y,(1,5),(2.5,4),(3.5,2))) & (Y>0) & (Y<6),
                pick(Y,"D",1,"E",4,"F",5,"D"))
        leg.paint((Z>2) & (Y>1),"F").paint((abs(X)>4) & (Z>0) & (Y>3) & (Y<5),"L")
        pieces.extend((arm, leg))
    return pieces


def satchel():
    # Broad side towards the camera, piping, patched corners and a folded flap.
    bag = Clay("bag",(-6,15,-2),"body")
    pouch = ball(-8.2,10.4,-3.4,3.6,4.6,6.8,5)
    bag.add(pouch,pick(Y,"D",7,"E",8,"x",12,"F"))
    bag.paint((abs(Z+3.4)>5) | (X > -6), "E")
    flap = ball(-11,11.6,-3.5,1.8,2.9,6.2,4)
    bag.add(flap, pick(Y,"E",10,"H",13,"x"))
    bag.picture_side(["..GGGGGGGG..",".G........G.","....EEEE....","....EyyE....","....yEEy....",
                      "....yyyy....",".....EE....."], -10,13,-13)
    bag.picture([".FFFF.",".FEEF.","..LL..","..EE.."],-11,12,z=3)
    bag.paint((Y < 8) & (abs(Z+3.5)>4), "G")
    bag.add(box(-10,-10,14,18,-8,-1),"v")
    bag.add(box(-9,-9,14,17,-6,1),"S")
    bag.add(box(-11,-11,14,17,-7,0),"w")
    bag.picture_side(["PwwwwwwP","wPwwwwPw","wwPwwPww","wwwMMwww"],-7,17,-11)
    bag.picture_side(["..MM....","..MM...."],-8,18,-10)
    return bag


def sling():
    # Elastic anchored to each prong. Its length along z tracks the draw.
    fork = Clay("fork",(-6,14,12),hidden=True)
    fork.add(tube([(-6,12,12),(-6,18,12)], (1.45,1.45)), "E")
    fork.paint(Y < 15,"H")
    for s in [-1,1]:
        fork.add(tube([(-6,17,12),(-6+s*3.8,20,12),(-6+s*4.5,23.4,12)], [1.4,1.25,1.2]),
                 pick(Y,"F",21,"L",23,"y"))
    band = Clay("band",(-6,23,12),"fork",hidden=True)
    for s in [-1,1]:
        band.add(tube([(-6+s*4.5,23,12),(-6,23,2)],(.87,.81)), "M")
    band.add(ball(-6,23,2,1.45,1.3,1.5),"y")
    return [fork,band]


def mail(i):
    c = Clay(f"mail_{i}",(0,0,0),hidden=True)
    c.picture(["wwwwwwww","PwwwwwwP","wPwwwwPw","wwPMMPww","wwwwwwww"], -4,2,z=0)
    c.picture(["wwwwwwMM","wwwwwwMM","wPPPwwww","wwwwwwww","wwPPPPww"], -4,2,z=-1)
    return c


def airplane():
    sheet = Clay("paper",(0,0,0))
    # The ridge at y=0 is the seat. Leave the triangular gap between the tails.
    z = Z + 24
    half = (51-z)*.37
    span = (z >= 0) & (z < 51) & (abs(X) < half) & (z+1 > (half-abs(X))*.55)
    wing = span & (abs(Y+.9-.17*abs(X)) < 1.05)
    sheet.add(wing, "w")
    fold = span & (abs(X)<1.5) & (Y<0) & (Y > -8+z*.135)
    sheet.add(fold,"T")
    sheet.paint(wing & (abs(X)<2.4),"v")
    sheet.paint(wing & (abs(X) > half-1.6), "I")
    sheet.paint(wing & (abs(X)>half-1.6) & ((z//3)%2==1),"M")
    # Cancellation mark and address rules on the exposed wing.
    radius = np.hypot(abs(X)-9.2,Z+12.5)
    sheet.paint(wing & (((radius>3) & (radius<4.5)) | (radius<1.65)), "M")
    sheet.paint(wing & (abs(X)>4) & (abs(X)<10) & (Z>-7) & (Z<4) &
                ((Z+np.sin(X)+8)%3 < 1.1), "P")
    for k in range(2):
        sheet.paint(fold & (Y < -2) & (Y > -5) & (abs(Z+11-4*k)<1.1),"P")
    sheet.paint(fold & (Y<-2) & (abs(Z)<2),"M")
    return build("plane",[sheet],"Folded letter. Nose +z. Seat and rider share the same origin.")


if __name__ == "__main__":
    parts = [*uniform(), *portrait(), satchel(), *sling(), *map(mail,range(5))]
    write(build("post",parts,"A messenger with a patched leather bag. The sling and letters appear in clips."))
    write(airplane())
