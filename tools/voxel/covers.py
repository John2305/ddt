"""Menu portraits and title choreography. Render only from local sculpture data."""
from functools import lru_cache
from pathlib import Path
import argparse
import math

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from stage import Stage, THEMES, theme, render
from preview import actor, bounds, shot, rotation, PLAYERS
from capture import look

OUT=THEMES/"covers"
WORLDS="jungle temple letters tower orchard".split()


def vignette(im,weight=.3):
    w,h=im.size
    y,x=np.ogrid[-1:1:complex(h),-1:1:complex(w)]
    edge=np.minimum(1,(x*x+.54*y*y)**1.4)
    bottom=np.clip((y-.30)/.7,0,1)
    strength=weight*edge+.36*bottom*bottom
    mask=Image.fromarray(np.uint8(255*np.clip(strength,0,.91)))
    im.paste((13,17,35),(0,0,w,h),mask)
    return im


def shade(im,px,py,r,depth,alpha=124):
    d=ImageDraw.Draw(im,"RGBA")
    for f,v in ((1.2,.13),(1,.26),(.82,.42),(.58,.55)):
        d.ellipse((px-r*f,py-depth*f,px+r*f,py+depth*f),fill=(10,19,35,round(alpha*v)))


def sticker(n,h,action,tick,yaw,roll,mirror,pitch=10):
    """Fit visible pixels to the requested height. Preserve mesh aspect ratios."""
    scene=actor(n,action,tick,turn=yaw,roll=roll,mirror=mirror)
    lo,hi=bounds(scene,pitch)
    center=rotation(-pitch,0,0) @ np.r_[(lo+hi)*.5,0]
    scale=(h*1.16)/max(hi[1]-lo[1],1)
    w,k=np.ceil((hi-lo)*scale).astype(int)+8
    im=shot(scene,w,k,scale,center,pitch=pitch,ss=2)
    im=im.crop(im.getbbox())
    return im.resize((round(im.width*h/im.height),h),Image.Resampling.LANCZOS)


class Cover:
    def __init__(self,key):
        s=Stage("tower_4" if key=="tower" else key,1200,base=4.13)
        self.s=s
        s.sky().air().ground()
        self.im=s.im.filter(ImageFilter.GaussianBlur(1.6))
        self.s.im=self.im
        # Keep the lettering band clear of high contrast details.
        color=s.c["foliage"]
        self.im.paste(color,(0,0,1200,675),Image.new("L",self.im.size,55))
        self.w,self.h=self.im.size

    def halo(self,x,y,r,color,strength):
        self.s.light(x*self.w/self.s.u,(self.s.y-y*self.h)/self.s.u,
                     r*self.h/self.s.u,color,strength)

    def put(self,n,x,feet,height,action="idle",tick=0,yaw=None,roll=0,mirror=False,
            ground=True,dim=0.,pitch=10):
        # The positions are fractions of card dimensions. Measure at the sprite's
        # lowest visible point, including any loose projectiles.
        art=sticker(n,round(height*self.h),action,tick,
                    look(n) if yaw is None else yaw,roll,mirror,pitch)
        if dim:
            alpha=art.getchannel("A")
            art=Image.blend(art,Image.new("RGBA",art.size,(14,30,42)),dim)
            art.putalpha(alpha)
        left,top=round(self.w*x-art.width/2),round(self.h*feet-art.height)
        if ground:
            shade(self.im,x*self.w,feet*self.h-8,art.width*.41,art.height*.06)
        self.im.paste(art,(left,top),art)

    def finish(self):
        return vignette(self.im)


def jungle():
    c=Cover("jungle")
    c.halo(.52,.36,.65,(255,221,109),.86)
    c.put("grove",.03,.73,.93,yaw=-20,dim=.29)
    c.put("grove",.97,.74,.8,dim=.26)
    c.put("old_tree",.52,.716,.656,"charge",78,yaw=20,mirror=True)
    c.put("captain",.225,.74,.316,"ram",15,yaw=43)
    c.put("spark",.785,.722,.22,"explode",16,yaw=33,mirror=True)
    for x,y,h in [(.28,.26,.032),(.19,.41,.021),(.74,.33,.036),(.68,.49,.025),
                  (.81,.23,.018),(.34,.54,.018),(.42,.29,.016)]:
        c.halo(x,y,h*3.25,(252,224,111),.62)
        c.put("pollen",x,y,h,ground=False)
    c.put("fern",.045,.84,.43,yaw=-22,dim=.27)
    c.put("fern",.963,.91,.48,yaw=24,dim=.26)
    return c.finish()


def temple():
    c=Cover("temple")
    c.halo(.53,.29,.59,(255,169,72),.79)
    c.put("watch_lion",.12,.691,.409,yaw=38,dim=.36)
    c.put("lamp_post",.974,.71,.68,yaw=14,mirror=True,dim=.25)
    c.halo(.854,.32,.19,(255,163,39),.58)
    c.put("drake",.546,.705,.65,"inhale",54,yaw=41,mirror=True)
    c.halo(.254,.56,.33,(107,201,255),.61)
    c.put("ice_wall",.211,.72,.417,"enter",17,yaw=-10)
    c.put("spring",.201,.72,.137,"frozen",0,yaw=-10)
    return c.finish()


def letters():
    c=Cover("letters")
    for x in (.082,.918):
        c.halo(x,.382,.51,(253,137,50),.72)
        c.put("torch",x,.592,.4,ground=False)
    c.halo(.5,.415,.55,(156,94,236),.54)
    c.put("bat",.243,.354,.216,"walk",8,yaw=-11,roll=-9,ground=False)
    c.put("snake",.223,.69,.28,"idle",15,yaw=12)
    c.put("hob",.769,.686,.335,"idle",11,yaw=-11)
    c.put("mirror",.505,.691,.58,"idle",20,yaw=-7)
    c.put("mimic",.739,.305,.223,"reveal",24,roll=13,ground=False)
    return c.finish()


def tower():
    c=Cover("tower")
    c.halo(.5,.381,.59,(73,119,226),.68)
    for x,h,r in [(.105,.15,-12),(.246,.11,14),(.814,.17,-19),(.94,.094,25)]:
        c.put("brass_gear",x,.242+h*.48,h,roll=r,yaw=23,ground=False)
    c.put("clock",.499,.662,.598,"idle",19,roll=-6,ground=False)
    c.put("glob",.23,.712,.301,"idle",0,yaw=-10)
    c.put("glob_small",.713,.71,.172,"idle",22,yaw=-22)
    c.put("glob_mid",.847,.705,.224,"idle",2,yaw=-9)
    return c.finish()


def orchard():
    c=Cover("orchard")
    c.halo(.51,.35,.56,(255,238,119),.61)
    c.put("pippin",.025,.71,.713,yaw=22,dim=.21)
    c.put("pippin",.99,.71,.735,yaw=-28,dim=.21)
    c.put("fruit_down",.207,.355,.184,"drop",10,roll=14,ground=False)
    c.put("fruit_up",.65,.216,.164,"rise",18,roll=-17,ground=False)
    c.put("roller",.461,.715,.476,"stuck",19)
    c.put("door",.819,.706,.419,"run",17,yaw=18,roll=-4)
    c.put("daisy",.091,.88,.273,roll=21,dim=.27)
    c.put("daisy",.955,.84,.214,roll=-25,dim=.21)
    return c.finish()


def covers(names):
    OUT.mkdir(exist_ok=True)
    for name in names:
        pic=globals()[name]()
        assert pic.size==(1200,675) and pic.mode=="RGB"
        pic.save(OUT/(name+".png"))
        print(name,pic.size,flush=True)


def landscape():
    s=Stage("title",1920,base=2.7,seed=8)
    x=np.arange(s.w)/s.w
    elevation=np.interp(x,[0,.3,.385,.445,.521,.614,.706,.8,.89,1],
                         [.17,.36,.74,1.16,1.16,1.715,1.715,1.19,1.19,.42])
    # Ease the transition into each flat patch on which an elbow rests.
    pad=np.pad(elevation,32,mode="edge")
    kernel=np.hanning(65)
    s.terrain(np.convolve(pad,kernel/kernel.sum(),mode="valid"))
    s.light(14,6.29,6.5,(255,196,96),.39)
    for at,y,h in [(8.52,.68,.81),(9.2,.72,.53),(13.5,1.4,.39),
                   (17.92,1.39,.54),(22.37,.92,.72),(23.12,.71,.48)]:
        s.place("daisy",at,y,h,roll=12 if at<15 else -12,shadow=False)
    for at in (8,8.9,22.5,23.44):
        s.place("clover",at,.61,.55,shadow=False)
    veil=Image.new("L",(s.w,1))
    a=np.clip((.46-x)/.23,0,1)
    veil.putdata(np.uint8(175*a*a*(3-2*a)).tolist())
    s.im.paste((13,37,61),(0,0,s.w,s.h),veil.resize(s.im.size))
    return vignette(s.im,.21)


@lru_cache
def title_data():
    return theme("title")["title"]


@lru_cache(maxsize=364)
def rider(n,t,scale,mirror):
    im,ox,oy=render(n,320,"idle",t,PLAYERS[n],0,scale)
    if mirror:
        im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        ox=im.width-ox
    return im,ox,oy


def title_frame(back,t):
    d=title_data()
    scene=back.copy()
    w,h=scene.size
    px=d["pixels_per_voxel_at_1920"]*w/1920
    for n,(x,y),offset,flip in zip(d["players"],d["positions"],d["idle_phase"],d["mirrored"]):
        im,ox,oy=rider(n,(t+offset)%120,px,flip)
        shade(scene,w*x,h*y,15*px,1.9*px,98)
        scene.paste(im,(round(w*x-ox),round(h*y-oy)),im)
    # The plane glides through a shallow turn. The entire reset is off screen.
    u=(t%d["loop_ticks"])/d["loop_ticks"]
    a=math.tau*u
    x=d["plane_start"]+d["plane_span"]*u
    y=.182+.048*math.sin(a-.71)+.028*math.sin(2*a)
    if .34<x<1.135:
        yaw=96-16*math.cos(a)
        pitch=-12+6*math.cos(a-.71)+6*math.cos(2*a)
        scene3d=actor(d["plane"],turn=yaw,pitch=pitch,roll=23-8*math.cos(a))
        side=round(w*.27)
        im=shot(scene3d,side,side,px*d["plane_scale"],(0,0,0),pitch=13,ss=2)
        left=round(w*x-side/2)
        fade=np.clip(((left+np.arange(side))/w-.36)/.106,0,1)
        opacity=np.asarray(im.getchannel("A"))*fade*fade*(3-2*fade)
        scene.paste(im,(left,round(h*y-side/2)),Image.fromarray(np.uint8(opacity)))
    return scene


def title():
    back=landscape()
    back.save(OUT/"title_back.png")
    title_frame(back,title_data()["still_tick"]).save(OUT/"title.png")


def reel(path):
    back=Image.open(OUT/"title_back.png").convert("RGB").resize((960,540),Image.Resampling.LANCZOS)
    length=title_data()["loop_ticks"]
    assert title_frame(back,0).tobytes()==title_frame(back,length).tobytes()
    with open(path,"wb") as raw:
        for tick in range(length):
            raw.write(title_frame(back,tick).tobytes())
    print("RGB24",back.size,length,"frames at 60 Hz")


def panel(path):
    out=Image.new("RGB",(1446,1221),(22,29,45))
    for i,n in enumerate(["title"]+WORLDS):
        im=Image.open(OUT/(n+".png")).convert("RGB")
        out.paste(im.resize((720,405),Image.Resampling.LANCZOS),((i%2)*726,(i//2)*408))
    out.save(path,quality=94)


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("names",nargs="+",choices=WORLDS+["title","panel","reel"])
    p.add_argument("-o")
    a=p.parse_args()
    exports=[n for n in a.names if n in ("panel","reel")]
    if len(exports)>1:
        p.error("export panel and reel with separate output paths")
    if bool(exports)!=bool(a.o):
        p.error("use -o only with panel or reel, one output at a time")
    covers([n for n in a.names if n in WORLDS])
    if "title" in a.names:
        title()
    if "panel" in a.names:
        panel(a.o)
    if "reel" in a.names:
        reel(a.o)
