"""Still lighting proofs. This module defines no collision or spawn data."""
from pathlib import Path
import argparse

from PIL import Image, ImageDraw
import numpy as np

from stage import Stage, mix
from preview import font


NAMES="mound steps bowl isles pillars".split()


def board(name,width=1600):
    s=Stage(name,width,base={"isles":5.45,"bowl":5.3}.get(name,4.35))
    u=s.u
    x=(np.arange(width)+.5)/u
    radius=np.abs(x-12)
    bottom=None
    a,b=4.2,19.8
    y=np.zeros_like(x)
    if name=="mound":
        y=1.25*(np.cos(np.minimum(radius/5.6,1)*np.pi)+1)
    elif name=="steps":
        y=np.select([radius<2,radius<4,radius<7,radius<10],[2.19,.65,1.43,.15],.84)
    elif name=="bowl":
        y=-2.75*(.5+.5*np.cos(np.minimum(radius/6.5,1)*np.pi))
        a,b=5.34,18.66
    elif name=="isles":
        side=np.abs(radius-6.75)
        y=np.where(side<4.64,.26-.051*np.maximum(0,side-2.2)**2,np.nan)
        bottom=-.1-3.36*np.sqrt(np.clip(1-(side/4.62)**2,0,1))-.13*np.cos(side*4)
        a,b=5.25,18.75
    elif name!="pillars":
        raise ValueError(name)
    np.testing.assert_allclose(y,y[::-1],atol=1.e-8)
    s.terrain(y,bottom)
    if name=="steps":
        d=ImageDraw.Draw(s.im)
        for col in range(24):
            depth=y[round((col+.5)*u)]
            for i in range(11):
                l=col*u
                row=s.y+u*(.44-depth+i*.68)
                if row>s.h:
                    continue
                tint=mix(s.c["rock"],s.c["deep"],min(.9,s.r.uniform(.01,.23)+i*.067))
                d.rounded_rectangle((l+1,row+1,l+u,row+.68*u),radius=.076*u,fill=tint)
                d.line((l+.11*u,row+3,l+.9*u,row+3),fill=mix(tint,s.c["tips"],.34-i*.027),width=2)
                if i==0 or (i<6 and s.r.random()<.12):
                    s.place("moss_cap",col+s.r.uniform(.2,.83),depth-.65-i*.68,
                            s.r.uniform(.22,.43),shadow=False,tint=s.c["grass"],fog=.58)
                if i==2 and col in (1,5,11,12,18,22):
                    s.place("watch_lion",col+.5,depth-2.37,.79,shadow=False,tint=tint,fog=.55)
                if i<6 and s.r.random()<.3:
                    d.line((l+.38*u,row+1,l+.52*u,row+.2*u,l+.48*u,row+.36*u),
                           fill=mix(tint,s.c["deep"],.62),width=2)
    if name=="pillars":
        for at,height in [(8,2.7),(12,4.13),(16,2.7)]:
            s.place(s.t["ground"]["column"],at,0,height)
        s.place("box_plane",12,3.82,action="idle",tick=22)
    for who,at,move,frame in [("tide",a,"charge",12),("star",b,"aim",32)]:
        s.place(who,at,y[round(at*u)],action=move,tick=frame,mirror=who=="tide",yaw=-52)
    return s.im


def proof(folder,plain):
    folder=Path(folder)
    plain=Path(plain)
    out=Image.new("RGB",(1440,1222),"#142937")
    positions=[(0,0),(722,0),(0,408),(722,408),(361,816)]
    for n,xy in zip(NAMES,positions):
        image=board(n)
        image.save(folder/(n+".png"))
        out.paste(image.resize((718,404),Image.Resampling.LANCZOS),xy)
    out.save(plain,quality=94)
    d=ImageDraw.Draw(out)
    for n,(x,y) in zip(NAMES,positions):
        d.text((x+17,y+14),n.upper(),font=font(20),fill="#FFF9DB",stroke_width=2,stroke_fill="#163445")
    return out


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("folder")
    p.add_argument("--plain",required=True)
    p.add_argument("-o",required=True)
    a=p.parse_args()
    proof(a.folder,a.plain).save(a.o)
