"""Four lighting studies for the letter vault. No client state is needed."""
from math import atan2, degrees, pi, cos, sin
import argparse

import numpy as np
from PIL import Image, ImageDraw, ImageChops, ImageFilter
from stage import Stage, compare
from atlas import bloom, piece, stamp, OUT
from journey import icon
from covers import vignette
from shelf import sheet
from underworld import entries


def path(x,y,u,v,rise):
    return [(x+(u-x)*k,y+(v-y)*k+4*k*(1-k)*rise) for k in np.linspace(0,1,73)]


def px(s,point):
    x,y=point
    return round(x*s.u),round(s.y-y*s.u)


def light(s,spots,arcs=(),level=11):
    # Blur the light mask rather than the scene. Actors keep their contours.
    blank=Image.new("L",s.im.size)
    mask=Image.new("L",blank.size,level)
    for x,y,r,energy in spots:
        circle=blank.copy()
        a,b=px(s,(x,y))
        radius=round(s.u*r)
        ImageDraw.Draw(circle).ellipse((a-radius,b-radius,a+radius,b+radius),fill=energy)
        mask=ImageChops.lighter(mask,circle.filter(ImageFilter.GaussianBlur(r*s.u*.28)))
    for arc,k in arcs:
        pts=[px(s,p) for p in arc]
        band=blank.copy()
        d=ImageDraw.Draw(band)
        d.line(pts,fill=round(249*k),width=round(s.u*2.3),joint="curve")
        mask=ImageChops.lighter(mask,band.filter(ImageFilter.GaussianBlur(s.u*.52)))
        d=ImageDraw.Draw(s.im,"RGBA")
        for j,(p,q) in enumerate(zip(pts,pts[1:])):
            alpha=k*(.28+.72*j/(len(pts)-2))
            d.line((p,q),fill=(255,147,52,round(alpha*109)),width=8)
            d.line((p,q),fill=(255,232,148,round(alpha*250)),width=3)
        for j in (45,60):
            tip=np.array(pts[j],float)
            fwd=tip-pts[j-8]
            fwd*=s.u*.16/np.linalg.norm(fwd)
            v=np.array([-fwd[1],fwd[0]])*.58
            d.line([tuple(tip-fwd+v),tuple(tip),tuple(tip-fwd-v)],
                   fill=(255,248,197,248),width=max(3,round(.063*s.u)),joint="curve")
        for i,(u,v) in enumerate(pts[::2]):
            u,v=u+sin(13.12*i)*4,v+cos(3.78*i)*10
            r=2.8 if i%6==0 else 1.6
            d.ellipse((u-r,v-r,u+r,v+r),fill=(253,209,100,round(k*249)))
    s.im=Image.composite(s.im,Image.new("RGB",blank.size,"#070a1a"),mask)


def room(phase,w):
    s=Stage("letters",w,span=18,base=1.35)
    height=s.h
    s.h+=round(s.u*3.55)
    s.im=Image.new("RGB",(s.w,s.h))
    x=np.arange(w)/s.u
    h=np.where(x<3,2.7,np.where(x<6,1.34,
        np.where(x>15,2.7,np.where(x>12,1.34,0))))
    if phase==3:
        h=np.floor(np.maximum(x-3,0)/2.46)*.64
    s.t["layers"][-1]["layout"]=[r for r in s.t["layers"][-1]["layout"]
                                   if r[0]==0 and phase==0]
    if phase:
        s.t["layers"][-2]["layout"]=[r for r in s.t["layers"][-2]["layout"]
                                       if r[0]==0]
    s.terrain(h)
    s.h=height
    s.im=s.im.crop((0,0,w,height))
    if phase:
        # Only a room with burning torches casts their projected shadows.
        s.t["sky"]="dark"
    return s


def eyes(s,x,y):
    d=ImageDraw.Draw(s.im)
    u,v=px(s,(x,y))
    r=s.u*.041
    for side in (-1,1):
        a=u+side*r*2.3
        d.ellipse((a-r,v-r*1.3,a+r,v+r*1.3),fill="#fdcf78")


def danger(s,x,y):
    d=ImageDraw.Draw(s.im,"RGBA")
    u,v=px(s,(x,y))
    for r in [1.32,1.04]:
        a,b=s.u*r,s.u*r*.192
        d.ellipse((u-a,v-b,u+a,v+b),fill=(255,47,52,52),outline="#ff5053",width=4)
    for q in [0,pi]:
        x=u+cos(q)*s.u*1.51
        d.polygon([(x,v-11),(x,v+11),(x-cos(q)*18,v)],fill="#ff604e")


def picture(phase,w=1440):
    s=room(phase,w)
    if phase==0:
        for n,x,y,k in [("exp_t",4.6,1.34,9),("exp_z",1.58,2.7,6),("exp_d",16.51,2.7,21),
                        ("exp_snake",13.5,1.34,34),("exp_bat",10.6,3.58,15)]:
            s.place(n,x,y,tick=k,shadow=n!="exp_bat")
        s.place("post",8.5)
        s.place("tide",7.19,tick=24)
        s.place("star",10.01,tick=13,mirror=True)
        for i,(what,item) in enumerate([("unknown","potion_3"),("unknown","scroll_6"),
                                       ("relic","letters_glass")]):
            stamp(s.im,icon(what,item,round(s.u*.61)),*px(s,(7.7+i*1.04,1.36)),shadow=3)
    elif phase==1:
        spots=[]
        for n,x,y,flip in [("tide",7.21,0,False),("post",9.04,0,False),("star",10.9,0,True)]:
            s.place(n,x,y,mirror=flip,tick=28)
            spots.append((x,.17,2.13,255))
        for n,x,y in [("exp_bat",8.35,5.63),("exp_z",1.03,2.7),
                      ("exp_d",16.49,2.7)]:
            s.place(n,x,y,tick=31,shadow=n!="exp_bat")
        arcs=[(path(7.1,.62,1.1,2.94,1.46),.67),
              (path(9.04,.68,8.8,6.62,1.2),.83),
              (path(10.87,.58,16.85,3.43,1.66),1)]
        for a,k in arcs:
            x,y=a[-1]
            spots.append((x,y,1.44,round(k*255)))
            s.light(x,y,1.6,0xf3ae48,.72)
        x,y=arcs[-1][0][-1]
        u,v=arcs[-1][0][-2]
        light(s,spots,arcs)
        s.place("shot_flare",x,y,roll=degrees(atan2(y-v,x-u)),shadow=False)
        danger(s,9,0)
        s.place("post",9.04,0,tick=28,shadow=False)
        eyes(s,4.48,1.65)
        eyes(s,13.72,1.94)
    elif phase==2:
        for x in range(1,18,2):
            s.place("vault_rail",x,7.75,shadow=False)
        d=ImageDraw.Draw(s.im)
        for i in range(4):
            x,y=px(s,(12.52,7.53-.21*i))
            u,v=(8,12) if i%2 else (4,12)
            d.ellipse((x-u,y-v,x+u,y+v),outline="#d79944",width=4)
        s.place("eclipse",12.52,4.84,action="cage_swing",tick=20,shadow=False)
        s.place("post",8.42,tick=21)
        s.place("exp_d",16.11,2.7,action="toss",tick=17)
        s.place("tide",4,1.34,tick=15,mirror=True)
        s.place("star",13.91,1.34,tick=29)
        s.light(11.73,6.36,2.57,0xffb342,.43)
        light(s,[(12.08,6.3,3,248),(13.91,1.54,2.37,254),(8.4,.3,2.37,255),
                 (4,1.65,2.8,254)],[(path(4.2,1.9,11.91,6.21,.71),.94)],25)
        danger(s,8.42,0)
        danger(s,13.91,1.34)
        s.place("post",8.42,tick=21,shadow=False)
        s.place("star",13.91,1.34,tick=29,shadow=False)
        eyes(s,2.03,5.34)
    else:
        def y(x):
            return max(0,(x-3)//2.46)*.64
        for n,x,t in [("exp_d",7.54,14),("exp_t",8.2,12),
                      ("tide",9.29,12),("post",11.87,14),("star",13.66,19)]:
            s.place(n,x,y(x),mirror=n in ("tide","star"),action="walk",tick=t)
        s.place("exp_bat",8.77,3.44,action="walk",tick=14,shadow=False)
        s.place("exit_stair",16.62,y(16.62),action="open",tick=40)
        s.light(11.53,y(11.87)+1.21,1.8,0x56ddff,.85)
        light(s,[(11.53,y(11.87)+.68,4.66,255),(16.6,y(16.6)+1,1.61,235)],level=27)
        s.place("amulet",11.53,y(11.87)+1.16,scale=1.57,tick=22,shadow=False)
        eyes(s,5.91,1.32)
        eyes(s,3.68,.33)
    return s.im


def panel():
    out=Image.new("RGB",(2406,1356),"#7c6040")
    for i in range(4):
        out.paste(picture(i,1200),(i%2*1206,i//2*681))
    return out


def cover():
    im=room(2,1200).im
    im=Image.blend(im,Image.new("RGB",im.size,"#0a071d"),.44)
    bloom(im,588,211,381,0xffac4b,.35)
    bloom(im,310,401,202,0x4cf3dc,.51)
    piece("eclipse",598,229,734,412,im,action="rage",score=14,shadow=13)
    piece("exp_snake",982,422,276,131,im,score=24,shadow=8)
    piece("exp_bat",952,173,286,211,im,score=27,roll=-14,shadow=10)
    piece("post",238,419,399,180,im,yaw=52,action="shoot",score=34,shadow=9)
    piece("shot_flare",469,315,125,80,im,roll=29,shadow=7)
    return vignette(im,.21)


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("kind",choices=["panel","room","icons","cover"])
    p.add_argument("-o")
    p.add_argument("--phase",type=int,default=2)
    p.add_argument("--compare")
    opts=p.parse_args()
    if opts.kind=="cover":
        cover().save(OUT/"exp_letters.png")
    else:
        im={"panel":panel,"room":lambda:picture(opts.phase),
            "icons":lambda:sheet(entries(),9)}[opts.kind]()
        if opts.compare:
            compare(im,opts.compare,opts.o)
        else:
            im.save(opts.o,quality=96)
