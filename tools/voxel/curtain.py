"""A short timing study of the card supports and the shared colour pool."""
from math import sin, cos, tau
from pathlib import Path
from random import Random
import argparse

import numpy as np
from PIL import Image, ImageDraw

from preview import actor, shot
from tabletop import Table, face, mono, paste, rank, threat, players, SUITS


def clamp(t):
    return max(0,min(1,t))


def ease(t):
    x=clamp(t)
    return x*x*(3-2*x)


def actor_pass(s,n,x,y,move,t,saturation=1):
    side=round(6.6*s.u)
    fg=shot(actor(n,move,t),side,side,s.u/40,(0,31,0),ss=2)
    if saturation<1:
        fg=mono(fg,1-saturation)
    paste(s.im,fg,x*s.u,s.y-s.u*(y+.765))


def fall(s,t):
    # The bottom braces separate. Start the rider at the height it had
    # on the flat deck and give it its own fall and short landing recoil.
    q=max(0,t-44)
    for d in (-1,1):
        if q<22:
            k=ease(q/22)
            s.plate(12.6+d*(.48+1.04*k),.785-.46*k,d*(28+61*k),d>0,1-k**4)
    r=max(0,q-4)
    if r<29:
        k=ease(r/29)
        s.plate(12.6+.4*k,max(.38,1.74-.0033*r*r),90+17*k,True,1.21*(1-k**4))
    k=max(0,q-5)
    h=2.28-.00264*k*k
    if h<0:
        h=.16*max(0,1-((k-34)/5)**2)
    return h


def drain(s,t):
    # Parabolic travel from the struck jester to the other one's coat.
    for i in range(11):
        u=(t-109-i*1.4)/35
        if not 0<u<1:
            continue
        x=12.6+6.3*u
        y=1.1+4*(1.1+1.93*(i%4)/3)*u*(1-u)
        s.place("card_confetti",x,y,.17+.09*sin(u*3.14),shadow=False,roll=i*18+u*240)
        d=ImageDraw.Draw(s.im)
        x,y=x*s.u,s.y-s.u*y
        r=2+1.7*sin(tau*u*.5)
        d.ellipse((x-r,y-r,x+r,y+r),fill=["#6FE8F6","#EE843A","#EE9AD5","#FFE685"][i%4])


def shot_path(s,t,a,b,tx,ty):
    if a<=t<b:
        u=(t-a)/(b-a)
        s.place("shot_normal",6.1+(tx-6.1)*u,.48+(ty-.48)*u+4*u*(1-u)*1.72,
                scale=1.42,shadow=False,roll=-8*(t-a))


def confetti(s,t):
    r=Random(143)
    keys=[rank(s,i) for s in SUITS for i in range(1,14)]+["joker_plain","joker_color"]
    r.shuffle(keys)
    for i,key in enumerate(keys):
        u=(t-267-(i%6)*1.82)/60
        a=i*tau/54+.039*r.random()
        speed=4+r.random()*10
        size=r.randrange(24,47)
        if u<=0:
            continue
        x=12.6+speed*cos(a)*u
        y=1.02+(6+speed*sin(a))*u-6.2*u*u
        if -1<x<25 and -4.7<y<10.7:
            paste(s.im,face(key,size),x*s.u,s.y-y*s.u,round(360*u+10*i))


def make_frame(s,bg,t):
    s.im=bg.copy()
    if t<95:
        height=fall(s,t)
        actor_pass(s,"joker_color",12.6,height,"idle",t)
        actor_pass(s,"joker_plain",18.9,0,"idle",t+44,0)
        shot_path(s,t,10,44,12.17,.58)
        if 44<=t<71:
            s.place("blast_fire",12.18,.62,action="burst",tick=t-44,scale=.47,shadow=False)
    elif t<247:
        part=ease((t-150)/48)
        pale=ease((t-109)/44)*.52+ease((t-195)/40)*.48
        s.im=mono(s.im,pale)
        threat(s,4.15)
        shot_path(s,t,95,109,12.6,1.04)
        if t<151:
            actor_pass(s,"joker_color",12.6,0,"hurt" if t>=109 else "idle",max(0,t-109),1-ease((t-108)/44))
            actor_pass(s,"joker_color",18.9,0,"idle",t+44,ease((t-115)/36))
            drain(s,t)
        elif t<199:
            actor_pass(s,"joker_plain",12.6+part*6.3,0,"joker_swap",t-151,0)
            actor_pass(s,"joker_color",18.9-part*6.3,2.8*sin(part*tau*.5),"joker_swap",t-151)
        else:
            if t<224:
                actor_pass(s,"joker_plain",18.9,0,"joker_swap",t-199,0)
            actor_pass(s,"joker_plain",12.6,0,"joker_last",t-199)
    else:
        # One red target, then a radial wash uncovering the lit room.
        s.im=mono(bg)
        if t<268:
            threat(s,4.15)
            shot_path(s,t,248,267,12.6,.96)
            actor_pass(s,"joker_plain",12.6,0,"down",max(0,t-252))
        if t>=267:
            a=np.arange(s.w)-12.6*s.u
            b=np.arange(s.h)-s.y+.96*s.u
            distance=np.hypot(a[None,:],b[:,None])
            mask=Image.fromarray(np.uint8(np.clip((t-267)*18.6-distance+24,0,48)*(255/48)))
            s.im.paste(bg,mask=mask)
            s.light(12.6,.96,2+(t-267)*.05,(255,230,136),.76*(1-ease((t-267)/36)))
            confetti(s,t)
    return s.im


def reel(path):
    s=Table(960).set()
    players(s)
    bg=s.im.copy()
    with Path(path).open("wb") as dst:
        for t in range(336):
            dst.write(make_frame(s,bg,t).tobytes())
    print("960x540, 336 frames at 60 Hz")


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("-o",required=True)
    reel(parser.parse_args().o)
