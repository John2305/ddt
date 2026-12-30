"""Inspect expedition route art, badges and relics at several scales."""
import argparse
from math import sin, cos, hypot, pi
from pathlib import Path
from random import Random
from functools import lru_cache

import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from atlas import OUT, ICONS, COLORS, INFO, AA, bloom, piece, stamp
from stage import rgb, mix
from preview import actor, shot, fitted, font, PLAYERS

SCHOOLS=list(INFO["schools"])
SYMBOLS=dict(zip("bem?xh",("battle","elite","camp","event","boss","hidden")))
PARTIES=["b","be","m?","be","x","b?","me","be","b?","be","mm","x"]
PLAN=[0,1,0,0,0,1,0,1,1,0,0,0]


@lru_cache
def icon(group,name,d):
    file=ICONS/group/(name+".png")
    img=Image.open(file)
    assert img.mode=="RGBA" and img.size==(256,256)
    return img.resize((d,d),AA)


def journey(here=5):
    """Illustrative branching. Real layer counts and choices come from the run."""
    im=Image.open(OUT/"route.png").convert("RGB")
    w,h=im.size
    dx,dy=COLORS["inset"]
    pts=[]
    for i,keys in enumerate(PARTIES):
        xc=round(dx+(w-2*dx)*i/(len(PARTIES)-1))
        yc=round(h*.503+sin(i*1.6+.2)*38)
        pts.append([(xc,yc+210*j-105*(len(keys)-1)) for j in range(len(keys))])
    d=ImageDraw.Draw(im,"RGBA")
    for i,row in enumerate(pts[:-1]):
        for j,p in enumerate(row):
            for k,q in enumerate(pts[i+1]):
                link=(j==PLAN[i] and k==PLAN[i+1] and i<here)
                active=i==here and j==PLAN[i]
                x,y=p
                u,v=q
                count=round(hypot(u-x,v-y)/15)
                if link or active:
                    r=6 if link else 4
                    d.line((p,q),fill=(10,28,48,195),width=r+5)
                    d.line((p,q),fill=rgb(COLORS["trail" if link else "next"]),width=r)
                else:
                    for n in range(3,count-2):
                        if len(row)==len(pts[i+1])==2 and j!=k and j==1 and abs(n/count-.5)<.085:
                            continue
                        cx=x+(u-x)*n/count
                        cy=y+(v-y)*n/count
                        d.ellipse((cx-2,cy-2,cx+2,cy+2),fill=(190,211,218,131))
    for i,row in enumerate(pts):
        for j,(x,y) in enumerate(row):
            key=SYMBOLS[PARTIES[i][j]]
            seen=i<=here and j==PLAN[i]
            ask=i==here+1
            future=i>here+3 and key!="boss"
            r=53 if key=="boss" else 42 if ask or seen else 37
            if i==here and seen:
                bloom(im,x,y,112,COLORS["trail"],.92)
            rim=rgb(COLORS["next" if ask else "trail" if seen else "future"])
            if seen or ask:
                d.ellipse((x-r-7,y-r-7,x+r+7,y+r+7),outline=(*rim,164),width=2)
            d.ellipse((x-r,y-r+6,x+r,y+r+6),fill=(7,15,37,169))
            d.ellipse((x-r,y-r,x+r,y+r),fill=(21,43,62,246),outline=rim,width=3)
            art=icon("route","hidden" if future else key,round(1.58*r))
            if i<=here and not seen:
                art=art.copy()
                art.putalpha(art.getchannel("A").point(lambda a:int(.45*a)))
            stamp(im,art,x,y)
            if seen and i<here:
                stamp(im,icon("route","cleared",43),x+23,y+28)
            if seen and i==here:
                stamp(im,icon("route","current",68),x-12,y-56,4)
    return im


def collection():
    order=[("route",k) for k in COLORS["stations"]]
    order.extend(("school",k) for k in SCHOOLS)
    order.extend(("relic",p.stem) for p in sorted((ICONS/"relic").glob("*.png")))
    assert len(order)==47
    out=Image.new("RGB",(1632,1248),"#101f33")
    d=ImageDraw.Draw(out)
    for j,(group,name) in enumerate(order):
        i=j+(j>=15)
        x,y=i%8*204,i//8*208
        d.rounded_rectangle((x+4,y+4,x+199,y+203),18,fill="#1a3449" if (j//8+j)%2 else "#1b2b43")
        stamp(out,icon(group,name,132),x+102,y+77)
        stamp(out,icon(group,name,48),x+66,y+170)
        stamp(out,icon(group,name,32),x+138,y+170)
    return out


def strata():
    data=INFO["depth"]
    n=Random(194)
    im=Image.open(OUT/"route.png").crop((0,225,1600,570)).resize((1600,810),AA)
    sky=im.copy()
    d=ImageDraw.Draw(im)
    points=[]
    for i,(h,col) in enumerate(zip(data["threshold"],data["soil"])):
        y0=112+round(674*h)
        path=[(x,y0+sin(x/150+i*1.7)*13+cos(x/37)*5) for x in range(0,1609,8)]
        d.polygon(path+[(1610,820),(0,820)],fill=rgb(col))
        d.line(path,fill=rgb(data["seam"][i]),width=12,joint="curve")
        for j in range(95):
            x=n.randrange(1600)
            y=n.randrange(29,93)+y0
            r=n.uniform(1.2,7.6)
            d.ellipse((x-r*1.6,y-r,x+r*1.6,y+r),fill=mix(col,data["seam"][i],.31))
        for s in (1,-1):
            for j in range(2+i%2):
                x=round((j+.53)*515/(2+i%2)+n.uniform(-50,50))
                x=x if s==1 else 1600-x
                y=min(764,round(y0+57+n.uniform(-38,53)))
                points.append((i,x,y,n.uniform(37,126)))
    for i,x,y,size in points:
        if 540<=x<=1070:
            continue
        if data["glow"][i]:
            bloom(im,x,y,76,0xffc452 if i==3 else 0x59e0fd,data["glow"][i])
        piece(data["embedded"][i],x,y,size,68,im,yaw=n.randint(-16,16),
              roll=n.randint(-23,23),mirror=n.random()>.5,tone=(data["soil"][i],.34 if i<4 else .18))
    # The cut reveals a darker, recessed face of each band.
    mask=Image.new("L",im.size)
    left=[(553,67),(571,107),(591,122),(595,143),(618,154),(621,192),
          (614,199),(619,251),(626,291),(630,316),(657,328),(663,334),
          (660,346),(655,357),(657,380),(696,426),(700,472),(693,505),
          (706,557),(736,582),(742,637),(754,675),(789,695)]
    right=[(1070,67),(1041,113),(1011,143),(1010,160),(984,195),
           (971,231),(975,278),(958,314),(966,345),(938,366),
           (940,419),(907,467),(900,523),(907,552),(900,595),(881,618),
           (879,649),(858,685),(822,699)]
    edge=left+right[::-1]
    ImageDraw.Draw(mask).polygon(edge,255)
    deep=im.copy()
    deep.paste((4,14,35),(0,0,1600,810),Image.new("L",im.size,193))
    deep.paste(sky,(0,0),Image.linear_gradient("L").resize(im.size).point(
        lambda v:round(255*max(0,min(1,(128-v)/99))**2)))
    im.paste(deep,(0,0),mask)
    d=ImageDraw.Draw(im,"RGBA")
    for s,path in [(1,left),(-1,right)]:
        for (x,y),(u,v) in zip(path[1:],path[2:]):
            d.polygon([(x-3*s,y),(u-3*s,v),(u+11*s,v-6),(x+17*s,y-8)],
                      fill=(7,17,30,n.randint(48,129)))
            d.line((x,y,u,v),fill=(175,198,190,n.randint(30,91)),width=n.randint(1,4))
        for x,y in path[2::4]:
            piece("rock",x-2*s,y+6,n.uniform(14,35),24,im,tone=(0x222742,.47),roll=n.randint(-45,45))
    for x,y in [(777,692),(820,698),(802,703),(850,689)]:
        piece("exp_shale",x,y,n.randint(25,59),25,im,tone=(0x28475a,.37))
    piece("crawler",517,85,80,51,im,yaw=52)
    piece("post",1095,84,104,66,im,yaw=52,mirror=True)
    piece("star",873,351,177,108,im,yaw=-52,pitch=16,roll=-19,action="fly",score=16)
    return im


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("kind",choices=["journey","collection","strata"])
    parser.add_argument("-o",required=True)
    opts=parser.parse_args()
    globals()[opts.kind]().save(opts.o,quality=95)
