"""Check fittings together in flight. The arcs illustrate timing, not game balance."""
from functools import lru_cache
from math import atan2, cos, degrees, radians, sin
import argparse

from PIL import Image, ImageDraw
from preview import PLAYERS, actor, shot, fitted
from atlas import stamp, OUT, INFO, AA
from journey import icon, SCHOOLS, rgb


def payload(keys,t):
    sc=actor("shot_normal","idle",t)
    for key in keys:
        sc+=actor("trim_"+key,"idle",t)
    return sc


def pinned(person,keys,t,clip="idle",phase=None):
    side=1 if person=="post" else -1
    sc=actor(person,clip,t if phase is None else phase,mirror=side<0)
    scale=.76 if len(keys)==1 else .53
    for i,name in enumerate(keys):
        # Fold a string of small pins onto the outside of the pack.
        x,y=(-8,13) if len(keys)==1 else (-14+6.5*(i%2),15.6-5.8*(i//2))
        sc+=actor("badge_"+name,"idle",t,at=(x,y,13.8),scale=scale)
    return sc


BUILDS=[("volley","blast","flight","frost"),("guard","dig","heal","blast"),
        ("flight","volley","heal","dig"),("blast","guard","flight","frost")]


def gear():
    out=Image.new("RGB",(1528,1080),"#101e35")
    d=ImageDraw.Draw(out)
    for i,name in enumerate(SCHOOLS):
        x=110+218*i
        d.rounded_rectangle((x-102,10,x+102,619),17,fill="#1a3149")
        ink=rgb(INFO["schools"][name])
        d.rounded_rectangle((x-66,32,x+66,42),4,fill=ink)
        stamp(out,icon("school",name,145),x,137)
        stamp(out,fitted(actor("badge_"+name),102,105),x,271)
        stamp(out,fitted(pinned("post",[name],20),193,134),x,394)
        stamp(out,fitted(payload([name],1),195,131),x,545)
    for i,keys in enumerate(BUILDS):
        x=193+i*380
        d.rounded_rectangle((x-182,637,x+182,1069),18,fill="#1b3348")
        for j,name in enumerate(keys):
            stamp(out,icon("school",name,58),x-111+74*j,691)
        stamp(out,fitted(pinned(("post","star","tide","post")[i],keys,35),254,139),x,813)
        stamp(out,fitted(payload(keys,3),332,153),x,975)
    return out


@lru_cache(maxsize=192)
def loadout(key,t):
    sc=actor("badge_"+key,"idle",t,at=(0,12,0))
    sc+=actor("trim_"+key,"idle",t,at=(7,-8,0))
    sc+=actor("shot_normal","idle",t,at=(7,-8,0))
    return shot(sc,129,121,2.29,(-3,0,0),ss=2)


@lru_cache
def shell(t):
    return shot(payload(BUILDS[0],t),84,68,1.32,(-9,0,0),ss=2)


@lru_cache
def impact(t):
    return shot(actor("blast_fire","burst",t),89,89,1.72,(0,0,0),ss=2)


def stage():
    im=Image.new("RGB",(960,592),"#132338")
    bg=Image.open(OUT/"route.png").resize((960,432),AA)
    im.paste(bg,(0,161))
    d=ImageDraw.Draw(im,"RGBA")
    for i,k in enumerate(SCHOOLS):
        x=69+137*i
        ink=rgb(INFO["schools"][k])
        d.rounded_rectangle((x-64,6,x+64,152),radius=13,fill=(53,80,104,142))
        d.rounded_rectangle((x-42,15,x+42,20),radius=3,fill=ink)
    d.rectangle((0,542,960,591),fill="#182b45")
    d.line((0,542,959,542),fill="#759ea0",width=4)
    for j,k in enumerate(BUILDS[0]):
        stamp(im,icon("school",k,38),27+j*50,565)
    return im


def frame(bg,t):
    im=bg.copy()
    for i,key in enumerate(SCHOOLS):
        stamp(im,loadout(key,t%96),69+137*i,89)
    # Three releases, five arcs apiece. Evaluate the velocity at each tick so
    # the protective rim and nose cone always lead the projectile.
    beat=28
    releases=[18,18+beat,18+2*beat]
    age=max([-100]+[t-b for b in releases if t>=b])
    if age<0:
        act,phase="charge",t
    elif age<24:
        act,phase="shoot",age
    else:
        act,phase="idle",t%120
    player=shot(pinned("post",BUILDS[0],t,act,phase),200,184,3.71,(0,13,0),ss=2)
    im.paste(player,(11,402),player)
    d=ImageDraw.Draw(im,"RGBA")
    for wave,b in enumerate(releases):
        u=t-b
        if u<0:
            continue
        for j in range(5):
            phi=radians(25+6*j)
            vx,vy,g=6.19*cos(phi),6.19*sin(phi),.052
            flight=(vy+(vy*vy+2*g*50)**.5)/g
            x=111+vx*u
            y=492-vy*u+.5*g*u*u
            if u<flight:
                for a in range(1,min(u,19),2):
                    q=u-a
                    r=1.9-a*.061
                    cx,cy=111+vx*q,492-vy*q+.5*g*q*q
                    d.ellipse((cx-r,cy-r,cx+r,cy+r),fill=(255,218,134,190-a*10))
                angle=atan2(vy-g*u,vx)
                art=shell(u%48).rotate(degrees(angle),expand=True,resample=Image.Resampling.BICUBIC)
                stamp(im,art,x-11.88*cos(angle),y+11.88*sin(angle))
            elif u-flight<26:
                stamp(im,impact(int(u-flight)),111+vx*flight,539)
    return im


def write_reel(path):
    bg=stage()
    with open(path,"wb") as f:
        for t in range(288):
            im=frame(bg,t)
            f.write(im.tobytes())
    print("RGB24 960x592, 288 frames, 60 Hz")


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("kind",choices=["gear","reel","still"])
    p.add_argument("-o",required=True)
    a=p.parse_args()
    if a.kind=="reel":
        write_reel(a.o)
    elif a.kind=="gear":
        gear().save(a.o,quality=96)
    else:
        frame(stage(),121).save(a.o,quality=96)
