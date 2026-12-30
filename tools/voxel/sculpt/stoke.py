"""Celadon potters of the last kiln. Face +Z, with +X to the right."""
import numpy as np

from forms import COORD
from forest import bend, pose, rise, size
from timepieces import Rig, SIDES


HEAT = ("gate", "pilot", "blaze_l", "blaze_mid", "blaze_r")
FEET = ("toe_l","toe_r","rear_l","rear_r")
PAWS = ("pad_l","pad_r")


def blink(c,t):
    for k,s in [(t-4,1),(t,.15),(t+5,1)]:
        c.key(k,eye_l=size((1,s,1)),eye_r=size((1,s,1)))


def step(c, feet, stride, lift):
    # Leave each supporting foot on a single straight line for half the cycle.
    c.stride = stride
    half = c.end // 2
    for i,n in enumerate(feet):
        offset = half if i in (1,2) else 0
        for t in range(0,c.end+1,c.end//12):
            k = (t+offset)%c.end
            if 0<k<half:
                continue
            if k<=half:
                dx,h = stride*(.25-k/c.end),0
            else:
                q = np.pi*(k-half)/half
                dx,h = -.25*stride*np.cos(q),lift*np.sin(q)
            c.key(t,"linear",**{n:rise(h,0,dx)})


def forge(a):
    x,y,z = COORD
    # A gently vaulted porcelain kiln. The front is broad enough to carry a door.
    vault = a.form("vault",0,21,0)
    shell = (abs(x/24.2)**2.47 + abs((y-21)/17.52)**2.28 + abs(z/13.2)**2.85 <= 1)
    vault.mark("w",shell)
    vault.mark("T",(z<-4)|(y<9),paint=True)
    vault.mark("I",(abs(x)>21)|(y<8)|(z<-9),paint=True)
    wave = y+.033*x*x
    vault.mark("h", (wave<19)&(z<0),paint=True)
    vault.mark("P",(wave>22)&(wave<25)&(z<0),paint=True)
    vault.mark("y",(wave>25)&(wave<26)&(z<0),paint=True)
    # Under-glaze waves on the back, and a maker's seal on the crown.
    for i in (-1,1):
        vault.ring("P",(i*9,23,-12),5.52,1.46)
        vault.ring("I",(i*9,23,-12),2.45,1.08)
        vault.line("P",(i*4,23,-12),(i*5,32,-10),1.34)
        vault.path("y",[(i*17,19,8),(i*14,26,10),(i*4,35,7)],1.34)
        vault.line("P",(i*5,36,6),(i*11,37,2),2.49,1.45)
    vault.orb("y",(0,34,8),(4.05,4.36,1.82),2.39)
    vault.orb("M",(0,34.55,9.1),(3.53,3.98,1.74),2.48)
    vault.path("0",[(0,32,10.5),(-.39,34,10.52),(.64,36.7,10.31)],1.24)
    for i,s in SIDES:
        # Flared chimney horns with hollow, dark bores and gold collars.
        horn = a.form("horn_"+s,i*13,31,-2,"vault")
        horn.path("h",[(i*12,30,-2),(i*17,36,-3),(i*20,43,-4),(i*20,47,-4)],
                  [6.92,5.45,4.43,4.76])
        horn.mark("S",y>35,paint=True)
        horn.mark("P",(y>38)&(y<41),paint=True)
        horn.mark("y",(y>41)&(y<42),paint=True)
        horn.mark("P",y>=46,paint=True)
        horn.grid[np.broadcast_to(y>=49,horn.grid.shape)] = 0
        horn.ring("P",(i*20,47,-4),4.52,1.88,axis=1)
        horn.ring("y",(i*20,48.81,-4),4.47,1.33,axis=1)
        horn.mark("j", ((x-i*20)**2+(z+4)**2<10.7)&(y>46),paint=True)
        horn.ring("y",(i*15,34,-2.7),5.8,1.27,axis=1)
        # The pierced ear handles turn like air vents during the draft.
        handle = a.form("vent_"+s,i*21,22,0,"vault")
        handle.ring("P",(i*23.1,23,1),5.18,1.83)
        handle.ring("y",(i*23.1,23,2.52),5.15,1.07)
        handle.orb("h",(i*25.35,16.5,2),(3.48,4.62,3.19))
        handle.orb("I",(i*25.39,17,3.81),(2.67,3.59,2.92))
        handle.orb("y",(i*25.5,17.9,6.21),1.84)
        handle.path("P",[(i*22,25,1),(i*25,30,-1),(i*29,32,-2)], [3.4,2.82,1.24])
        handle.mark("y",y>30,paint=True)
        # Blue cheek scrolls and two small lower tusks sit below the gaze.
        vault.path("I",[(i*18,12,8),(i*20,19,8),(i*18,22,10)],[3.11,4.61,3.12])
        vault.path("P",[(i*20,14,11),(i*21,19,12),(i*19,21,12),(i*18,18,13)],1.43)
        vault.line("y",(i*17,11,10),(i*18,13,13),2.21)
        vault.line("w",(i*18,12.4,13),(i*18.8,16,15),2.46,1.11)
        # Dark lacquered eyes nest inside the thick eyebrow ridges.
        vault.orb("h",(i*11.63,27.1,10.55),(6.4,5.19,2.98))
        eye = a.form("eye_"+s,i*11.61,27.4,12,"vault")
        eye.orb("j",(i*11.61,27.43,12.38),(4,4.34,2.64))
        eye.orb("K",(i*10.56,26.54,14.17),(2.53,2.82,1.14))
        eye.orb("e",(i*10.51,27.43,14.49),(1.85,2.41,1.04))
        eye.orb("S",(i*10.74-.76,28.47,15.29),1.03)
        brow = a.form("brow_"+s, i*11,31,12,"vault")
        brow.path("P",[(i*6,29.74,13),(i*13,32.16,11.89),
                       (i*17.91,32.78,9),(i*20.41,35.91,8)],
                  [1.91,2.97,2.64,1.36])
        brow.path("I",[(i*6.64,30.37,14.2),(i*13,33,13.69),
                       (i*18.85,33.78,10)],[1.26,1.74,1.18])
    for i,n in enumerate(FEET):
        side = -1 if i%2==0 else 1
        dx,dz = (15.6*side,7) if i<2 else (12.9*side,-7)
        foot = a.form(n, dx,9,dz)
        foot.orb("h",(dx,7.47,dz),(5.62,5.37,4.88))
        foot.orb("P",(dx,4,dz+.5),(6.18,4.18,5.35),2.58)
        foot.mark("y",(y<5)&(y>3),paint=True)
        foot.mark("e",y<1.15,paint=True)
        for j in (-1,0,1):
            foot.orb("S",(dx+j*3.21,2.1,dz+4.59-j*j),(1.69,1.84,2))


def furnace(a):
    # The frame moves with the body. Only the door and fires receive heat overlays.
    x,y,z = COORD
    frame = a.form("frame",0,17,12,"vault")
    frame.orb("P",(0,9,11),(18.6,3.71,4.48),3.4)
    frame.orb("y",(0,8,14),(16.1,1.51,3.6),3.15)
    frame.orb("h",(0,7.23,14),(12.95,1.71,4.29),3.27)
    frame.orb("M",(0,7,18),(2.94,1.96,1.27),3.2)
    gate = a.form("gate",0,17,13,"frame")
    d = np.hypot(x,np.maximum(y-16,0))
    casing = (d<10.86)&(y>8)&(z>11)&(z<16)
    gate.mark("h",casing)
    gate.mark("P",casing&(d<9.5))
    gate.mark("j",casing&(d<8.52))
    gate.mark("y",(d>=8.36)&(d<10.02)&(y>9)&(z>=16)&(z<17))
    gate.mark("P",(d>=9.83)&(d<11)&(y>9)&(z>=15)&(z<17))
    gate.mark("e",(d>=8.3)&(d<10.47)&(y>=14)&(y<15),paint=True)
    gate.orb("0",(0,26,16),(1.72,1.61,1.46))
    for i in (-1,1):
        gate.orb("y",(9.6*i,11,16),(1.27,1.56,1.51))
    for n,dx,hot in [("pilot",0,False),("blaze_l",-8.22,True),
                     ("blaze_mid",0,True),("blaze_r",8.22,True)]:
        flame = a.form(n,dx,10,17,"frame",hot)
        sign = -1 if dx>0 else 1
        k = 1.16 if dx==0 else .92
        outside,inside = ("Y","X") if hot else ("K","S")
        flame.path(outside,[(dx,13.11,17),(dx+sign,16.4,17),(dx-sign,21.84,17)],
                   [3.17*k,2.72*k,1.09*k])
        flame.path(outside,[(dx,12,17),(dx-sign*2.66,14,17),
                            (dx-sign*2.54,16.5,17)],[1.96,1.42,.92])
        if not hot:
            flame.path("K",[(dx+1,13,17),(dx+3.71,15,17),(dx+4.2,18,17)],
                       [1.96,1.63,.98])
        flame.line(inside,(dx,12.72,19.38),(dx+sign*.7,16.5,19.12),1.81,1.0)
        if dx==0:
            flame.orb("W" if hot else "@",(dx-.34,12.61,20.65),.96)


def stoke(a):
    # Play alongside any other clip, copying just the five tracks in HEAT.
    for hot,name in enumerate(("soft","hard")):
        c = a.clip(name,72,True)
        for t in range(0,73,6):
            c.key(t,gate=size((1+.54*hot,1,1)))
            for i,n in enumerate(HEAT[1:]):
                q = t*np.pi/36+i*1.91
                k = 1 if i==0 else (.98 if i==2 else .75)
                h = .94+.076*np.sin(q*3)+.064*np.sin(q*4)
                c.key(t,**{n:pose((0,0,5*np.cos(q*3)),
                      s=(.99-.04*np.cos(q*3),h*k,1) if (i>0)==hot else 0)})


def coal(f,x,y,z,r):
    """Molten seam between two dark pieces of charcoal."""
    f.orb("e",(x,y,z),r,2.46)
    f.orb("i",(x-r*.21,y+r*.32,z+.25*r),(.77*r,.66*r,.72*r))
    f.path("Y",[(x-r*.76,y+r*.48,z+r*.45),(x+.19*r,y+.28*r,z+.89*r),
                (x-.2*r,y-.12*r,z+.93*r),(x+.65*r,y-.53*r,z+.57*r)],.28*r)
    f.orb("X",(x-.22*r,y+.39*r,z+.96*r),max(1,.31*r))


def draught(a):
    coal(a.form("cinder",0,17,22,None,True),0,17,22,5.26)
    for i,s in SIDES:
        gust = a.form("gust_"+s, i*8,10,22,None,True)
        gust.path("X",[(10*i,12,22),(18*i,8,20),(28*i,9,16),
                       (33*i,14,13),(32*i,20,13),(29*i,22,13)],
                  [1.12,1.82,2.03,1.74,1.49,1.09])
        gust.orb("Y",(26*i,16,16),(2.54,1.45,1.29))
        puff = a.form("steam_"+s, i*20,49,-4,"horn_"+s,True)
        puff.line("I",(i*20,51,-4),(i*22,54,-4),1.7,2.34)
        puff.orb("S",(i*21,58,-4),(2.57,2.62,2.4))
        puff.orb("S",(i*17,61,-3),1.39)


def inhale(a):
    c = a.clip("idle",120,True)
    for t,u,k in [(17,.55,.24),(32,1,.82),(55,0,-.2),(78,.87,-.74),
                  (91,.33,0),(104,.57,.13)]:
        c.key(t,vault=pose((0,2.6*k,.95*k),(0,.79*u,0),(1-.019*u,1+.044*u,1)),
              frame=pose((0,0,-.62*k),(0,-.5*u,0),(1-.02*u,1+.07*u,1)))
        for i,s in SIDES:
            c.key(t,**{"vent_"+s:bend(6*u,5*k,9*i*u),
                       "horn_"+s:bend(0,0,-4*i*u),
                       "eye_"+s:rise(0,0,.51*k),
                       "brow_"+s:bend(0,0,5*i*k)})
    blink(c,54)
    c = a.clip("walk",60,True)
    step(c,FEET,20,4.31)
    for t in range(0,61,5):
        u = np.sin(t*np.pi/30)
        c.key(t,vault=pose((2.9*u,5*u,3.16*u),(0,1.94*abs(u),0)),
              frame=bend(0,0,-1.86*u),horn_l=bend(0,0,4*u),
              horn_r=bend(0,0,5*u),vent_l=bend(0,0,-12*u),vent_r=bend(0,0,-12*u))
    # Braced, aggressively pulsing air intakes. Heat selection stays independent.
    c = a.clip("rage",48,True)
    for t in range(0,49,6):
        q = np.sin(t*np.pi/24)
        h = q*q
        c.key(t,vault=pose((1.7*h,0,1.85*q),(0,1.43*h,0),(1+.04*h,1+.02*h,1)),
              frame=size((1-.08*h,1+.15*h,1)),
              vent_l=bend(0,0,-26*h),vent_r=bend(0,0,26*h),
              brow_l=bend(0,0,-10*h),brow_r=bend(0,0,10*h),
              horn_l=bend(0,0,-10*h),horn_r=bend(0,0,10*h))
    for i,s in SIDES:
        for t,h,q in [(0,0,0),(6,0,.62),(14,4,.86),(23,10,0)]:
            c.key(t+(24 if i>0 else 0),**{"steam_"+s:pose(p=(.44*i*h,h,0),s=q)})


def launch(a):
    c = a.clip("kiln_coal",72,release=36)
    for t,q,h,yaw in [(11,-.48,-1,5),(22,.61,1.72,-4),(30,1,1.79,-9),
                      (36,-.32,-.53,7),(41,-.12,.45,9),(52,.32,.92,-3),
                      (60,-.09,.02,1)]:
        c.key(t,"in" if t==36 else "smooth",
              vault=pose((-3*q,yaw,3*q),(-1.42*q,h,0),(1+.08*q,1+.056*q,1)),
              frame=pose((0,.42*yaw,0),(0,.22*q,1.36*q),(1+.09*q,1+.09*q,1)),
              brow_l=bend(0,0,-13*q),brow_r=bend(0,0,13*q),
              horn_l=bend(0,0,11*q),horn_r=bend(0,0,-11*q),
              vent_l=bend(0,0,18*q),vent_r=bend(0,0,-18*q))
    for t,x,h,r,s in [(20,-2,-1,0,0),(28,-2,0,42,.49),(33,6.5,1.58,84,.86),
                       (36,18,3,130,1)]:
        c.key(t,"linear" if t==36 else "smooth",cinder=pose((0,0,r),(x,h,3),s))
    c.key(37,"step",cinder=size(0))
    for i,s in SIDES:
        for t,h,k in [(31,0,0),(37,1,.82),(44,6,.94),(58,11,0)]:
            c.key(t,**{"steam_"+s:pose(p=(.27*i*h,h,0),s=k)})
    blink(c,38)
    c = a.clip("kiln_draft",84,release=38)
    for t,q in [(10,.32),(21,-.45),(31,-.83),(38,1),(44,.38),(51,.84),
                (60,.28),(68,-.11),(76,.09)]:
        c.key(t,"in" if t==38 else "smooth",
              vault=pose((6*q,0,0),(0,-1.13*q,0),(1+.096*q,1-.081*q,1)),
              frame=pose((0,0,0),(0,.9*q,1.6*q),(1+.08*q,1+.19*q,1)),
              horn_l=bend(-9*q,0,14*q),horn_r=bend(-9*q,0,-14*q),
              brow_l=bend(0,0,-14*q),brow_r=bend(0,0,14*q),
              vent_l=bend(0,0,-46*q),vent_r=bend(0,0,46*q))
    for i,s in SIDES:
        for t,h,q in [(34,0,0),(39,.3,1.05),(51,6,.87),(64,13,0)]:
            c.key(t,**{"steam_"+s:pose(p=(.52*i*h,h,0),s=q)})
        for t,x,h,q in [(34,-5,0,0),(38,-2,0,.72),(44,3,-2,1.02),
                        (52,11,0,.63),(56,14,4,0),(57,-4,1,0),(62,1,0,.68),
                        (70,9,-1,.52),(77,14,-1,0)]:
            c.key(t,**{"gust_"+s:pose((0,0,2*i*h),(x*i,h,0),q)})


def arrival(a):
    # Unfold from a compressed miniature, catch the weight on short legs.
    c = a.clip("spawn",72)
    for t,k,h,r in [(0,.13,0,0),(12,.43,1.04,6),(29,1.04,4,-4),(38,.98,0,0),
                    (45,1.02,0,0),(54,1,0,0)]:
        sy = k*(.89 if t==38 else 1)
        c.key(t,vault=pose((0,0,r),(0,21*(sy-1)+h,0),(k,sy,k)))
        for j,n in enumerate(FEET):
            dx,dz = (15.6,7) if j<2 else (12.9,-7)
            c.key(t,**{n:pose(p=((1 if j%2 else -1)*dx*(k-1),9*(k-1)+h,
                                 dz*(k-1)),s=k)})
    for i,s in SIDES:
        for t,q in [(0,0),(16,.12),(31,1),(37,.88),(49,1)]:
            c.key(t,**{"horn_"+s:size(q),"vent_"+s:size(q)})
    c.key(0,eye_l=size((1,.13,1)),eye_r=size((1,.13,1)))
    c.key(34,eye_l=size((1,.18,1)),eye_r=size((1,.18,1)))
    c.key(47,eye_l=size(1),eye_r=size(1))
    c = a.clip("hurt",30)
    for t,q in [(5,1),(13,-.42),(20,.19)]:
        c.key(t,"out" if t==5 else "smooth",
              vault=pose((-3*q,4*q,4.9*q),(-1.57*q,-1.29*q,0),(1+.02*q,1-.08*q,1)),
              frame=size((1,1-.19*q,1)),horn_l=bend(0,0,14*q),horn_r=bend(0,0,19*q),
              vent_l=bend(0,0,-34*q),vent_r=bend(0,0,28*q))
    blink(c,6)
    c = a.clip("down",74)
    for t,q,r in [(9,-.14,5),(21,.22,-6),(32,.48,3),(45,.98,0),
                  (54,.82,0),(66,1,0),(74,1,0)]:
        c.key(t,vault=pose((0,0,r),(0,-9.35*q,0),(1+.02*q,1-.41*q,1)),
              frame=pose(p=(0,1.38*q,0),s=(1,1-.51*q,1)),
              horn_l=bend(0,0,34*q),horn_r=bend(0,0,-34*q),
              vent_l=bend(0,0,28*q),vent_r=bend(0,0,-28*q),
              brow_l=bend(0,0,22*q),brow_r=bend(0,0,-22*q))
        for n in FEET:
            c.key(t,**{n:pose(p=(0,-4.5*q,0),s=(1,1-.5*q,1))})
    c.key(16,eye_l=size((1,.15,1)),eye_r=size((1,.15,1)))


def kiln_maw():
    a = Rig("kiln_maw",1.74)
    forge(a)
    furnace(a)
    draught(a)
    inhale(a)
    launch(a)
    arrival(a)
    stoke(a)
    a.save()


def potter(a):
    x,y,z = COORD
    # The upper plate and its handles move with the animal's chest.
    hip = a.form("hip",-1,7,0)
    hip.orb("P",(-1,9,-1),(8.36,6.71,6.53))
    hip.orb("h",(-1,5,-.1),(9.66,2,6.73),2.61)
    hip.mark("y",(y>4)&(y<5),paint=True)
    folds = a.form("folds",-1,5,1,"hip")
    rad = np.hypot((x+1)*.87,z-1)
    folds.mark("P",(rad<6.22)&(y>=5)&(y<13))
    for j in range(3):
        folds.orb("h",(-1,6.35+2.53*j,1),(8.77,1.36,7.94),3.35)
    folds.mark("e",(y>=7)&(y<8)|(y>=10)&(y<11),paint=True)
    folds.mark("I",(y>=11)&(y<12),paint=True)
    folds.mark("y",(y>=8)&(y<9)&(rad>6),paint=True)
    top = a.form("plunger",-1,13,1,"hip")
    top.orb("I",(-1,13,1),(9.36,1.67,7.28),3.21)
    top.line("y",(-10,12.47,2),(8,12.47,2),1.39)
    top.orb("M",(-1,12,8.18),(2.11,1.87,1.29),3)
    top.orb("0",(-1,12,8.92),1.06)
    # A stubby brass nozzle grows out of the lower plate.
    snout = a.form("spout",6,7,2,"hip")
    snout.line("y",(5,7,2),(10.48,7,3.21),2.73,2)
    snout.line("P",(10.2,7,3.21),(15.26,8.6,4.69),2.07,3.28)
    snout.line("y",(14.1,8.35,4.5),(15,8.7,5.1),3.13,3.53)
    snout.orb("e",(16.43,8.87,6.91),(2.11,2.4,2.16))
    snout.orb("j",(16.65,8.94,7.62),(1.64,1.84,1.78))
    tail = a.form("tail",-7,8,-3,"hip")
    tail.path("P",[(-6,8,-3),(-12,9,-4),(-14,13,-4),(-16,15,-3)],
              [2.6,3.69,3.1,1.9])
    tail.mark("S",(y>12)&(y<14),paint=True)
    tail.mark("h",y>14,paint=True)
    head = a.form("head",-1,15,2,"plunger")
    head.orb("S",(-1.26,18.55,1.55),(9.24,6.33,7.06),2.37)
    head.orb("w",(.31,16.76,4.23),(7.46,4.72,5.47))
    # Two diagonal facial bands and a pale blaze distinguish the badger.
    stripe = abs(x-.21-.25*(20-y))-.61*(y-17.2)
    head.mark("e",(stripe>1.57)&(stripe<6.09)&(z>1)&(y>15.25),paint=True)
    head.mark("P",(z<.89)|(abs(x+1)>8),paint=True)
    for i,s in SIDES:
        ear = a.form("ear_"+s,-1+i*6.48,22,-.32,"head")
        ear.orb("P",(-1+i*7,23.43,-.67),(3.44,3.54,2.31),2.27)
        ear.orb("I",(-1+i*7,23.52,.72),(2.26,2.31,1.26))
        ear.orb("y",(-1+i*7,23.52,1.16),(1.32,1.34,1.11))
        ex,ez = i*4.5,7.5
        eye = a.form("eye_"+s,ex,19,ez,"head")
        eye.orb("y",(ex,19,ez),(2.12,2.51,1.65))
        eye.orb("j",(ex+.11,19,ez+.84),(1.78,2.13,1.51))
        eye.orb("w",(ex,19.5,9.5),.66,paint=True)
        hand = a.form("grip_"+s,-1+7*i,13,1,"plunger")
        hand.line("P",(-1+i*7,15,0),(-1+i*9,12,5),2.26,2.52)
        hand.orb("w",(-1+i*8.66,11.4,6),(2.54,2.43,2.27))
        hand.mark("I",y<10,paint=True)
        dx=-1+i*5.02
        foot = a.form("pad_"+s,dx,5,0)
        foot.line("P",(dx,6,0),(dx,2.3,1),2.57)
        foot.orb("e",(dx+.62,2.04,1.31),(3.74,2.05,3.46),2.45)
        foot.orb("S",(dx+1.41,1.67,3.25),(2.49,1.54,1.76))
        foot.mark("y",(y<1)&(z<3),paint=True)
    muzzle = a.form("muzzle",.35,16,8.9,"head")
    muzzle.line("w",(.47,16.69,8.91),(2.92,16.12,12.76),3.14,2.22)
    muzzle.orb("j",(3.24,17,13.94),(2.38,1.64,1.54),2.45)
    muzzle.orb("I",(2.36,17.71,15.12),.83,paint=True)
    coal(a.form("pellet",17,9,6,None,True),17,9,6,3.12)
    for i,s in SIDES:
        air = a.form("jet_"+s,16,9,7,None,True)
        air.path("X",[(16,9+2.3*i,7),(19,10+4*i,7),(23,11+4.5*i,7)],1.13)


def pump(c,t,k,ease="smooth"):
    # A fixed base and a sliding top keep the paws seated on the upper plate.
    c.key(t,ease,folds=size((1+.14*(1-k),k,1)),
          plunger=rise(8*(k-1)),
          grip_l=bend(0,0,-11*(1-k)),grip_r=bend(0,0,11*(1-k)))


def huff(a):
    c = a.clip("idle",96,True)
    for t,q,r in [(15,.71,.43),(28,1,-.81),(46,-.32,.4),
                  (63,.81,.82),(78,-.13,-.41)]:
        pump(c,t,1+.12*q)
        c.key(t,head=bend(3*q,4*r,-3*q),tail=bend(-3*q,8*r,9*q),
              spout=bend(0,0,-3*q),ear_l=bend(0,0,9*r),ear_r=bend(0,0,-14*r),
              muzzle=rise(.34*r))
    blink(c,44)
    c = a.clip("walk",36,True)
    step(c,PAWS,12,2.57)
    for t in range(0,37,9):
        q = np.sin(np.pi*t/18)
        pump(c,t,1-.12*abs(q))
        c.key(t,hip=pose((3*q,4*q,4.1*q),(0,1.13*abs(q),0)),
              head=bend(0,-3*q,-3*q),tail=bend(0,9*q,17*q),
              ear_l=bend(-7*q,0,-13*q),ear_r=bend(5*q,0,10*q),
              spout=bend(0,0,-7*q))
    c = a.clip("coal_puff",62,release=32)
    for t,k,r in [(7,.86,-4),(17,1.39,5),(23,1.54,7),(27,1.38,3),
                  (31,.42,-3),(35,.49,-4),(41,.75,-1),(49,1.14,3),(57,.95,0)]:
        ease = "in" if t==31 else "smooth"
        pump(c,t,k,ease)
        c.key(t,ease,hip=pose((0,0,r),(-.18*r,.45*r/7,0)),
              head=bend(7*(1-k),0,r*.61),tail=bend(0,0,26*(k-1)),
              spout=bend(0,0,8-r),ear_l=bend(-5*r,0,19*(1-k)),
              ear_r=bend(-5*r,0,-19*(1-k)))
    for t,x,h,z,s in [(26,0,0,0,0),(29,0,.77,2,.49),(32,5,1.46,3,1)]:
        c.key(t,"in",pellet=pose((0,0,-13*x),(x,h,z),s))
    c.key(33,"step",pellet=size(0))
    for i,s in SIDES:
        for t,x,q in [(28,0,0),(32,0,.63),(37,2,1.13),(47,7,0)]:
            c.key(t,**{"jet_"+s:pose(p=(x,.42*x,1),s=q)})
    blink(c,32)
    c = a.clip("hurt",24)
    for t,q in [(5,1),(12,-.26),(19,.07)]:
        pump(c,t,1-.26*q)
        c.key(t,hip=pose((0,-6*q,9*q),(-1.11*q,.17*q,0)),
              head=bend(8*q,-4*q,-6*q),tail=bend(0,0,-26*q),
              ear_l=bend(0,0,29*q),ear_r=bend(0,0,-28*q),
              spout=bend(0,0,7*q))
    blink(c,6)
    c = a.clip("down",51)
    for t,q in [(7,-.11),(17,.96),(24,.64),(35,.93),(51,1)]:
        pump(c,t,1-.61*q)
        c.key(t,hip=pose((0,0,-4*q),(0,-1.28*q,0)),
              head=bend(13*q,0,-9*q),tail=bend(0,0,39*q),
              spout=bend(0,0,-7*q),ear_l=bend(0,0,23*q),ear_r=bend(0,0,-19*q))
        for n in PAWS:
            c.key(t,**{n:pose(p=(0,-2.5*q,0),s=(1,1-.5*q,1))})
    c.key(9,eye_l=size((1,.17,1)),eye_r=size((1,.17,1)))


def bellows_badger():
    a = Rig("bellows_badger",1.25)
    potter(a)
    huff(a)
    a.save()


if __name__=="__main__":
    kiln_maw()
    bellows_badger()
