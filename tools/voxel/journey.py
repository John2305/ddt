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


def strata(bed=False):
    data=INFO["depth"]
    trench=INFO["trench"]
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
        if i==4 and bed:
            y=723+n.randrange(-5,5)
            size=min(size,58)
        if i==0:
            size*=.62
        if data["glow"][i]:
            bloom(im,x,y,76,0xffc452 if i==3 else 0x59e0fd,data["glow"][i])
        piece(data["embedded"][i],x,y,size,46 if bed and i==4 else 68,im,yaw=n.randint(-16,16),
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
    if bed:
        # A solid band only belongs to a map with an actual rock floor.
        y0=752
        d.rectangle((0,y0,1600,810),fill=rgb(trench["bed_colour"]))
        for i in range(-1,22):
            x=i*81+24
            d.rounded_rectangle((x,y0+4,x+79,y0+55),radius=12,
                                fill=rgb(0x3B4657),outline=rgb(trench["bed_edge"]),width=3)
            for j in (14,65):
                d.ellipse((x+j-4,y0+22,x+j+4,y0+30),fill=rgb(0x727C8A))
            d.polygon([(x+31,y0+15),(x+42,y0+27),(x+53,y0+15),(x+53,y0+26),
                       (x+42,y0+38),(x+31,y0+26)],fill=rgb(0x263143))
        d.line((0,y0,1600,y0),fill=rgb(trench["bed_edge"]),width=6)
    for j,(x,y) in enumerate(((559,212),(1026,383),(674,569))):
        glow=trench["halo"][j]
        bloom(im,x,y,95,glow,.62)
        piece(trench["finds"][j],x,y,68,62,im,tone=(data["soil"][j],.19),shadow=4)
        for dx,dy in ((28,-23),(-29,14),(8,-31)):
            w=5 if dy==-23 else 3
            d.polygon([(x+dx,y+dy-w),(x+dx+w*.57,y+dy),(x+dx,y+dy+w),
                       (x+dx-w*.57,y+dy)],fill=rgb(glow))
    piece("trench_builder",504,66,97,94,im)
    piece("post",1095,87,104,66,im,yaw=52,mirror=True)
    piece("star",811,351,177,108,im,yaw=-52,pitch=16,roll=-19,action="fly",score=16)
    piece("iron_hog",375,80,87,70,im)
    piece("tide",1305,89,98,60,im,yaw=-52)
    return im


def tracks(im,x,y,blocked):
    cfg=INFO["trench"]
    d=ImageDraw.Draw(im)
    d.rounded_rectangle((x-96,y-44,x+96,y+42),30,"#0E1C31","#356068",3)
    for rank,key in enumerate(cfg["tracks"]):
        lit=rank<blocked
        cx=x+(rank-1)*59
        size=34+9*rank
        symbol=icon("status",key,size)
        if lit:
            for u in (cx-14,cx+14):
                d.line((u,y+23,u,y+34),fill="#FFD5A7",width=3)
            d.rounded_rectangle((cx-20,y+20,cx+20,y+29),3,"#FF8849")
            for u in (cx-13,cx,cx+13):
                d.line((u-2,y+28,u+2,y+21),fill="#FFF6DE",width=4)
        else:
            muted=Image.new("RGBA",symbol.size,rgb(cfg["clear"]))
            muted.putalpha(symbol.getchannel("A"))
            symbol=muted
        stamp(im,symbol,cx,y-9)


def banks():
    """Three illustrative cuts followed by an enlarged inspection of buried art."""
    art=Image.new("RGB",(1600,1170),"#0C1C30")
    art.paste(strata(True),(0,360))
    for i in range(3):
        w=524
        n=Random(197+7*i)
        ground=INFO["depth"]
        crop=Image.open(OUT/"route.png").crop((i*525,180,i*525+w,528)).convert("RGB")
        d=ImageDraw.Draw(crop)
        for j,col in enumerate(ground["soil"][:2]):
            y=(154,295)[j]
            d.rectangle((0,y,w,350),rgb(col))
            for _ in range(37):
                x=n.randint(5,w)
                v=y+n.uniform(10,128)
                r=n.uniform(2,6)
                d.ellipse((x-r*1.3,v-r,x+r*1.6,v+r),mix(col,ground["seam"][j],.4))
            d.line((0,y,w,y),rgb(ground["seam"][j]),10)
        left=211-22*i
        right=289+22*i
        y=201+49*i
        line=[(left,151),(left+7,178),(left+15,y-10),(left+21,y-8),(left+26,y),
              (right-20,y),(right-13,y-8),(right-3,176),(right,151)]
        d.polygon(line,"#132439")
        d.line(line,fill="#483138",width=4,joint="curve")
        d.line((left-6,151,left-11,164,left-8,175,left-15,186,left-13,195),fill="#5E3B36",width=3)
        d.line((left-9,175,left-22,169,left-24,171),fill="#5E3B36",width=2)
        for j in range(4+i):
            u=left+18 if j%2==0 else right-19
            v=n.randrange(161,y-10)
            piece("rock",u+n.randint(-6,6),v,n.randint(5,11),8,crop,
                  roll=n.randint(-60,60),tone=(ground["soil"][0],.75))
        for s in (-1,1):
            u=left-22 if s<0 else right+22
            for k in range(5):
                z=u+s*17*k+n.randint(-6,6)
                d.line((z-12,152,z+10,152),fill="#BB7C44",width=5)
                d.ellipse((z-3,148,z+n.randint(4,12),152),fill="#D5A872")
        for x in [left-3,right+2]:
            piece("rock",x,161,17,13,crop,tone=(ground["soil"][0],.6))
        enemy=["crawler","slinger","captain"][i]
        height=[39,69,96][i]
        piece(enemy,left-59,151-height*.5,128,height,crop,yaw=52,action="walk",score=9,shadow=4)
        piece("post",428,127,90,54,crop,yaw=52,mirror=True,action="aim",score=48)
        tracks(crop,255,61,i+1)
        for k in range(6):
            x=300+15*k
            y=138-21*sin(k*.53)
            d.ellipse((x-2,y-2,x+2,y+2),fill="#FFD27E")
        stamp(crop,icon("status","trench_stop",47),left-76,36)
        for u in (left-8,left-24):
            d.line((u,134,u,153),fill="#E8CC89",width=3)
        d.rounded_rectangle((left-30,132,left-2,141),2,"#FF8849")
        for u in (left-24,left-14,left-5):
            d.line((u-3,140,u+1,133),fill="#FFF6DE",width=3)
        art.paste(crop,(i*538,0))
    return art


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("kind",choices=["journey","collection","strata","banks"])
    parser.add_argument("-o",required=True)
    opts=parser.parse_args()
    globals()[opts.kind]().save(opts.o,quality=95)
