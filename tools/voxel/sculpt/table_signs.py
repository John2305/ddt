"""Relief carvings on the four palace roads and their five-card hand."""
from emblems import Form, OUT, dart, plus, radial, render_icon, rotate, stone_ball
from PIL import Image
from pack import rank_mask
from preview import actor


SUITS={"spade":"m","heart":"M","diamond":"H","club":"u"}
PIPS={
    "suit_spade":["spade_thrust","spade_fill","spade_burrow"],
    "suit_heart":["heart_mend","heart_toss"],
    "suit_diamond":["diamond_dash","diamond_glint"],
    "suit_club":["club_swing"],"club_leaf":["leaf_spin"],
}
SUITE={"jack":["jack_guard","jack_lunge"],"queen":["queen_deal","queen_fan"],
       "king":["king_order","king_strike"]}
ROYALS=[rank+"_"+s for rank in SUITE for s in SUITS]
TWINS=["joker_color","joker_plain"]
TRICKS=["joker_rule","joker_juggle","joker_swap","joker_wild","joker_last"]
MOVES={**PIPS,**{n:[*SUITE[n.split("_")[0]],"court_flip"] for n in ROYALS},
       **{n:TRICKS for n in TWINS}}
RULES=["reverse_wind","half_gravity","double_blast","invert_heal"]
HANDS=["hand_pair","hand_two_pair","hand_three","hand_straight",
       *["hand_flush_"+s for s in SUITS],"hand_full","hand_four","hand_straight_flush"]
STATE=["card_pip","card_ace","blind_side","card_split"]


def entries():
    return {"portrait":[*MOVES,"red_nose"],"intent":[n+"_"+m for n in MOVES for m in MOVES[n]],
            "hand":HANDS,"route":["palace_"+s for s in SUITS],"suit":list(SUITS),
            "law":RULES,"status":STATE}


def sign(f,s,x,y,z,r,ink=None):
    ink=ink or SUITS[s]
    if s=="diamond":
        f.ball((x,y,z),(r*.84,r*1.14,r*.54),ink,1.22)
    elif s=="club":
        for u,v in [(-.53,-.08),(.53,-.08),(0,.55)]:
            f.ball((x+r*u,y+r*v,z),(r*.48,r*.49,r*.4),ink)
        f.ball((x,y,z),r*.4,ink)
    else:
        branch=1 if s=="heart" else -1
        notch=.32 if branch==1 else .07
        for d in (-1,1):
            f.ball((x+r*.43*d,y+branch*r*notch,z),(r*.53,r*.54,r*.37),ink)
        f.line([(x,y-r*.08),(x,y-r*branch*(1 if branch==1 else .92))],
               z,[r*.49,max(1,r*.08)],ink)
        f.plate([(x+r*u,y+branch*r*v) for u,v in [(-.79,notch-.27),(.79,notch-.27),
                                                (0,-.99 if branch==1 else -.9)]],
                z,.34*r,ink,max(.85,r*.088))
    if s in ("club","spade"):
        f.plate([(x+r*u,y+r*v) for u,v in [(-.41,-.95),(.41,-.95),(.17,-.54),
                                           (.11,.02),(-.11,.02),(-.17,-.54)]],
                z,.34*r,ink,1.22)
    return f


def card(f,x,y,z,r,angle=0,ink="w",edge="L"):
    pts=[(-.67,-1),(.67,-1),(.67,1),(-.67,1)]
    f.plate(rotate(pts,angle,(x,y),r),z,2.2,edge,1.65)
    f.plate(rotate(pts,angle,(x,y),r*.91),z+2.24,1.78,ink,1.09)


def hand(m):
    f=Form()
    if m.startswith("hand_flush_"):
        suit=m[11:]
        for i in range(-2,3):
            card(f,i*7.35,1-i*i,3*i-7,13,-i*12,"w",SUITS[suit])
        f.ring((0,-5,9),11.21,2.41,"y")
        f.ball((0,-5,9),(11.4,11.4,2),"w")
        sign(f,suit,0,-5,13,9.32)
    elif m in ("hand_straight","hand_straight_flush"):
        hot=m.endswith("flush")
        for i in range(-2,3):
            card(f,8.94*i,4*i,4*i,10.3,-10,"^" if hot else "w","0" if hot else "i")
        dart(f,(-19,-6),(21,13),14,3.14,"X" if hot else "K")
        if hot:
            f.plate(radial(-9,9,12,5,90,5),15,4,"0")
            f.plate(radial(-9,9,7,5,90,3),18,3,"W")
    elif m in ("hand_two_pair","hand_full"):
        for j,num in enumerate([3 if m=="hand_full" else 2,2]):
            for i in range(num):
                x=(i-(num-1)*.5)*(13 if num==2 else 10)+(-5 if j==0 else 5)
                y=10 if j==0 else -10
                z=-14+20*j+4*i
                card(f,x,y,z,9,0,"M" if j else "P","v")
                f.ball((x,y,z+4),2.31,"0")
    else:
        count={"hand_pair":2,"hand_three":3,"hand_four":4}[m]
        for i in range(count):
            u=i-(count-1)/2
            x=u*min(19,38/count)
            y=3-3*u*u
            z=i*5-12
            card(f,x,y,z,19-2*(count-2),-u*17,["I","u","N"][count-2],"w")
            f.ball((x-3,y+7,z+4),2.17,"w")
        if count==4:
            crown(f,0,-11,17,13,"0")
    return f


def crown(f,x,y,z,r,ink):
    outline=[(-.78,-.58),(-1,.53),(-.46,.12),(0,.88),(.46,.12),(1,.53),(.78,-.58)]
    f.plate(rotate(outline,0,(x,y),r),z,3.11,ink,1.35)
    f.line([(x-.71*r,y-.58*r),(x+.71*r,y-.58*r)],z+2,1.88,"L")
    f.ball((x,y,z+2),(r*.23,r*.35,1.54),"M",1.37)


def soldier(m):
    f=Form()
    if m=="spade_thrust":
        f.line([(-17,-19),(11,10)],0,3.98,"L")
        f.plate([(20,21),(17,1),(9,-7),(-7,8),(1,17)],2,5,"i")
        f.plate([(20,21),(12,5),(8,1),(-1,10),(6,14)],5,3,"S")
        dart(f,(-2,-20),(20,1),9,2.66,"X")
    if m=="spade_burrow":
        for i in (-2,-1,0,1,2):
            f.ball((i*9,-7+abs(i)*2,0),(8.8,6.6,5),"F" if i%2 else "G")
        sign(f,"spade",-8,10,7,13)
        dart(f,(8,11),(8,-21),14,3.89,"K")
    if m=="spade_fill":
        f.plate([(-24,-5),(-15,-5),(-13,-12),(13,-12),(15,-5),(24,-5),
                 (24,-19),(-24,-19)],0,7,"E")
        for i in (-1,1):
            f.line([(i*24,-4),(i*16,-4)],3,2.3,"C")
            dart(f,(i*22,9),(i*10,3),5,2.31,"K")
        f.ball((0,6,3),8.9,"H").ball((-4,10,8),3.5,"G")
        f.ball((5,-5,6),5.63,"F")
    if m=="heart_mend":
        sign(f,"heart",-3,1,1,21)
        plus(f,(8,-3,14),12,"Q")
    if m=="heart_toss":
        sign(f,"heart",8,2,8,16)
        for j in (-1,0,1):
            f.line([(-23+j*4,j*8),(-7,j*8+2)],0,[1.38,2.53],"t" if j else "X")
    if m=="diamond_dash":
        sign(f,"diamond",9,6,3,17)
        for j in (-1,0,1):
            f.line([(-24,-13+8*j),(-5,-2+8*j)],0,[1.35,2.52],"y")
    if m=="diamond_glint":
        sign(f,"diamond",0,-8,1,16)
        f.line([(-20,15),(0,1),(11,14)],11,2.84,"@")
        dart(f,(6,8),(19,21),11,3.11,"K")
        stone_ball(f,-20,16,12,6.05)
    if m=="club_swing":
        for i in (-1,0,1):
            f.ball((i*16,10-abs(i)*7,2),8.35,"u")
            f.ball((i*16-2,13-abs(i)*7,9),2,"R")
            dart(f,(i*16,2-abs(i)*7),(i*16,-13-abs(i)*7),7,2.44,"L")
    if m=="leaf_spin":
        f.ring((0,0,0),17.4,2.11,"u",.72)
        for i in (-1,1):
            dart(f,(0,i*13),(i*17,i*12),6,2.56,"R")
        f.line([(-5,-7),(3,4),(10,17)],9,[3,9,1.41],"B")
        f.line([(-6,-10),(3,4)],17,1.61,"Q")
    return f

def court(rank,s,m):
    f=Form()
    ink=SUITS[s]
    if m=="jack_guard":
        outline=[(-18,15),(0,21),(18,15),(16,-6),(8,-15),(0,-21),(-8,-15),(-16,-6)]
        f.plate(outline,1,5,"y",2.42)
        f.plate(rotate(outline,0,(0,0),.82),6,4,"S")
        sign(f,s,0,2,10,12.5)
    if m=="jack_lunge":
        f.line([(-23,-17),(5,4)],0,2.76,"L")
        f.plate([(24,20),(6,-2),(-3,10)],1,5,"S")
        f.line([(-8,11),(6,-7)],4,2.36,"y")
        sign(f,s,-10,-7,9,9.5)
        dart(f,(5,-12),(23,2),1,2.44,"X")
    if m=="queen_deal":
        card(f,-4,0,0,19,-12,"w",ink)
        sign(f,s,-6,2,6,10.6)
        plus(f,(12,-8,11),9.1,"R")
    if m=="queen_fan":
        for i in (-1,0,1):
            card(f,i*12,2-abs(i)*5,i*6,13,-24*i,"w",ink)
            sign(f,s,i*12,5-abs(i)*5,i*6+4,7)
        for i in (-1,1):
            dart(f,(13*i,12),(23*i,21),15,2.24,"X")
    if m=="king_order":
        crown(f,0,5,0,18,"y")
        sign(f,s,0,-7,9,11)
        for d in (-1,1):
            f.line([(d*16,-7),(d*23,0)],3,2.3,"X")
            f.line([(d*15,-12),(d*25,-10)],3,1.82,"0")
    if m=="king_strike":
        f.plate(radial(5,-12,13,6,20,7),-3,4,"X")
        f.line([(-21,21),(0,1)],0,3.53,"L")
        f.line([(-5,0),(11,13)],3,8,"y")
        f.line([(-10,-5),(15,17)],4,5.43,"w")
        sign(f,s,1,4,12,9.92)
        dart(f,(19,5),(19,-10),6,2.76,"!")
    if m=="court_flip":
        # Reserve the top half for the printed rank.
        card(f,0,0,0,18,0,"w",ink)
        sign(f,s,0,-7,5,7.02)
        for d in [-1,1]:
            f.line([(d*x,d*y) for x,y in [(2,22),(12,20),(20,14),(22,5),(22,-6)]],
                   1,2.44,"K")
            dart(f,(22*d,0),(17*d,-15*d),2,2.73,"K")
    return f


def jester(m,plain):
    f=Form()
    ink="=" if plain else "N"
    rim="[" if plain else "y"
    second="?" if plain else "u"
    if m=="joker_rule":
        card(f,-7,0,0,18,22,ink,rim)
        card(f,6,-1,5,18,-7,"w",rim)
        f.line([(0,4),(1,9),(5,11),(11,10),(13,6),(12,3),(6,0),(5,-4)],10,2.46,ink)
        f.ball((4,-10,10),2.65,second)
    if m=="joker_juggle":
        f.line([(-21,3),(-17,12),(-8,18),(7,18),(17,11),(21,3)],-3,1.93,rim)
        for i,tone in enumerate([ink,rim,second]):
            stone_ball(f,(i-1)*15,11-abs(i-1)*18,3,9,tone,"w")
    if m=="joker_wild":
        card(f,3,0,0,18,-14,ink,rim)
        crown(f,6,8,8,10,rim)
        f.plate(radial(-7,-3,17,4,90,6),13,4,"0")
        f.plate(radial(-7,-3,10,4,90,3),18,3,"W")
        f.plate(radial(17,-12,5,4,90,2),8,3,"S")
    if m=="joker_swap":
        dart(f,(-9,13),(20,13),3,3.17,rim)
        dart(f,(9,-13),(-20,-13),3,3.17,"K")
        f.ball((-14,0,3),9,ink)
        f.ball((14,0,3),9,"S")
        f.ball((-17,4,10),2.06,"w")
        f.ball((11,4,10),2.06,"w")
    if m=="joker_last":
        f.ring((0,0,0),18.4,2.13,rim)
        f.ball((0,0,8),12.64,"V")
        f.ball((-4,6,18),3.41,"w")
        for x,y in radial(0,0,25,4):
            f.line([(x*.65,y*.65),(x,y)],9,1.76,"W")
    return f


def law(m):
    f=Form()
    if m=="reverse_wind":
        f.line([(-21,7),(-3,7),(3,11),(4,17),(0,21),(-5,20),(-7,16)],1,2.4,"I")
        f.line([(-18,-1),(16,-1),(20,3),(21,8),(15,11),(11,8)],1,2.41,"@")
        dart(f,(20,-11),(-20,-11),1,3.32,"X")
    elif m=="half_gravity":
        f.ball((0,7,1),12.62,"I")
        f.ball((4,11,5),10.1,"m")
        dart(f,(-16,0),(-16,18),7,2.63,"K")
        dart(f,(0,-4),(0,-20),11,2.31,"0")
        f.line([(-9,-21),(9,-21)],3,1.89,"H")
    elif m=="double_blast":
        for i in [-1,1]:
            f.plate(radial(i*10,i*7,16,7,19,8),i*6,3,"!" if i<0 else "X")
            f.plate(radial(i*10,i*7,9,6,19,5),i*6+4,3,"W")
    elif m=="invert_heal":
        plus(f,(-10,3,0),10.6,"~")
        f.plate(radial(10,-3,11,6,90,6),0,5,"!")
        dart(f,(-8,16),(18,16),9,2.82,"0")
        dart(f,(8,-16),(-18,-16),9,2.82,"K")
    elif m=="blind_side":
        f.ball((0,2,1),(19,13,8),"w")
        f.ball((0,2,8),9,"m").ball((0,2,14),6,"j")
        f.ball((-3,6,18),1.86,"w")
        f.line([(-18,-17),(18,20)],22,3.39,"!")
    elif m=="card_split":
        for i in (-1,1):
            f.plate([(i*4,17),(i*15,17),(i*18,-16),(i*1,-16),
                     (i*6,-3),(i*1,2)],1,4,"w" if i<0 else "T")
            dart(f,(i*12,3),(i*26,3),10,2.27,"!")
    elif m=="card_ace":
        f.ball((0,-3,0),15,"H")
        f.ball((0,-3,4),12.28,"0")
        f.ball((-4,2,15),3,"W")
        crown(f,0,13,11,10.14,"y")
    return f


def build():
    for name in entries():
        (OUT/name).mkdir(exist_ok=True)
    def write(group,name,scene):
        if isinstance(scene,Form):
            scene=[scene.part(turn=(0,-5,0))]
        image=render_icon(scene,6)
        if name.endswith("_court_flip"):
            letter=name[0].upper()
            mask=rank_mask(letter).resize((48 if letter=="J" else 57,62),Image.Resampling.LANCZOS)
            image.paste("#192137",(126-mask.width//2,57),mask)
        image.save(OUT/group/(name+".png"))
    for n in entries()["portrait"]:
        # The active pip count belongs to the live actor, never its portrait.
        pose={"pip_"+str(i):{"scale":(0,0,0)} for i in range(1,11)} if n.startswith("suit_") else None
        write("portrait",n,actor(n,pose=pose))
    for n,moves in MOVES.items():
        for m in moves:
            if n in PIPS:
                scene=soldier(m)
            elif n in TWINS:
                scene=jester(m,n==TWINS[1])
            else:
                rank,s=n.split("_")
                scene=court(rank,s,m)
            write("intent",n+"_"+m,scene)
    for s in SUITS:
        write("suit",s,sign(Form(),s,0,0,0,20))
        write("route","palace_"+s,actor("card_palace_"+s))
    for m in HANDS:
        write("hand",m,hand(m))
    for m in RULES:
        write("law",m,law(m))
    for m in STATE:
        write("status",m,actor(m) if m=="card_pip" else law(m))


if __name__=="__main__":
    build()
