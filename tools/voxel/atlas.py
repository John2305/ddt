"""Illustrate the expedition chart and a sample 12-leg traversal, using local models."""
from pathlib import Path
from random import Random
from math import pi, sin, cos, atan2, hypot, radians
import argparse

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageOps
from preview import actor, fitted, clips
from stage import theme, rgb, mix, THEMES
from covers import vignette

OUT=THEMES/"covers"
ICONS=THEMES.parent/"icons"
INFO=theme("expedition")
COLORS=INFO["route"]
AA=Image.Resampling.LANCZOS


def stamp(canvas,img,x,y,shadow=0):
    px,py=round(x-img.width*.5),round(y-img.height*.5)
    if shadow:
        mask=Image.new("L",(img.width+shadow*6,img.height+shadow*6))
        mask.paste(img.getchannel("A"),(shadow*3,shadow*3))
        mask=mask.filter(ImageFilter.GaussianBlur(shadow)).point(lambda a:a*.59)
        left,top=px-3*shadow,py-2*shadow
        canvas.paste((4,11,31),(left,top,left+mask.width,top+mask.height),mask)
    canvas.paste(img,(px,py),img)


def piece(n,x,y,w,h,target,yaw=0,score=0,mirror=False,tone=None,alpha=1,
          pitch=10,roll=0,action="idle",shadow=0):
    sc=actor(n,action,score,turn=yaw,mirror=mirror)
    art=fitted(sc,round(w),round(h),pitch,ss=2,pad=.98)
    art=art.crop(art.getbbox())
    if roll:
        art=art.rotate(roll,resample=Image.Resampling.BICUBIC,expand=True)
    if tone:
        ink=Image.new("RGBA",art.size,rgb(tone[0]))
        ink.putalpha(art.getchannel("A"))
        art=Image.blend(art,ink,tone[1])
    if alpha<1:
        art.putalpha(art.getchannel("A").point(lambda a:a*alpha))
    stamp(target,art,x,y,shadow)


def bloom(im,x,y,r,c,k=1):
    mask=Image.radial_gradient("L").point(lambda b:round(255*k*max(0,1-b/181)**2))
    mask=mask.resize((2*r,2*r))
    im.paste(rgb(c),(x-r,y-r,x+r,y+r),mask)


def sky(w,h,cover=False):
    rng=Random(3701)
    im=Image.new("RGB",(w,h))
    d=ImageDraw.Draw(im)
    top,middle,bottom=(0x233a72,0x58b3bf,0xffc475) if cover else (0x0d1c3a,0x25566d,0x786382)
    for y in range(h):
        t=y/h
        c=mix(top,middle,t/.58) if t<.58 else mix(middle,bottom,min(1,(t-.58)/.32))
        d.line((0,y,w,y),fill=c)
    if cover:
        bloom(im,573,205,554,0xffde8a,.68)
        bloom(im,240,70,321,0x9863c1,.38)
    else:
        bloom(im,1178,320,540,0x2d957b,.47)
        bloom(im,350,245,366,0x615bb8,.37)
        bloom(im,1533,30,360,0xe39067,.43)
    d=ImageDraw.Draw(im,"RGBA")
    for i in range(255 if cover else 465):
        x,y=rng.randrange(w),rng.randrange(round(h*.88))
        r=rng.choice((.6,.8,1,1.4,2.2))
        ink=(246,240,213,rng.randint(33,193))
        d.ellipse((x-r,y-r,x+r,y+r),fill=ink)
        if i%22==0:
            r=4.8+rng.random()*5
            d.polygon([(x-r*.78,y),(x-1,y-1),(x,y-r),(x+1,y-1),
                       (x+r*.78,y),(x+1,y+1),(x,y+r),(x-1,y+1)],fill=ink)
    return im


def skyline(im):
    w,h=im.size
    rng=Random(824)
    for j,(base,ink) in enumerate(((.84,0x324962),(.918,0x1b384d),(.98,0x132a41))):
        d=ImageDraw.Draw(im)
        def ridge(x):
            t=2*pi*x/w
            return h*(base+.023*sin(4*t+j)+.016*cos(7*t-j)+.008*sin(14*t-j)-.09*cos(t))
        edge=[(x,ridge(x)) for x in range(0,w+6,4)]
        d.polygon(edge+[(w,h),(0,h)],fill=rgb(ink))
        for i in range(16):
            x=w*(i+rng.random())/16
            size=rng.uniform(41,96)
            n=rng.choice(["thicket","grove","pippin","karst"])
            piece(n,x,ridge(x)-size*.21,size*1.67,size,im,mirror=i%2==1,tone=(ink,.93))
        if j==1:
            d.polygon([(w*.821,h*.886),(w*.89,h*.784),(w*.923,h*.739),(w*.946,h*.667),
                       (w*.979,h*.639),(w,h*.662),(w,h),(w*.82,h)],fill=rgb(ink))
            for name,x,y,size in [("sanctuary",.24,.89,148),("steeple",.91,.684,230),
                                  ("cupola",.976,.702,186),("steeple",.954,.584,269),
                                  ("cupola",.86,.782,123),("hall_hash",.512,.97,89)]:
                piece(name,w*x,h*y,size*2,size,im,tone=(ink,.76))
    return im


def chart():
    w,h=COLORS["size"]
    im=sky(w,h)
    d=ImageDraw.Draw(im,"RGBA")
    for i in range(-5,8):
        points=[(x,155+i*93+.00015*(x-862)**2) for x in range(0,w+8,8)]
        d.line(points,fill=(150,222,216,22),width=1)
    for i in range(-10,11):
        d.line([(800+(125+.000042*(y-344)**2)*i,y) for y in range(0,h+4,4)],
               fill=(150,222,216,22),width=1)
    # Broken constellations fill the margin without suggesting playable forks.
    for path in [[(189,125),(254,84),(296,97),(350,46),(432,60)],
                 [(828,46),(880,65),(928,41),(996,92),(1089,80)],
                 [(1200,535),(1260,546),(1312,492),(1346,569)]]:
        d.line(path,fill=(242,239,191,72),width=1)
        for i,(x,y) in enumerate(path):
            r=(2,3,1.8,4)[i%4]
            d.ellipse((x-r,y-r,x+r,y+r),fill=(250,237,166,165))
    for x,y,size in [(61,224,242),(321,119,145),(580,44,195),(1190,89,176),
                     (1412,156,167),(1530,297,253),(460,642,208),(1024,585,117)]:
        piece("cloud",x,y,size,size*.6,im,tone=(0x296580,.6),alpha=.45)
    piece("crescent",1429,83,148,144,im,tone=(0x80c9cd,.36))
    skyline(im)
    vignette(im,.25)
    piece("exp_compass",121,104,185,178,im,roll=-27,tone=(0xc3b477,.17),alpha=.65)
    # A thin outer gilding stays well outside the moving stations.
    d=ImageDraw.Draw(im,"RGBA")
    d.rounded_rectangle((9,9,w-10,h-10),radius=26,outline=(236,202,135,97),width=2)
    for x in range(60,w-45,20):
        for edge,s in [(10,1),(h-11,-1)]:
            d.line((x,edge,x,edge+s*(9 if x%100==0 else 4)),fill=(237,223,166,110),width=1)
    return im


def cover():
    im=sky(1200,675,True)
    for x,y,size in [(50,178,296),(275,114,125),(468,44,232),(805,178,186),
                     (1040,53,155),(1170,290,188),(827,386,160),(39,379,243)]:
        piece("cloud",x,y,size,size*.55,im,tone=(0xe5c6d4,.38),alpha=.7)
    skyline(im)
    piece("exp_compass",601,244,536,507,im,yaw=-12,pitch=12,roll=-55,shadow=19)
    d=ImageDraw.Draw(im,"RGBA")
    for t in np.arange(-.79,2.54,.079):
        x,y=600+481*cos(t),212+190*sin(t)
        r=4.08
        d.ellipse((x-r,y-r,x+r,y+r),fill=(255,242,179,207))
    for n,x,y,w,h,yaw,t,roll in [("tide",214,259,389,179,-52,26,11),
                                 ("star",904,237,505,207,-52,11,9),
                                 ("post",466,360,624,303,52,4,9)]:
        piece(n,x,y,w,h,im,yaw=yaw,score=t,mirror=n!="post",roll=roll,
              pitch=17,action="fly",shadow=10)
    return vignette(im,.19)


if __name__=="__main__":
    OUT.mkdir(exist_ok=True)
    chart().save(OUT/"route.png")
    cover().save(OUT/"expedition.png")
