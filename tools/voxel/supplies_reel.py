"""Synchronized shot, pickup and status tests. Each tick advances one frame."""
import argparse
from pathlib import Path
from PIL import Image, ImageDraw
from preview import actor, shot, clips, fitted

SHOTS = "normal double fork ice heal".split()
BOXES = "heal plane damage stamina shield".split()
EFFECTS = "fire smoke debris ice heal".split()
STATES = [("post","caged","cage"),("tide","frozen","ice_block"),("star","idle","shield")]


def sample(name,t,still=False):
    seq = clips(name)
    if t<30:
        action,tick="enter",t
    elif t<390:
        action,tick=("still" if still else "idle"),t-30
    else:
        action,tick="break",t-390
    return actor(name,action,min(tick,seq[action].length) if not seq[action].loop else tick)


def layout(t,ss=2):
    tiles=[]
    for name in BOXES:
        v=121 if ss>1 else t
        tiles.append((sample("box_"+name,v)+sample("balloon",v),60,22))
    tiles.append((sample("box_heal",t,True),60,22))
    for name,pose,state in STATES:
        tiles.append((actor(name,pose,t)+sample(state,t),69,22))
    for kind in ["normal","ice","heal"]:
        u = 20 if ss>1 else (t+8)%70
        k = "fire" if kind=="normal" else kind
        combo = []
        if u < 22:
            combo += actor("shot_"+kind,"idle",u,at=(u*1.85-39,6-abs(14-u)*.4,0))
        else:
            combo += actor("blast_"+k,"burst",u-22)
            if kind=="normal":
                for e in ("debris","smoke"):
                    combo += actor("blast_"+e,"burst",max(0,u-26))
                combo += actor("blast_scorch",at=(0,-7,0))
        tiles.append((combo,92,7))
    for name in SHOTS:
        tiles.append((actor("shot_"+name,"idle",t),27,0))
    tiles.append((actor("blast_scorch"),50,0))
    for name in EFFECTS:
        u=t%52
        tiles.append((actor("blast_"+name,"burst",u),84,10 if name=="smoke" else 2))
    tiles.append((sample("balloon",t),60,22))
    size=180
    out = Image.new("RGB",(size*6,size*4),"#122630")
    for i,(scene,height,y) in enumerate(tiles):
        fg=shot(scene,size-2,size-2,(size-2)/height,(0,y,0),pitch=37 if i==17 else 10,ss=ss)
        bg=Image.new("RGB",fg.size,"#293D49" if i//6%2==0 else "#2F464B")
        bg.paste(fg,mask=fg)
        out.paste(bg,(i%6*size,i//6*size))
    return out


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("path",type=Path)
    parser.add_argument("--still",action="store_true")
    args=parser.parse_args()
    if args.still:
        layout(65,3).save(args.path)
    else:
        with args.path.open("wb") as stream:
            for frame in range(424):
                stream.write(layout(frame,1).tobytes())
                if frame%50==0:
                    print(frame,flush=True)
