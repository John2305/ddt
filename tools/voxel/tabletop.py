"""Night table, encounter thumbnails and an example of the four branching lanes."""
from math import sin, cos, pi
from functools import lru_cache
import argparse

import numpy as np
from PIL import Image, ImageDraw, ImageOps

from stage import Stage, THEMES, mix, rgb, render, theme
from preview import actor, shot, clips, fitted, PLAYERS
from journey import icon
from atlas import stamp
from pack import SUITS, RANKS


FACES=THEMES/"cards"
OUT=THEMES/"covers"
GILT="#EDBF72"
SEA="#7EF8DA"
DARK="#101B29"


@lru_cache(maxsize=120)
def face(n,w):
    return Image.open(FACES/(n+".png")).resize((w,round(w*1.5)),Image.Resampling.LANCZOS)


def mono(pic,amount=1):
    gray=ImageOps.grayscale(pic).convert(pic.mode)
    if "A" in pic.getbands():
        gray.putalpha(pic.getchannel("A"))
    return Image.blend(pic,gray,amount)


def paste(im,fg,x,y,angle=0):
    if angle:
        fg=fg.rotate(angle,Image.Resampling.BICUBIC,expand=True)
    stamp(im,fg,round(x),round(y))


def rank(s,n):
    return s+"_"+RANKS[n-1].lower()


def deck():
    im=Image.new("RGB",(1648,988),"#162938")
    keys=[rank(s,i) for s in SUITS for i in range(1,14)]
    keys+=["joker_color","joker_plain","back"]
    for j,key in enumerate(keys):
        paste(im,face(key,110),84+148*(j%11),101+196*(j//11))
    return im


class Table(Stage):
    def __init__(self,width=1600):
        super().__init__("suits",width=width,base=3.8,seed=24)

    def sky(self):
        super().sky()
        t=self.t["table"]
        layer=next(v for v in self.t["layers"] if "card_lamp" in v["models"])
        _,x,top,h=layer["layout"][0]
        height=top-h*t["lamp_drop"]
        d=ImageDraw.Draw(self.im,"RGBA")
        for s in (-1,1):
            for offset in (1.65,3.63,5.17):
                x0=(x+s*.52)*self.u
                d.polygon([(x0,self.y-height*self.u),((x+s*offset)*self.u,self.y),
                           ((x+s*(offset-.38))*self.u,self.y)],fill=(252,196,98,9))
        self.light(x,height-1.2,8,t["glow"],.28)
        self.light(x,height,3,t["glow"],.59)
        self.light(x,height,1.22,(255,252,186),.86)
        return self

    def ground(self):
        u,y,w,c=self.u,self.y,self.w,self.c
        d=ImageDraw.Draw(self.im)
        for z,k in [(-.47,"foliage"),(-.42,"root"),(-.36,"tips"),(-.33,"grass"),
                    (.11,"root"),(.16,"tips"),(.19,"root"),(.42,"deep"),
                    (.5,"clay"),(1.15,"deep")]:
            d.rectangle((0,y+z*u,w,self.h),fill=c[k])
        d=ImageDraw.Draw(self.im,"RGBA")
        for i in range(180):
            x=i*w/180
            d.line((x,y+.31*u,x+.056*u,y+.31*u),fill=(244,204,138,178),width=2)
        for k in range(12):
            points=[(x,y+u*(.5+.05*k+.03*sin(x*.04+k))) for x in range(0,w,6)]
            d.line(points,fill=(221,159,103,29),width=2)
        for k in range(24):
            x=u*(k+.5)
            d.polygon([(x-.071*u,y+.79*u),(x,y+.63*u),(x+.071*u,y+.79*u),
                       (x,y+.95*u)],fill=(249,197,94,183))
        for i in range(20):
            self.place(self.r.choice(self.t["ground"]["embedded"]),i*1.29,
                       -self.r.uniform(1.8,3.7),self.r.uniform(.21,.84),roll=self.r.randint(-50,50),
                       shadow=False,tint=c["deep"],fog=.64)
        return self

    def plate(self,x,y,roll=0,back=False,scale=1):
        self.place("card_back" if back else "card_face",x,y,scale=scale*2.09,
                   shadow=False,roll=roll,tint=self.c["hills"],fog=.14)

    def stack(self,x,base=0):
        for s in (-1,1):
            self.plate(x+s*.48,base+.785,s*28,s==1)
        self.plate(x,base+1.74,90,True,1.21)
        return base+2.28

    def soldier(self,s,x,y,pips,action="idle",tick=0):
        n="suit_"+s
        pose=clips(n)[action].sample(tick)
        for i in range(1,11):
            if i>pips or pips==1:
                pose["pip_"+str(i)]={"scale":(0,0,0)}
        if pips==1:
            pose["pip_ace"]={"scale":(1,1,1)}
        k=self.u/40
        scene=actor(n,pose=pose,scale=1.5 if pips==1 else 1)
        side=round(3.8*self.u)
        im=shot(scene,side,side,k,(0,0,0),ss=3)
        paste(self.im,im,x*self.u,self.y-y*self.u)


def players(s):
    s.place("tide",2.4,action="aim",tick=44,mirror=True)
    s.place("star",4.12,action="charge",tick=24,mirror=True)
    s.place("post",6.1,action="shoot",tick=4)


def signal(s,x,y,n):
    paste(s.im,icon("law",n,round(1.03*s.u)),s.u*x,s.y-s.u*y)


def threat(s,x):
    d=ImageDraw.Draw(s.im)
    for r in (1.03,1.26):
        d.ellipse(((x-r)*s.u,s.y-.17*r*s.u,(x+r)*s.u,s.y+.17*r*s.u),
                  outline=rgb(s.t["table"]["warning"]),width=max(3,round(.04*s.u)))
    fg,ox,oy=render("star",round(s.u),"charge",24,yaw=PLAYERS["star"],px=s.u/40)
    fg=mono(ImageOps.mirror(fg))
    s.im.paste(fg,(round(4.12*s.u+ox-fg.width),round(s.y-oy)),fg)


def hand(im):
    d=ImageDraw.Draw(im)
    u=im.width/1600
    d.rounded_rectangle(tuple(round(v*u) for v in (486,768,1114,890)),
                        fill=DARK,radius=int(22*u),outline=GILT,width=2)
    for i,k in enumerate(["spade_8","spade_9","spade_10","spade_j","spade_q"]):
        paste(im,face(k,round(72*u)),(551+i*96)*u,829*u)
    paste(im,icon("hand","hand_straight_flush",round(109*u)),1039*u,829*u)


def room(phase=0,w=1600):
    s=Table(w).set()
    players(s)
    if phase==0:
        s.stack(14.14)
        s.stack(16.16)
        s.stack(15.15,2.28)
        s.soldier("spade",10.1,0,6,"spade_thrust",18)
        s.soldier("heart",15.15,4.56,8,"heart_mend",22)
        s.soldier("diamond",19,0,1)
        s.soldier("club",21.7,0,10,"club_swing",23)
        s.place("shot_fork",11.58,1.49,shadow=False,roll=11)
        for i in range(4):
            s.place("card_pip",10.72+.33*i,.25+.63*sin(i*.96),action="roll",tick=i*6,scale=1.48)
    elif phase==1:
        s.place("card_palace_heart",17.3,.21,h=5.8,tint=s.c["hills"],fog=.65)
        s.stack(16.6)
        s.place("jack_heart",13.08,action="jack_guard",tick=29)
        s.place("king_heart",16.6,2.28,action="king_order",tick=33)
        s.place("queen_heart",20.72,action="queen_fan",tick=24)
        s.soldier("heart",11.27,0,3)
        s.place("shot_normal",9,1.1,shadow=False)
    elif phase==2:
        s.stack(16.9)
        s.place("joker_color",16.9,2.28,action="joker_rule",tick=34)
        signal(s,19.32,3.57,"half_gravity")
        s.im=mono(s.im,.50)
        # Post-lighting greys on the plain suit, with a fully coloured live warning.
        fg,ox,oy=render("joker_plain",110,"joker_juggle",24,px=s.u/40)
        fg=mono(fg)
        s.im.paste(fg,(round(12.43*s.u-ox),round(s.y-oy)),fg)
        threat(s,4.15)
    else:
        s.im=mono(s.im)
        s.place("red_nose",15.07,1.02,h=.52,shadow=False)
        threat(s,4.15)
        s.light(15.07,1.02,.79,(255,72,41),.23)
    if phase==0:
        hand(s.im)
    return s.im


def panel():
    im=Image.new("RGB",(2166,1222),DARK)
    for i in range(4):
        frame=room(i,1080)
        im.paste(frame,(1086*(i%2),614*(i//2)))
    return im


def cloth():
    """An empty four-lane canvas. Keep the station count in live game data."""
    cfg=theme("suits")["table"]
    w,h=1600,960
    x,y=np.ogrid[-1:1:complex(h),-1:1:complex(w)]
    light=np.clip(1.17-.39*y*y-.42*x*x+.025*np.sin(710*(x+y))+.013*np.cos(496*(x-y)),0,1.4)
    im=Image.fromarray(np.uint8(light[:,:,None]*[19,78,69]))
    d=ImageDraw.Draw(im,"RGBA")
    for b,color,line in [(7,"#322833",12),(14,"#986245",8),(19,"#EDC990",3),
                         (26,"#372C32",8),(39,"#B6945D",2),(46,"#866846",1)]:
        d.rounded_rectangle((b,b,w-b,h-b),68-b,outline=color,width=line)
    for i,(s,x0) in enumerate(zip(SUITS,cfg["lane_x"])):
        ink=("#5368A1","#BB485D","#E89346","#309973")[i]
        d.rounded_rectangle((x0-148,148,x0+148,921),65,fill=(8,15,25,47),
                            outline=(232,186,116,103),width=2)
        for y0 in (198,866):
            for j in (-1,1):
                badge=icon("suit",s,41)
                badge.putalpha(badge.getchannel("A").point(lambda v:int(v*.71)))
                paste(im,badge,x0+j*113,y0)
        for k in range(-2,3):
            a=x0+k*17
            d.polygon([(a-6,324),(a,315),(a+6,324),(a,333)],fill=ink)
    for s in (-1,1):
        for offset in (0,6):
            d.line((800+116*s,81+offset,800+522*s,81+offset),fill=(238,178,87,142),width=2)
        for i in range(3):
            a=800+s*(544+i*29)
            d.polygon([(a-11,84),(a,72),(a+11,84),(a,96)],fill=GILT)
    return im


def road():
    im=cloth()
    cfg=theme("suits")["table"]
    lanes=cfg["lane_x"]
    rows=cfg["road_y"]
    d=ImageDraw.Draw(im)
    for i,(key,x) in enumerate(zip(SUITS,lanes)):
        shade=GILT if i in (0,2) else "#65857E"
        # Clubs have run dry. Leave an actual break and turn the last
        # playable branch into a single exit, separate from cleared nodes.
        d.line((x,rows[2] if i==3 else 285,x,879),fill=shade,width=5)
        if i!=3:
            d.line([(x,210),(x,143),(800,119)],fill=shade,width=4)
        if i<3:
            y=rows[[1,3,2][i]]
            for dx in range(0,340,20):
                d.line((x+dx,y,x+dx+9,y),fill=SEA,width=4)
            for side in ((-1,) if i==2 else (-1,1)):
                cx=x+180+side*22
                d.line([(cx-side*15,y-13),(cx,y),(cx-side*15,y+13)],fill=SEA,width=5)
        paste(im,icon("route","palace_"+key,154),x,235)
        if i in (0,2):
            paste(im,icon("route","cleared",52),x+66,265)
        for j,y in enumerate(rows):
            w=42
            if i==3 and j<2:
                for a in range(0,360,30):
                    d.arc((x-w,y-w,x+w,y+w),a,a+16,fill="#506961",width=3)
                continue
            color=SEA if (i,j)==(1,1) else shade
            d.ellipse((x-w,y-w,x+w,y+w),DARK,color,4)
            which=(j*3+i*2)%10+1
            fg=face(rank(key,which),42)
            if i in (0,2):
                fg=mono(fg,.68)
                fg.putalpha(fg.getchannel("A").point(lambda v:round(v*.66)))
                paste(im,fg,x,y)
                paste(im,icon("route","cleared",41),x+23,y+16)
            else:
                paste(im,fg,x,y)
            if (i,j)==(1,1):
                d.ellipse((x-50,y-50,x+50,y+50),outline=SEA,width=3)
                paste(im,icon("route","current",44),x+68,y)
    for i,n in enumerate(("joker_color","joker_plain")):
        paste(im,face(n,78),753+i*94,90)
    return im


def cover():
    s=Table(1200).set()
    s.light(9,4.32,6.3,(150,81,163),.48)
    s.light(15.66,4.05,6.25,(98,153,177),.43)
    art=s.im
    for i,n in enumerate(["spade_9","diamond_k","back","heart_6","back","club_8"]):
        x,y,a,w=[(171,198,33,92),(307,213,19,124),(51,342,59,116),
                   (978,230,-25,114),(1141,133,-37,97),(1092,314,-62,102)][i]
        paste(art,face(n,w),x,y,a)
    for x,n,turn in [(753,"joker_plain",-9),(475,"joker_color",10)]:
        sprite=fitted(actor(n,"idle",34 if turn>0 else 18,turn=turn),340,393,pitch=6,ss=3)
        stamp(art,mono(sprite) if turn<0 else sprite,x,268,shadow=8)
    for i,key in enumerate(SUITS):
        pose=clips("suit_"+key)["idle"].sample(0)
        for j in range([3,6,5,8][i]+1,11):
            pose["pip_"+str(j)]={"scale":(0,0,0)}
        fg=fitted(actor("suit_"+key,pose=pose),169,167,pitch=7,ss=3)
        stamp(art,fg,[223,363,851,991][i],416+16*(i%2),shadow=6)
    for j,a in enumerate((29,10,-10,-29)):
        paste(art,face(rank(list(SUITS)[j],1),80),517+57*j,433-12*sin(j*pi/3),a)
    dark=Image.linear_gradient("L").point(lambda n:int(231*(n/255)**1.21)).resize((1200,185))
    art.paste(DARK,(0,490,1200,675),dark)
    return art


def publish():
    cover().save(OUT/"suits.png")
    cloth().save(OUT/"suits_route.png")


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("what",choices=["publish","panel","deck","road","room"])
    parser.add_argument("-o")
    parser.add_argument("--phase",type=int,choices=range(4),default=0)
    args=parser.parse_args()
    if args.what=="publish":
        publish()
    elif not args.o:
        parser.error("a preview needs -o")
    else:
        picture=room(args.phase) if args.what=="room" else globals()[args.what]()
        picture.save(args.o,quality=96)
