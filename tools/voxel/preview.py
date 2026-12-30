"""Render stills, turnarounds, contact sheets and synchronized 60 Hz motion strips."""
import argparse
import math
from functools import lru_cache
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from studio import shot as solid_shot
from voxels import ASSETS, Palette, assemble, load_model, load_clips, rotation, place

PAL = Palette()
PLAYERS = {"tide": -52, "post": 52, "star": -52}
FONT = Path(ASSETS).parent / "font" / "NotoSansSC.ttf"
GROUND = "#283D42"
INK = "#E8EBDD"
GOLD = "#F9CB7C"


class Shell(np.ndarray):
    """A zero-copy view identifying the one translucent skin of a jelly."""


def shot(scene,*args,**kwargs):
    whole=solid_shot(scene,*args,**kwargs)
    inside=[part for part in scene if not isinstance(part[0],Shell)]
    if len(inside)==len(scene):
        return whole
    # The two depth tests keep both the swallowed prop and the face in front
    # of the belly legible. Premultiplication avoids black interpolation rims.
    core=solid_shot(inside,*args,**kwargs)
    return Image.blend(core.convert("RGBa"),whole.convert("RGBa"),.45).convert("RGBA")


@lru_cache(maxsize=128)
def model(name):
    return load_model(name, PAL)


@lru_cache(maxsize=128)
def clips(name):
    if (Path(ASSETS) / "anim" / (name+".txt")).exists():
        return load_clips(name)
    return {}


@lru_cache
def font(px):
    return ImageFont.truetype(str(FONT) if FONT.exists() else "DejaVuSans.ttf", px)


def actor(name, clip="idle", tick=0, at=(0,0,0), turn=None, scale=1, mirror=False,
          pitch=0, roll=0, smooth=None, pose=None):
    """Apply the whole hierarchy before reflecting the finished figure in x."""
    if turn is None:
        turn = PLAYERS.get(name, 0)
    if smooth is None:
        smooth = name not in PLAYERS
    if pose is None:
        animation = clips(name).get(clip)
        pose = animation.sample(tick) if animation else {}
    r = np.diag([-1 if mirror else 1, 1, 1]) @ rotation(pitch, turn, roll) * scale
    parts = [(p.grid.view(Shell) if p.name=="shell" and name.startswith("glob")
              else p.grid,m,smooth) for p,m in assemble(model(name),pose,place(r,at))]
    if clip=="fly" and name in PLAYERS:
        parts += actor("plane",at=at,turn=90 if turn>=0 else -90,scale=scale,mirror=mirror)
    return parts


def bounds(scene, pitch=10):
    edges = []
    for grid, matrix, _ in scene:
        if abs(np.linalg.det(matrix[:3,:3])) < 1.e-9:
            continue
        corners = [[x,y,z,1] for x in (0,grid.shape[0]) for y in (0,grid.shape[1]) for z in (0,grid.shape[2])]
        edges.extend((rotation(pitch,0,0) @ matrix[:3] @ np.asarray(corners).T)[:2].T)
    if not edges:
        return np.array([-1,-1]), np.array([1,1])
    return np.min(edges,0),np.max(edges,0)


def fitted(scene, w, h, pitch=10, ss=3, pad=.91):
    lo, hi = bounds(scene,pitch)
    center = rotation(-pitch,0,0) @ np.r_[.5*(lo+hi),0]
    return shot(scene,w,h,pad*min([w,h]/np.maximum(hi-lo,.1)),center,pitch=pitch,ss=ss)


def card(name, action, t, w, h, ht, ss=2, pitch=10, turn=None, marks=False):
    sc = actor(name,action,t,turn=turn)
    if action=="shoot" and name in PLAYERS and t<10:
        # A trajectory witness only. The simulation owns the projectile.
        sign = 1 if PLAYERS[name]>0 else -1
        q = np.indices((8,8,8)) - 3.5
        r = np.linalg.norm(q,axis=0)
        ball = np.where(r<2.75, np.where(q[1]>1,PAL.index["W"],PAL.index["X"]),0).astype(np.uint8)
        # Draw the trajectory witness on a near plane without changing its
        # projection. The true origin is at the centre, twelve cubes up.
        z=17.
        sc.append((ball,place(np.eye(3),(sign*t*3.2-4,8+z*math.tan(math.radians(10))+
                                            .72*t-.044*t*t,z-4)),True))
    flying = action=="fly" and name in PLAYERS
    scale = min(h*.73/ht, w*.90/(ht*1.02))
    if name in PLAYERS:
        scale=min(h/34,w/48)
    if action in ("cheer","spawn","down") or flying:
        scale *= .76
    if name in PLAYERS and action=="cheer":
        scale=min(w/72,h/65)
    if name=="plane":
        return fitted(sc,w,h,pitch=pitch,ss=ss)
    base = round(h*(.75 if flying else .89 if action=="cheer" else .795))
    target = (0,(base-h*.5)/(scale*math.cos(math.radians(pitch))),0)
    im = Image.new("RGB",(w,h),GROUND)
    d = ImageDraw.Draw(im)
    d.rectangle((0,base-h*.045,w,h),fill="#354C4C")
    if marks and action=="walk" and "stride" in clips(name)[action].notes:
        c = clips(name)[action]
        stride = float(c.notes["stride"][0][0])
        sign = -1 if PLAYERS.get(name,1)<0 else 1
        for k in range(-16,17):
            x = w/2 + ((k/4-sign*t/c.length)*stride)*scale
            d.line((x,base-5,x,base+4),fill="#A1BC9F",width=2)
    d.ellipse((w*.24,base-h*.026,w*.76,base+h*.033),fill="#182F34")
    fg = shot(sc,w,h,scale,target,pitch=pitch,ss=ss)
    im.paste(fg,(0,0),fg)
    return im


def height(name):
    if name in PLAYERS:
        return 42
    lo,hi = bounds(actor(name))
    return max(max(hi-lo),hi[1],10)


def sheet(names, path, captions=True):
    hts = {n:height(n) for n in names}
    # Three large views and one row of six samples per clip.
    rows = max(len(clips(n)) for n in names)
    col, step = 864, 167
    im = Image.new("RGB",(col*len(names), 330+step*rows),"#13272E")
    d = ImageDraw.Draw(im)
    for i,n in enumerate(names):
        x = col*i
        if captions:
            d.text((x+12,3),n.upper(),font=font(23),fill=GOLD)
        for j,(yaw,ang) in enumerate([(0,0),(90,0),(None,10)]):
            im.paste(card(n,"idle",0,284,278,hts[n],ss=3,pitch=ang,turn=yaw),(x+j*286+3,40))
        for r,(label,c) in enumerate(clips(n).items()):
            top = 324+r*step
            if captions:
                d.text((x+6,top),label.replace("_"," ").upper(),font=font(16),fill=INK)
                d.text((x+col-12,top),f"{int(c.length)} f",font=font(16),fill=GOLD,anchor="ra")
            ticks = np.linspace(0,c.length,6,endpoint=not c.loop)
            if n in PLAYERS and label=="shoot":
                ticks = [0,2,4,6,12,26]
            for j,tick in enumerate(ticks):
                f = card(n,label,tick,141,135,hts[n],ss=2)
                im.paste(f,(x+3+142*j,top+26))
    im.save(path)


def reel(names, path, blind=False):
    """Write a silent RGB24 stream. Encode externally at the indicated 60 Hz."""
    w,h = 320,320
    for n in names:
        if not clips(n):
            raise ValueError(f"{n} has no motion clips")
    hts = {n:height(n) for n in names}
    timeline = list(dict.fromkeys(k for n in names for k in clips(n)))
    frames = 0
    with open(path,"wb") as raw:
        for action in timeline:
            span = max(int(c.length) + (0 if c.loop else 1)
                       for n in names if (c:=clips(n).get(action)))
            if action=="walk":
                span *= 3
            print(action,frames,span,flush=True)
            for t in range(span):
                frame = Image.new("RGB",(w*len(names),h),"#13272E")
                d = ImageDraw.Draw(frame)
                for i,name in enumerate(names):
                    applicable = action in clips(name)
                    current = action if applicable else "idle"
                    tile = card(name,current,t,w-2,h-34,hts[name],ss=2,marks=True)
                    frame.paste(tile,(w*i,34))
                    if not blind:
                        d.text((w*i+10,4),name,font=font(17),fill=INK)
                        d.text((w*(i+1)-16,4),current,font=font(17),fill=GOLD if applicable else INK,anchor="ra")
                raw.write(frame.tobytes())
                frames += 1
    print(f"rgb24 {w*len(names)}x{h} 60 fps, {frames} frames")


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kind",choices=["model","sheet","reel"])
    parser.add_argument("names",nargs="+")
    parser.add_argument("-o",required=True)
    parser.add_argument("--clip",default="idle")
    parser.add_argument("--tick",type=float,default=0)
    parser.add_argument("--turn",type=float,default=None)
    parser.add_argument("--pitch",type=float,default=10)
    parser.add_argument("--size",type=int,default=512)
    parser.add_argument("--blind",action="store_true")
    args=parser.parse_args()
    if args.kind=="model":
        sc=actor(args.names[0],args.clip,args.tick,turn=args.turn)
        fitted(sc,args.size,args.size,pitch=args.pitch).save(args.o)
    elif args.kind=="sheet":
        sheet(args.names,args.o,not args.blind)
    else:
        reel(args.names,args.o,args.blind)
