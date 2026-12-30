"""Shell chimes, a conductor fish and a whistling gull. All face +Z."""
import numpy as np

from forms import COORD
from forest import pose, bend, rise, size
from timepieces import Rig, SIDES


class Soloist(Rig):
    def clip(self, name, d, loop=False, release=None, stride=None):
        c = super().clip(name, d, loop, release)
        c.key(0, root=size(1))
        c.stride = stride
        return c


def quaver(f, x, y, z, ink="X"):
    """A hollow space between the flag and the stem keeps the eighth note legible."""
    f.orb(ink, (x-1, y-3, z), (3.13, 2.57, 1.65))
    f.path(ink, [(x+1, y-3, z), (x+1, y+5, z), (x+5, y+2, z)],
           [1.42, 1.46, 1.25])
    return f


def bell_shell():
    a = Soloist("bell_shell", 1.53)
    x,y,z = COORD
    # Wide open scallop. The fluting follows polar angles around the hinge.
    bowl = a.form("bowl", 0, 0, 0)
    r = np.hypot(x/16, (z-1)/10)
    shell = (r**2+(y-9)**2/81 < 1) & (y <= 9)
    bowl.mark("P", shell)
    bowl.mark("h", shell & (y >= 3.2-.11*abs(x)))
    bowl.mark("I", shell & (y >= 6))
    edge = np.cos(12*np.arctan2(x, (z-1)*1.5))
    bowl.mark("S", ((r-.91)**2+((y-8.8-.62*edge)/14)**2 < .0144))
    bowl.mark("L", (r > .91) & (y < 6.9), paint=True)
    bowl.mark("v", (r <= .8) & (y > 8), paint=True)
    bowl.orb("o", (0,1,0), (7.7, 1.28, 5.7), 3)
    lid = a.form("fan", 0, 8, -6, "bowl")
    angle = np.arctan2(x, y-6)
    rib = np.cos(angle*16)
    radius = np.hypot(x*1.04, y-6)
    outline = 23.5 - angle**2*4.6 + rib*.89
    back = -6.3 - (y-7)*.13 + .016*x*x - .77*rib
    band = outline - radius
    lid.mark("P", (abs(angle)<1.34) & (band>=0) & (abs(z-back)<2.3))
    lid.mark("h", rib>-.48, paint=True)
    lid.mark("I", (rib>.26) & (band<12), paint=True)
    lid.mark("S", band<2.3, paint=True)
    lid.mark("L", (band<4.5)&(band>2.3), paint=True)
    # The clapper swings under a little brass bell above a live pearl.
    lid.line("z", (0,26,-9), (0,26,-3), 1.55)
    bell = a.form("bell", 0, 26, -3, "fan")
    bell.orb("y", (0,22,-3), (4.4,4.6,3.8), 2.35)
    bell.orb("H", (0,20,-3), (5.76,1.44,4.8), 3)
    bell.line("v", (-2.5,24,0), (-3,22.6,-.35), 1.06)
    bell.orb("z", (0,26,-3), 1.5)
    bell.orb("y", (0,27,-3), 1.43)
    a.form("clapper", 0, 20, -3, "bell").orb("X", (0,18.5,-3), 1.84)
    pearl = a.form("pearl", 0, 8, 2, "bowl")
    pearl.orb("S", (0,12,2), (6.65,5.7,5.75))
    pearl.mark("I", (y<10)|(z<1), paint=True)
    for i,s in SIDES:
        pearl.orb("t", (i*4.55,11.5,6), (1.8,1.1,1.1))
        eye = a.form("eye_"+s, 3*i, 13.5, 7, "pearl")
        eye.orb("j", (i*3,13.5,7), (1.5,2.12,1.32))
        eye.orb("w", (i*3-.48,14.6,7.77), .81, paint=True)
        p = a.form("peg_"+s, 5*i, 5, 10, "bowl", True)
        p.line("z", (5*i,5,7.2), (5*i,5,10), 1.23)
        p.orb("z", (5*i,5,10), (2.15,2.65,1.6)).orb("X", (5*i,5,11), 1.57)
        q = a.form("echo_"+s, 8*i, 21, 2, "bowl", True)
        q.path("X", [(9*i,25,2),(12*i,21,2),(9*i,17,2)], 1.25)
    pearl.orb("g", (0,11.75,7.74), (1.03,1.14,1))
    peg = a.form("peg", 0, 5, 11, "bowl")
    peg.line("z", (0,5,7.5), (0,5,11), 1.22)
    peg.orb("z", (0,5,11), (2.15,2.65,1.6)).orb("X", (0,5,12), 1.57)
    quaver(a.form("chime", 0, 23, 3, "bowl", True), 0, 23, 3)
    c = a.clip("idle", 120, True)
    for t,lift,roll in [(21,.7,-15),(49,0,9),(73,1.15,-7),(84,.13,13),(96,.55,-4)]:
        c.key(t, fan=bend(lift*6), bell=bend(0,0,roll), clapper=bend(0,0,-roll*.84),
              pearl=pose((0,roll,-roll*.24),(0,lift,0)))
    blink(c, 67)
    # A cue overlay. Replace all three pegs with this one frame while playing.
    c = a.clip("pitch", 3)
    for t,middle,sides in [(0,1,0),(1,1,0),(2,0,1),(3,1,1)]:
        c.key(t, "step", peg=size(middle), peg_l=size(sides), peg_r=size(sides))
    c = a.clip("walk", 48, True, stride=32)
    for t,h,u in [(7,2,4),(17,4,12),(29,2,-7),(36,1,-3)]:
        c.key(t, bowl=rise(h), fan=bend(u), pearl=rise(.12*h), bell=bend(0,0,-u))
    c = a.clip("ring", 60, release=19)
    c.key(7, fan=bend(12), pearl=size((1.1,.78,1.1)), bell=bend(0,0,-18))
    c.key(14, fan=bend(23), pearl=pose(p=(0,-1,0),s=(1.21,.71,1.1)),
          bell=bend(0,0,-34), clapper=bend(0,0,-22))
    c.key(19, "out", fan=bend(-7), pearl=pose(p=(0,1,0),s=(.94,1.14,1)),
          bell=bend(0,0,16), clapper=bend(0,0,42))
    for t,r in [(25,34),(32,-22),(39,12),(46,-7),(53,3)]:
        c.key(t, fan=bend(.13*r), bell=bend(0,0,r), clapper=bend(0,0,.79*r))
    c.key(29, pearl=pose(p=(0,0,0),s=(1.05,.94,1)))
    for t,q in [(15,0),(19,.98),(25,1.18),(35,0)]:
        c.key(t, echo_l=pose(p=(-2*q,0,0),s=q), echo_r=pose(p=(2*q,0,0),s=q))
    for t,h,dx,s in [(18,-3,0,0),(25,1,3,.8),(35,8,6,1),(51,13,9,0)]:
        c.key(t, chime=pose((0,0,-dx*2),(dx,h,0),s))
    blink(c, 14)
    c = a.clip("hurt", 29)
    c.key(5, "out", fan=bend(29), pearl=size((1.21,.56,1)), bell=bend(0,0,-24))
    c.key(13, fan=bend(-8), pearl=size((.94,1.11,1)), bell=bend(0,0,18))
    c.key(22, fan=bend(4), bell=bend(0,0,-7))
    blink(c, 6)
    c = a.clip("down", 41)
    c.key(6, fan=bend(-8), pearl=rise(.5))
    c.key(19, pearl=pose(p=(0,-2,0),s=.08), bell=size(.15))
    c.key(24, "in", fan=bend(90))
    c.key(30, fan=bend(77))
    c.key(41, fan=bend(90))
    a.save()


def blink(c, t):
    for tick,h in [(t-4,1),(t,.2),(t+5,1)]:
        c.key(tick, eye_l=size((1,h,1)), eye_r=size((1,h,1)))


def baton():
    a = Soloist("baton", 1.65)
    x,y,z = COORD
    # A forked tail, striped scales, a formal jacket and an amber bow tie.
    fish = a.form("fish", 0, 15, 0)
    fish.orb("h", (-1,16,0), (10.8,11,8.8))
    fish.mark("P", (z < -2)|(y < 14), paint=True)
    fish.mark("q", (y>22) & (abs(x+1)<2.2+(y-22)*.31), paint=True)
    fish.mark("I", (y>21) & (abs(x+1)>6+.35*(26-y)), paint=True)
    fish.orb("v", (-.4,14,3), (9.33,7.8,6.74))
    fish.mark("S", (z>3) & (y>12) & (y<19), paint=True)
    fish.mark("e", (y<11.4) & ((abs(x)>(y-5)*.77)|(z<1)), paint=True)
    tail = a.form("caudal", -8, 16, -3, "fish")
    for i in (-1,1):
        tail.path("P", [(-7,16,-3),(-12,16+2*i,-6),(-17,16+9*i,-6)], [2.2,3.4,1.34])
        tail.path("h", [(-10,16,-4),(-13,16+4*i,-5),(-17,16+9*i,-6)],[1.1,2.62,1.17])
        tail.line("I", (-11,16+2*i,-3),(-16,16+7*i,-5),1.28)
        fish.path("q", [(8*i,19,5),(9*i,16,5),(8*i,14,6)], 1.31)
        fish.line("I", (-1+10*i,15,1),(-1+9*i,19,1),1.44,1.21,paint=True)
        fish.line("I", (-1+9*i,16,-4),(-1+8*i,20,-4),1.42,1.22,paint=True)
    tail.mark("L", abs(y-16)>6, paint=True)
    crest = a.form("dorsal", -1, 25, 0, "fish")
    for j in range(3):
        crest.path("P", [(2-j*3,24,2-j),(-j*3,28-j,3-j),(-3-j*3,32-j*2,1-j)],
                   [2.28, 2.34, 1.22])
    crest.mark("I", (z>2)|(y>29), paint=True)
    crest.mark("L", y>30, paint=True)
    # Gloved fins and a pair of expressive, independently animated brows.
    for i,s in SIDES:
        eye = a.form("eye_"+s, i*4, 18, 8, "fish")
        eye.orb("j", (4*i,17.7,8.3), (2.07,2.94,1.74))
        eye.orb("w", (4*i-.64,18.62,9.66), 1.11, paint=True)
        brow = a.form("brow_"+s, i*4, 21, 7, "fish")
        brow.line("e", (7*i,23,5), (2*i,21.3,8), 1.39)
        fish.line("y", (4*i,9,8), (0,9,9.1), 2.67,1.1)
        fish.line("e", (3*i,7,-2),(3*i-2,3+(i+1),-5),2.67,1.29)
        fin = a.form("fin_"+s, i*7, 13, 3, "fish")
        fin.line("e", (i*7,13,3),(i*11,11,7), 2.65,2.1)
        fin.orb("L", (i*10,12,6), (2.61,2.55,2))
        fin.orb("S", (11*i,11,8), (2.75,2.58,2.79))
        fin.orb("w", (10*i,12.5,9), 1.52)
    fish.orb("p", (0,9,10), 1.81)
    fish.orb("W", (0,9,11), 1.02)
    fish.orb("y", (0,6,6), 1.22)
    lips = a.form("lips", 0, 14, 9, "fish")
    lips.orb("H", (0,14,10), (3.25,2.29,2.31))
    lips.orb("L", (0,15,11), (3.1,1.36,1.62))
    lips.orb("r", (0,14.1,12), (2.17,1.14,1.31))
    wand = a.form("wand", 11, 11, 8, "fin_r")
    wand.line("z", (10,7,9), (12,16,8), 1.4)
    wand.line("S", (12,16,8), (15,31,8), 1.45,1.19)
    wand.orb("X", (15,31,8), (2.16,2.68,2.09))
    wand.orb("W", (15,32,9), 1.18, paint=True)
    wand.orb("y", (12,16,8), 1.84)
    wand.orb("y", (10,7,9), 1.66)
    quaver(a.form("quaver", 0, 15, 12, None, True), 0, 15, 12)
    for i,s in SIDES:
        ray = a.form("beat_"+s, 0, 6, 15, None, True)
        ray.path("X", [(i*2,5,15),(i*7,7,15),(i*11,12,15)], [1.2,1.6,1.2])
    c = a.clip("idle", 96, True)
    for t,k in [(18,1),(39,-.3),(48,0),(66,.8),(80,-.23)]:
        c.key(t, fish=pose((0,-k*5,k*2),(0,k*1.24,0)), dorsal=bend(-8*k),
              caudal=bend(0,k*18,k*8), fin_l=bend(0,7*k,k*-15),
              fin_r=bend(-8*k,0,k*9), wand=bend(0,0,-14*k), lips=size(1+.15*k))
    blink(c, 60)
    c = a.clip("walk", 44, True, stride=38)
    for t,k in [(9,1),(22,0),(32,-.84)]:
        c.key(t, fish=pose((0,12*abs(k),k*6),(0,1.69*abs(k),0)),
              dorsal=bend(0,0,16*abs(k)), caudal=bend(0,-k*29,k*14),
              fin_l=bend(0,22*k,21*k), fin_r=bend(0,-9*k,-7*k),
              wand=bend(0,0,16*k))
    # One stern preparatory lift and an accelerating stroke into the first beat.
    c = a.clip("downbeat", 68, release=31)
    c.key(10, fish=bend(0,-6,5), fin_l=bend(-14,-8,-24), fin_r=bend(0,0,-7),
          wand=bend(0,0,14), brow_l=bend(0,0,-14), brow_r=bend(0,0,14))
    c.key(21, fish=pose((-4,7,8),(0,3,0)), fin_l=bend(8,-10,-32),
          fin_r=pose((7,-12,28),(0,1,1)), wand=bend(0,5,-46),
          caudal=bend(8,-12,14), lips=size(1.18))
    c.key(25, "in", fish=pose((0,4,9),(0,3.5,0)), wand=bend(0,-3,-26),
          fin_r=pose((6,-15,24),(0,1,2)))
    c.key(31, "in", fish=pose((2,-3,-3),(0,1.51,0)), fin_l=bend(16,-13,-38),
          fin_r=pose((6,-14,-2),(-.6,0,3)), wand=bend(0,1,128),
          caudal=bend(-5,13,-19), dorsal=bend(0,0,22), lips=size(.8))
    c.key(36, "out", fish=pose((1,-6,-5),(0,1.51,0)), wand=bend(0,4,130),
          fin_r=pose((3,-14,0),(-1,1,3)))
    c.key(45, fish=pose((0,-2,2),(0,1,0)), wand=bend(0,0,112),
          fin_r=pose((5,-10,1),(0,0,3)), fin_l=bend(0,10,7))
    c.key(55, wand=bend(0,0,-11), fin_r=bend(0,0,5), caudal=bend(0,-8,9))
    for t,d,q in [(28,0,0),(31,0,.69),(38,4,1.13),(45,6,0)]:
        c.key(t, beat_l=pose(p=(-d,0,0),s=q), beat_r=pose(p=(d,0,0),s=q))
    for t,dx,h,q in [(30,0,-10,0),(37,4,-8,.85),(45,12,-4,1),(57,16,5,0)]:
        c.key(t, quaver=pose((0,0,-dx*2),(dx,h,0),q))
    blink(c, 34)
    c = a.clip("hurt", 26)
    c.key(4, "out", fish=pose((-12,9,19),(0,2,0),(.99,.86,1)),
          fin_l=bend(0,17,-38), fin_r=bend(0,24,32), wand=bend(0,0,-53),
          caudal=bend(0,-20,-19))
    c.key(13, fish=bend(4,-4,-7), wand=bend(0,0,9))
    blink(c, 7)
    c = a.clip("down", 52)
    c.key(9, fish=pose((0,0,23),(0,3,0)), caudal=bend(27,-11,0), wand=bend(0,0,-35))
    c.key(19, fin_r=pose((0,0,4),(0,0,3)), fin_l=bend(0,0,-44))
    c.key(30, "in", fish=pose((0,0,-58),(0,0,0),(.82,.91,1)), wand=bend(0,0,35))
    c.key(37, "out", fish=pose((0,0,-61),(0,1,0),(.83,.89,1)))
    c.key(52, fish=pose((0,0,-84),(0,-3,0),(.74,.81,1)), caudal=bend(0,0,32),
          wand=bend(0,0,4), eye_l=size((1,.21,1)), eye_r=size((1,.21,1)))
    a.save()


def gull(a):
    x,y,z = COORD
    torso = a.form("breast", -1, 10, 0)
    torso.orb("S", (-1,10,0), (8.28,6.64,6.61))
    torso.orb("w", (1,9,2), (7.15,6.28,5.83))
    torso.mark("T", (z<-1)|(x<-4), paint=True)
    tail = a.form("tail", -6, 8, -2, "breast")
    for j in (-1,0,1):
        tail.line("T", (-4,8,-1), (-13+j*j,9+j*1.9,-5+j*2.6), 2.76, 1.16)
    tail.mark("e", x<-11, paint=True)
    for i,s in SIDES:
        # Long swept primaries with dark tips, short pale coverts above them.
        wing = a.form("wing_"+s, 4*i-1,12,2-3*i, "breast")
        for j in range(3):
            wing.path("I" if j!=1 else "S",
                      [(4*i-1,12,2-3*i),(8*i-1,9+j*1.63,2-3*i),
                       ((12.8-(j-1)**2)*i-1,5.86+4.03*j,2-4*i)],
                      [2.56,2.08,1.21])
        wing.mark("P", (abs(x+1)>9), paint=True)
        wing.mark("e", (abs(x+1)>11), paint=True)
        wing.orb("S", (6*i-1,11,3-3*i), (4.48,3.48,2.91))
        wing.mark("T", y<10, paint=True)
        # The tufted webs and shanks move together, clear of body rotations.
        dx,dz = 3.94*i, -1.8*i
        foot = a.form("web_"+s, dx,5,dz)
        foot.line("H", (dx,6,dz), (dx,1.8,dz+.4), 1.72,1.24)
        foot.orb("L", (dx+.84,1.53,dz+.92), (2.86,1.55,2.52))
        for j in (-1,0,1):
            foot.line("L", (dx,1.23,dz+.64), (dx+4-j*j,1.16,dz+j*2.2+1.6), 1.38,1.1)
        foot.mark("H", y<1, paint=True)
        torso.line("h", (i*6,13,3), (1,9,7), 2.42,1.72)
        torso.line("I", (i*6,13,4), (1,9,8.1), 1.25,.91)
    torso.line("q", (0,8,7), (-2,6,7), 1.23,1.39)
    torso.orb("y", (.75,9,8), (1.98,1.88,1.54))
    head = a.form("head", 1,15,2, "breast")
    head.orb("S", (1.6,18,2), (8.62,7.56,7.35))
    head.orb("w", (3,16.5,4.3), (7.22,5.88,6.26))
    head.mark("T", z<-1, paint=True)
    for i,s in SIDES:
        ex,ez = 3.5+4*i,8.5-i
        eye = a.form("eye_"+s,ex,19.5,ez,"head")
        eye.orb("j",(ex,19.5,ez),(2.04,2.52,1.85))
        eye.orb("w",(ex,20.5,ez+1),.71,paint=True)
        cx = 2 + 5.62*i
        cheek = a.form("cheek_"+s,cx,15.85,7.25,"head")
        cheek.orb("w",(cx,15.7,7.25),(3.24,2.91,2.29))
        cheek.orb("t",(cx,15.74,9),(1.84,1.21,.92))
    # The short bill bites the rectangular airway of a round boatswain's whistle.
    bill = a.form("bill", 5,16,9, "head")
    bill.line("H", (4.68,15.24,9.67), (9,14.91,11.63), 2,1.26)
    bill.line("y", (4.7,16.35,10.17), (9.67,16.18,12.1), 2.23,1.59)
    bill.orb("z", (5.4,17.23,12), .86, paint=True)
    pipe = a.form("pipe", 7,15.58,12, "bill")
    pipe.line("M", (7.1,15.58,12), (13.6,15.41,13.16), 1.44,1.8)
    pipe.orb("M", (13.27,14,13.4), (3.6,3.31,2.91), 2.38)
    pipe.line("!", (9.52,16.27,12.83), (15.6,16.1,13.48), 1.18)
    pipe.orb("y", (13.43,14,15.85), (2.54,2.39,1.1))
    pipe.orb("j", (13.46,14,16.83), (1.43,1.39,1.12))
    pipe.orb("j", (12,16.53,13.39), (1.1,1.1,1.42), paint=True)
    # A sailor cap with a brass pin and streaming ribbon.
    cap = a.form("cap", 0,24,2, "head")
    cap.orb("e", (0,24.2,1.67), (7.08,2.14,5.77), 3.51)
    cap.orb("P", (-1.18,26.13,.54), (7.33,2.94,5.91), 2.42)
    cap.mark("h", y>26, paint=True)
    cap.line("y", (-5,24.37,6), (3,24.27,7), 1.05)
    cap.orb("z", (.52,25.76,6.3), (2.22,2.02,1.44))
    cap.orb("0", (.52,25.79,7.25), (1.58,1.49,1.38))
    ribbon = a.form("ribbon", -5,24,2, "cap")
    ribbon.path("q", [(-5,24,2),(-10,23,1),(-13,25,0)], [1.82,1.59,1.22])
    ribbon.path("h", [(-6,24,2),(-10,21,3),(-11,18,2)], [1.78,1.48,1.1])
    ribbon.mark("L", (y<20)|(x<-12), paint=True)
    for i,s in SIDES:
        wave = a.form("wave_"+s, 16,15,16, None, True)
        wave.path("X", [(18,15+i*1.75,16),(21,15+i*3,16),
                        (23,15+i*6.09,16)], [1.22,1.46,1.1])
    quaver(a.form("quaver", 15,16,17,None,True), 15,16,17)


def glide(a):
    c = a.clip("idle",112,True)
    for t,u,v in [(14,.4,-.32),(29,1,.6),(47,0,-.1),(62,.54,-.86),
                  (78,.07,.1),(94,.87,.45)]:
        c.key(t,breast=rise(u*.73),head=bend(4*u,7*v,2*v),
              cap=bend(0,0,4*v),bill=bend(0,0,-4*u),pipe=bend(0,0,7*v),
              ribbon=bend(0,8*v,18*v),wing_l=bend(0,0,7*u),
              wing_r=bend(0,0,-5*u),tail=bend(0,9*v,-7*u))
    blink(c,43)
    blink(c,83)
    # Short, brisk shuffle. The support web cancels horizontal root travel.
    c = a.clip("walk",36,True,stride=10)
    for i,s in SIDES:
        for t in range(0,37,3):
            k = (t+(18 if i>0 else 0))%36
            if 0<k<18:
                continue
            if k<=18:
                x,y = 2.5-k*10/36,0
            else:
                ang = (k-18)*np.pi/18
                x,y = -2.5*np.cos(ang),2.74*np.sin(ang)
            c.key(t,"linear",**{"web_"+s:rise(y,0,x)})
    for t in range(0,37,9):
        u = np.sin(t*np.pi/18)
        c.key(t,breast=pose((0,7*u,5*u),(0,1.12*abs(u),0)),
              head=bend(5*abs(u),-5*u,-2*u),cap=bend(0,0,5*u),
              ribbon=bend(0,8*u,11*u),pipe=bend(0,0,-5*abs(u)),
              wing_l=bend(0,0,-17*u),wing_r=bend(0,0,-17*u),
              tail=bend(0,-11*u,-14*u))


def whistle(a):
    # Dip, lift to inflate both cheek pouches, then lean into one sustained call.
    c = a.clip("whistle",66,release=28)
    for t,q,dy,r in [(8,-.25,-1.08,-4),(20,.87,1.19,6),(24,1,1.35,7),
                     (28,.41,-.58,-6),(36,.09,-.27,-3),(43,.13,.09,-1),
                     (53,-.1,.57,2),(60,.07,.1,0)]:
        c.key(t, "in" if t==28 else "smooth",
              breast=pose((0,r*.45,r),(-.14*r,dy,0),(1+.07*q,1+.05*q,1+.09*q)),
              head=bend(-2*q,3*q,4*q),cap=bend(0,0,-7*q),
              pipe=bend(0,0,.7*r),bill=bend(-3*q,0,4*q),
              ribbon=bend(8*q,0,-24*q),tail=bend(0,7*q,-13*q))
        for i,s in SIDES:
            c.key(t,**{"cheek_"+s:pose(p=(.67*q*i,0,.45*q),s=1+.52*q)})
    for t,q in [(8,-.29),(22,.64),(28,1),(34,.62),(40,.94),(48,.53),
                (56,-.15)]:
        for i,s in SIDES:
            c.key(t,**{"wing_"+s:pose((6*q,12*q,51*i*q),
                                       (1.17*i*q,.17*q,0),(1+.27*q,1,1))})
    for t,u,h,q in [(26,1,-2,0),(28,1,-2,.77),(34,4,-1,1.29),
                    (39,5,1,0),(40,1,-1,0),(43,3,0,.94),(51,6,1,0)]:
        c.key(t,wave_l=pose(p=(u,h,0),s=q),wave_r=pose(p=(u,h,0),s=q))
    for t,u,h,q in [(27,0,-1,0),(33,4,3,.65),(41,7,9,1.04),
                    (49,9,13,.73),(58,11,17,0)]:
        c.key(t,quaver=pose((0,0,8-h*1.44),(u,h,0),q))
    c.key(22,eye_l=size(1),eye_r=size(1))
    for t,h in [(28,.17),(39,.21),(47,1)]:
        c.key(t,eye_l=size((1,h,1)),eye_r=size((1,h,1)))


def ruffle(a):
    c = a.clip("hurt",27)
    for t,q in [(5,1),(13,-.31),(19,.12)]:
        c.key(t,"out" if t==5 else "smooth",
              breast=pose((0,-4*q,9*q),(-1.31*q,-.72*q,0),(1,1-.09*q,1)),
              head=bend(7*q,-7*q,4*q),pipe=bend(0,0,-31*q),
              wing_l=bend(0,0,-44*q),wing_r=bend(0,0,30*q),
              ribbon=bend(0,0,34*q),cap=pose((0,0,14*q),(-q,1.16*q,0)))
    blink(c,6)
    c = a.clip("down",48)
    for t,r,q in [(7,11,0),(18,-9,.96),(25,-5,.72),(35,-9,.95),(48,-9,1)]:
        c.key(t,breast=pose((0,0,r),(0,.62-4.33*q,0),
                            (1+.08*q,1-.27*q,1)),
              head=bend(3*q,0,-8*q),tail=bend(0,0,18*q),
              wing_l=bend(0,0,14*q),wing_r=bend(0,0,-3*q),
              cap=pose((0,0,21*q),(-1.83*q,0,0)),ribbon=bend(0,0,-18*q),
              pipe=bend(0,0,-8*q))
        for i,s in SIDES:
            c.key(t,**{"web_"+s:pose(p=(.88*q*i,-2.5*q,0),s=(1,1-.5*q,1))})
    c.key(10,eye_l=size((1,.17,1)),eye_r=size((1,.17,1)))


def whistler():
    a = Soloist("whistler",1.44)
    gull(a)
    glide(a)
    whistle(a)
    ruffle(a)
    a.save()


if __name__ == "__main__":
    bell_shell()
    baton()
    whistler()
