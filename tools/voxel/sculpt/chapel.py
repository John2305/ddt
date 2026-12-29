"""A travelling choir and its armoured doorkeeper. Face 52 degrees right."""
from pathlib import Path
from forest import ASSETS, Figure, X, Y, Z, A, SIDES, bend, pose, rise, size, gait


def boots(f, guard):
    feet=[]
    for s,label in SIDES:
        foot="boot_"+label
        p=f.part(foot,(3*s,3,0))
        p.orb("e" if guard else "r",3*s,2.15,1,2.45,2.2,3.55,3)
        p.orb("i" if guard else "H",3*s,4,0,2.3,2.3,2.1,3)
        p.paint("j",Y<1)
        if guard:
            p.paint("L",(Y>1)&(Z>3))
        feet.append((s,foot))
    # With two decimals the quarter step projects to (1.75, 2.24).
    c=f.clip("walk",32 if guard else 24,True,stride=11.37)
    gait(c,feet,11.37,2.7 if guard else 2.25)
    for j in range(5):
        tick=j*c.end//4
        lean=[0,-1,0,1,0][j]
        c.key(tick,body=pose((0,lean*5,lean*4),(0,abs(lean)*1.12,0)),
              head=bend(3*abs(lean),-lean*7,-lean*1.6))
        if guard:
            c.key(tick,hammer=bend(lean*13),shield=rise(-abs(lean)*.4,lean*.9),
                  plume=bend(lean*15))
        else:
            c.key(tick,book=bend(-8*abs(lean)),hood=bend(-lean*8))
    c=f.clip("hurt",23)
    c.key(4,"out",body=pose((-17,9,3),(0,-1,-1.8)),head=bend(-14,-10))
    c.key(10,body=bend(7,-6,-3),head=bend(6))
    c.key(16,body=bend(-4))
    if guard:
        c.key(4,shield=pose((9,-13,0),(0,1,1)),hammer=bend(18))
        c.key(9,plume=bend(-37))
    else:
        c.key(5,book=bend(26),eyes=size((1,.19,1)),hood=bend(-50))
    c=f.clip("down",43)
    c.key(6,body=bend(-8),head=bend(-9))
    c.key(22,"in",body=pose((-89,4,8),(0,2,-4)),head=bend(6))
    c.key(29,"out",body=pose((-71,4,8),(0,2.6,-4)))
    c.key(38,"in",body=pose((-88,4,8),(0,2,-4)))
    c.key(43,body=pose((-88,4,8),(0,2,-4)))
    for s,label in SIDES:
        c.key(9,**{"boot_"+label:rise(.86)})
        c.key(22,**{"boot_"+label:pose((-55,20*s,5*s),(1*s,1,0))})
        c.key(38,**{"boot_"+label:pose((-57,20*s,5*s),(1*s,.66,0))})
    if guard:
        c.key(21,shield=bend(25,-18,20),plume=bend(-50),hammer=bend(53))
    else:
        c.key(9,eyes=size((1,.17,1)))
        c.key(21,book=bend(18),hood=bend(-45))


def proportions(f,width):
    # Preserve the world stride when fitting the armoured silhouette.
    for c in f.clips:
        if c.stride:
            c.stride*=width
        track=c.keys.setdefault(("root","scale"),{})
        track.setdefault(0,("smooth",1))
        track.setdefault(c.end,("smooth",1))
        for tick,(ease,k) in track.items():
            track[tick]=(ease,(k*width,k,k*width))
    return f


def choir():
    f=Figure("chanter","Hums along with a moving page until the choir sings in unison.")
    b=f.part("body",(0,6,0))
    b.orb("N",0,10,0,6.4,6.9,5.7,2.8)
    b.paint("m",Y<7)
    b.paint("y",(Y>=5)&(Y<6))
    b.orb("v",0,15,0,7,2.8,6.6)
    h=f.part("head",(0,16,0),"body")
    h.orb("N",0,22,0,8.3,8,7.3,2.6)
    h.orb("y",0,21,4,7.4,6.2,4.3)
    h.orb("j",0,21,5,6.7,5.4,4.1)
    h.orb("X",0,27,6,1.9,2.2,1.6)
    fold=f.part("hood",(0,27,-1),"head")
    fold.tube("N",(0,26,-1,4.9),(0,29,-5,3),(0,26,-10,1.6))
    fold.orb("y",0,25,-10,1.85,2,1.85)
    eyes=f.part("eyes",(0,22,8),"head")
    for s,_ in SIDES:
        eyes.orb("K",s*3,22,8.4,1.6,2.05,1.42)
    mouth=f.part("voice",(0,19,9),"head",True)
    mouth.orb("O",0,19,9,1.55,1.5,1.25)
    book=f.part("book",(0,11,6),"body")
    for s,_ in SIDES:
        book.tube("N",(s*4,13,0,2.5),(s*6,11,6,2.4))
        book.orb("L",s*6,11,7,2.5,2,2)
        book.tube("r",(0,10,8,1.6),(6*s,12,8,1.5))
        book.tube("r",(0,10,10,1.6),(6*s,12,10,1.5))
        book.orb("v",s*3.4,13,8.5,3.1,1.25,3.6,4)
    book.orb("y",0,10.8,10,1.5,2,1.7)
    page=f.part("page",(0,13,9),"book")
    page.orb("w",3,13,9,3.3,1,2.6,5)
    for s,name in SIDES:
        note=f.part("note_"+name,(0,19,10),None,True)
        note.orb("Q",0,19,10,2.5,2,1.4)
        note.tube("Q",(1,19,10,1.2),(1,25,10,1.2),(4,23,10,1.1))
    arrow=f.part("rise",(0,20,10),None,True)
    for y in (17,24):
        arrow.tube("X",(-5,y,10,1.5),(0,y+3,10,1.6),(5,y,10,1.5))
    c=f.clip("idle",96,True)
    for t,r in [(18,1),(44,-1),(71,1)]:
        c.key(t,body=rise(.5*r),head=bend(5*r,5*r,3*r),hood=bend(7*r),book=bend(4*r))
    c.key(44,page=bend())
    c.key(61,page=bend(0,0,174))
    c.key(89,page=bend(0,0,174))
    c.key(51,eyes=size(1))
    c.key(54,eyes=size((1,.14,1)))
    c.key(57,eyes=size(1))
    boots(f,False)
    c=f.clip("chant",65,release=34)
    c.key(12,head=bend(16,-9),body=rise(-1),book=bend(-12),hood=bend(-28))
    c.key(24,head=bend(-19,-15),body=rise(.5),book=bend(-8),eyes=size((1,.18,1)),voice=size(.65))
    c.key(34,"out",head=bend(-23,-9),body=rise(1),book=bend(10),voice=size(1.3))
    c.key(43,head=bend(-12,-12),voice=size(.84))
    c.key(53,head=bend(13),voice=size(0),eyes=size(1))
    for j,name in enumerate(("note_l","note_r","rise")):
        start=[18,26,34][j]
        sign=[-1,1,0][j]
        c.key(start,**{name:pose((0,-52,0),(0,0,0),0)})
        for dt,x,y,k in [(6,9,4,.92),(14,12,11,1),(22,10,17,.01)]:
            c.key(start+dt,**{name:pose((0,-52,sign*11),(sign*x,y,8),k)})
    return proportions(f,.89)


def guard():
    f=Figure("warden","Shield first. The brass hammer rises high before each overhead strike.",2.35)
    b=f.part("body",(0,6,0))
    b.orb("f",0,12,0,6.5,8,5.2,2.8)
    b.paint("e",Y<9)
    b.paint("L",(Y>9)&(Y<11))
    b.orb("i",0,15,0,8.1,3,4.9,3)
    head=f.part("head",(0,17,0),"body")
    head.orb("f",0,23,0,7.2,7.5,6.3,3)
    head.orb("j",0,22,4,6,4.9,4.2,3)
    head.tube("L",(-7,25,5,1.5),(7,25,5,1.5))
    head.tube("G",(0,19,8,1.2),(0,26,7,1.4),(0,29,2,1.2))
    for s,_ in SIDES:
        head.orb("X",s*3,22,8,1.4,1.9,1.2)
    plume=f.part("plume",(0,29,0),"head")
    plume.tube("H",(0,29,0,1.8),(0,32,-3,2.2),(0,31,-9,1.2))
    plume.paint("L",Y>33)
    shield=f.part("shield",(-5,13,5),"body")
    shield.orb("L",-5,12,6,5.4,8.7,2.1,3)
    shield.orb("e",-5,12,7,4.4,7,1.9,3)
    shield.orb("y",-5,12,9,2,2,1.3)
    shield.tube("y",(-5,7,9,1),(-5,17,9,1))
    for s,_ in SIDES:
        shield.tube("G",(-5,14,9,1.1),(-5+3*s,16,9,1.1))
    hammer=f.part("hammer",(6,13,5),"body")
    hammer.tube("E",(6,9,5,1.2),(6,23,5,1.35))
    hammer.orb("e",6,13,5,2.6,2.6,2.6)
    hammer.orb("f",6,23,5,3.3,3.5,5.4,5)
    hammer.paint("y",abs(Z-5)>3)
    hammer.orb("I",3,23,5,1.35,2,1.8)
    c=f.clip("idle",100,True)
    for t,v in [(24,1),(50,0),(74,-1)]:
        c.key(t,body=rise(.46*v),head=bend(3*v,-11*v),plume=bend(15*v),
              hammer=bend(7*v),shield=rise(.45*v))
    boots(f,True)
    c=f.clip("smash",58,release=31)
    c.key(9,body=bend(5,-8),head=bend(8,-6),hammer=bend(13),shield=bend(-4))
    c.key(20,body=pose((-12,-19,4),(0,.4,-1)),head=bend(-8),plume=bend(-21),
          hammer=pose((24,0,-8),(1,7,2),(1,1.22,1)),shield=bend(24,-12,9))
    c.key(25,body=bend(-9,-21,2),hammer=pose((21,0,-5),(1,8,2),(1,1.24,1)))
    c.key(31,"in",body=pose((22,5,0),(0,-1,0)),head=bend(-6),
          hammer=pose((93,0,0),(1,.86,1),1),shield=pose((-16,-23,8),(-2,2,0)))
    c.key(34,body=pose((22,5,0),(0,-1,0)),hammer=pose((93,0,0),(1,.86,1),1),plume=bend(23))
    c.key(44,body=bend(8,-3),hammer=bend(65))
    c.key(53,hammer=bend(-5))
    c=f.clip("spawn",50)
    c.key(0,root=pose((0,-38,0),(0,31,0),.62),hammer=bend(-30),shield=bend(-18))
    c.key(18,"in",root=pose((0,0,0),(0,0,0),1),body=rise(-1.5),head=bend(18),plume=bend(-20))
    c.key(28,"out",body=rise(.6),head=bend(-7),hammer=bend(26),shield=rise(1,2))
    c.key(39,body=rise(-.3),shield=rise(.2))
    c=f.clip("rage",56,True)
    for t,v in [(0,0),(13,1),(26,0),(41,1)]:
        c.key(t,body=bend(4+v*3,-7),head=bend(5+v*4,-6),plume=bend(-19+v*24),
              shield=pose((-9,-11,0),(0,2,1+v)),hammer=pose((-10+v*7,0,0),(0,1+v,0)))
    # Rest the hammer beside the visor, then lift it clear of the helmet.
    for c in f.clips:
        if c.name!="smash":
            turns=c.keys.setdefault(("hammer","rot"),{})
            turns.setdefault(0,("smooth",(0,0,0)))
            for tick,(ease,(p,y,r)) in turns.items():
                turns[tick]=(ease,(p+15,y,r))
        else:
            c.key(0,hammer=bend(15))
            c.key(58,hammer=bend(15))
    return proportions(f,1.8/f.scale)


if __name__=="__main__":
    for build in (choir,guard):
        build().save(Path(ASSETS))
