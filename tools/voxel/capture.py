"""Inspect one dungeon's models without blending across clip boundaries."""
from pathlib import Path
import argparse
import math

import numpy as np
from PIL import Image, ImageDraw
from preview import actor, bounds, clips, shot, fitted, font, INK, GOLD


def look(n):
    if n in ("crawler","pitcher","spark","captain","old_tree",
             "mudling","slinger","beetle","elder","younger","drake","warden","chanter"):
        return 52
    if n=="cart":
        return 90
    return 0


def frame(n,c,t):
    lift=0
    if n=="amulet":
        lift=10
    if n=="shot_flare":
        lift=11
    if (n,c) in (("fruit_down","drop"),("fruit_up","rise")):
        # Show a short world-space trajectory in addition to the spring impulse.
        distance=np.clip((t-19)/11,0,1)*23
        lift=23-distance if n=="fruit_down" else distance
    scene=actor(n,c,t,at=(0,lift,0),turn=look(n))
    if c=="bridge_board" and t>=14:
        pose=clips(n)[c].sample(t)
        pose["board_1"]={"scale":(0,0,0)}
        scene=actor(n,pose=pose)
        if t>=44:
            scene+=actor("bridge_board",at=(35.88,0,0))
    if c=="worm_mound" and t>=32:
        scene+=actor("worm_mound","spawn",t-32)
    if c in ("worm_break","worm_emerge") and t<=13:
        scene+=actor("worm_mound","down",t)
    if c=="worm_break" and 2<=t<28:
        scene+=actor("blast_fire","burst",t-2,at=(8,6,0),scale=.47)
    if c=="hog_roll" and 20<=t<66:
        for i in range(5):
            k=(t-20-i*4)%20
            if k<t-18 and t-k<56:
                scene+=actor("rock",at=(-9-k*1.52,1+k*.92-.046*k*k,4),
                             roll=k*17,scale=(1-k/20)*.55)
    if c=="trench_stone":
        release,x,y,z={
            "trench_builder":(33,30.36,28.98,11.04),
            "trench_worm":(29,26.67,22.86,7.62),
            "iron_hog":(34,24.78,28.5,25.2)}[n]
        if t>=release+int(n=="iron_hog"):
            k=t-release
            for j in (0,1,2):
                t0=k-j*2
                if t0>=0:
                    scene+=actor("trench_pebble",at=(x+1.91*t0,y+.98*t0-.05*t0*t0,z),
                                 scale=[1.08,.61,.25][j],roll=-13*t0)
    if c=="diamond_glint":
        # Incoming shot and ricochet are independent instances in play.
        k=t-13
        scene+=actor("shot_normal",at=(16+1.73*abs(k),21+(2.22 if k>0 else .36)*abs(k),13),
                     roll=11*t,scale=.77)
    if c=="joker_wild" and 24<t<59:
        # The runner chooses the absent court. Demonstrate the exchange here.
        k=min(1,(t-24)/6,(59-t)/6)
        scene+=actor("queen_heart","idle",t-25,at=(0,34*(1-k),0),scale=k)
    if n=="eclipse" and c=="down" and t>=24:
        scene+=actor("amulet","drop",t-24,at=(0,10,8))
    if n=="eclipse" and c=="bound":
        scene+=actor("post","caged",t,at=(0,6,0))
    if n=="eclipse" and c=="open":
        scene+=actor("exp_bat","walk",t,at=(0,10,0))
    if n=="mimic" and c=="reveal":
        scene+=actor("box_heal","still" if t<6 else "break",max(0,t-6))
    # These shots and burst are separate instances, as they are in play.
    if c=="explode" and n=="spark" and t>=24:
        scene+=actor("blast_fire","burst",t-24,at=(0,10,0),scale=.53)
    if c=="seed" and n=="pitcher" and t>=24:
        k=t-24
        scene+=actor("seed",at=(16+1.2*k,31+.95*k-.032*k*k,15),roll=-9*k)
    if (n,c) in (("cart","down"),("mudling","explode")):
        k=t-(13 if n=="cart" else 30)
        if k>=0:
            scene+=actor("blast_fire","burst",k,at=(0,13,0) if n=="cart" else (4,9,0),
                         scale=1 if n=="cart" else .55)
    if c=="shoot" and n=="slinger" and t>=33:
        k=t-33
        scene+=actor("rock",at=(15+2.35*k,18+.68*k-.04*k*k,11),roll=-12*k,scale=.5)
    if n=="ice_wall":
        scene+=actor("spring","freeze" if c=="enter" else "frozen",t+5)
    if c=="rock" and n=="elder" and t>=36:
        k=t-36
        scene+=actor("rock",at=(22+3.8*k,41+2.35*k-.076*k*k,14),roll=-11*k,scale=1.63)
    if c=="triple" and n=="younger":
        for k in (t-21,t-30,t-39):
            if k>=0:
                scene+=actor("rock",at=(20+2.6*k,39+1.53*k-.06*k*k,15),roll=-8*k,scale=.86)
    if c=="rock" and n=="captain" and t>=32:
        k=t-32
        scene+=actor("rock",at=(19+2.6*k,47+2*k-.06*k*k,22),roll=-8*k,scale=1.64)
    return scene


def camera(n):
    if n.startswith(("jack_","queen_")):
        return 112.
    if n.startswith("king_"):
        return 136.
    if n.startswith("joker_"):
        return 124.
    glyphs=dict(bat=44.,snake=39.,hob=62.,mimic=46.)
    glyphs.update(trench_builder=78.,trench_worm=60.,iron_hog=68.,worm_mound=56.,bridge_board=57.)
    glyphs.update(bell_shell=78.,baton=94.,whistler=98.,brass_crab=76.)
    glyphs.update(suit_spade=56.,suit_heart=66.,suit_diamond=66.,suit_club=61.,
                  club_leaf=26.,card_pip=20.)
    glyphs.update(nymph=65.,leprechaun=55.,chanter=60.,warden=125.)
    glyphs.update(exp_bat=40.,exp_snake=39.,exp_t=68.,exp_d=60.,exp_z=73.,eclipse=173.,
                  shot_flare=39.,amulet=62.,exit_stair=105.)
    glyphs.update(glob=105.,glob_mid=71.,glob_small=43.,clock=132.,heart=119.)
    glyphs.update(thorn_wall=239.,spike=43.,fruit_down=52.,fruit_up=52.,
                  flag=66.,flag_false=66.,door=81.,crown=205.,roller=122.)
    if n in glyphs:
        return glyphs[n]
    if n=="sprout":
        return 47.
    if n=="spring":
        return 53.
    if n=="ice_wall":
        return 111.
    if n=="drake":
        return 193.
    # Fit the idle pose to the card. Keep extra room above for attacks and hops.
    lo,hi=bounds(frame(n,"idle",0))
    return max(hi[1]*1.45,(hi[0]-lo[0])*1.22,8.)


def tile(n,c,t,h,size,ss=2,marks=False):
    if n in ("flag","flag_false") and c=="down":
        h=max(h,80.)
    if n.startswith("fruit_") and c in ("drop","rise"):
        h=71.
    if n=="mirror" and c=="collapse":
        h=max(h,68.)
    if n=="drake" and c=="fire":
        h=max(h,260.)
    if n=="eclipse" and c=="cage_swing":
        h=218.
    if n=="shot_flare" and c=="burst":
        h=63.
    if c in ("joker_juggle","joker_swap") or (n.startswith("joker_") and c=="spawn"):
        h=144.
    if c=="worm_break":
        h=74.
    if c in ("bridge_board","trench_stone"):
        h=92.
    if n=="fog_whale":
        h=267. if c in ("mist_breath","tail_wave") else 196.
    scene=frame(n,c,t)
    scale=size/h
    y=(.28*h)/math.cos(math.radians(10))
    x=14 if c in ("bridge_board","trench_stone") else 0
    if n=="bridge_board":
        y=-6
    fg=shot(scene,size,size,scale,(x,y,0),ss=ss)
    im=Image.new("RGB",fg.size,"#263B44")
    d=ImageDraw.Draw(im)
    base=round(.78*size)
    d.rectangle((0,base-4,size,size),fill="#31494B")
    d.ellipse((size*.19,base-.03*size,size*.81,base+.04*size),fill="#142C32")
    if n=="bridge_board":
        d.rectangle((0,0,size,size),fill="#263B44")
        for u in (0,.83):
            d.rectangle((u*size,.399*size,(u+.17)*size,size),fill="#654A41")
    if c=="bridge_board":
        d.rectangle((0,base-4,size,size),fill="#263B44")
        d.rectangle((0,base,.55*size,size),fill="#654A41")
        d.rectangle((.93*size,base,size,size),fill="#654A41")
    if c=="hog_roll" and marks:
        offset=math.tau*14*np.clip((t-20)/36,0,1)
        for k in range(-7,15):
            x=size/2+(k*10-offset)*scale
            d.line((x,base-6,x,base+4),fill="#C5C89F",width=2)
    if marks and c in ("walk","roll") and "stride" in clips(n)[c].notes:
        stride=float(clips(n)[c].notes["stride"][0][0])
        for k in range(-16,17):
            x = size/2+(k/2 - t/clips(n)[c].length)*scale*stride
            d.line((x,base-6,x,base+4),fill="#C5C89F",width=2)
    if marks and n=="door" and c=="run":
        for k in range(-2,12):
            x=size/2+(20*k-2.5*min(64,max(0,t-20)))*scale
            d.line((x,base-6,x,base+4),fill="#C5C89F",width=2)
    im.paste(fg,mask=fg)
    if c=="spade_burrow":
        d.rectangle((0,base,size,size),fill="#31494B")
        if 14<=t<=41:
            d.ellipse((size*.28,base-2,size*.72,base+3),fill="#B18B5E")
    return im


def sheet(names,path,blind=False,copy=None):
    rows=[max(2,math.ceil(len(clips(n))/3)) for n in names]
    w=2160
    out = Image.new("RGB",(w,sum(53+162*r for r in rows)),"#102530")
    d=ImageDraw.Draw(out)
    labels=[]
    y=0
    for n,r in zip(names,rows):
        h=camera(n)
        labels.append((16,y+4,n.upper(),26,GOLD,"la"))
        for j,a in enumerate((0,-90 if n=="fog_whale" else 90,look(n))):
            pitch=10 if j==2 else 0
            fg=fitted(actor(n,turn=a),209,254,pitch,3)
            out.paste(fg,(7+j*212,y+54+(r*162-254)//2),fg)
        for i,(name,c) in enumerate(clips(n).items()):
            x,z=650+i%3*502,y+49+i//3*162
            labels.append((x+1,z,name.upper(),16,INK,"la"))
            labels.append((x+487,z,str(int(c.length)),16,GOLD,"ra"))
            ticks=np.linspace(0,c.length,4,endpoint=not c.loop)
            if name=="ballast":
                ticks=[0,1,2,4]
            if name=="spawn" and n.startswith("glob"):
                ticks=[8,16,22,38]
            if n=="sprout" and name=="grow":
                ticks=[24,48,72,96]
            if name=="reveal":
                ticks=[0,7,16,32]
            if name=="enter" and n=="ice_wall":
                ticks=[4,10,16,26]
            if c.notes.get("event"):
                release=float(c.notes["event"][0][1])
                ticks=[release*.45,max(0,release-4),release,min(c.length,release+6)]
                if name=="charge" and n=="old_tree":
                    ticks=[24,45,62,78]
                if name=="explode" and n=="spark":
                    ticks=[8,18,23,30]
                if name=="double" and n=="mirror":
                    ticks=[19,34,49,58]
                if name=="collapse" and n=="mirror":
                    ticks=[26,40,48,54]
                if name=="spikes" and n=="heart":
                    ticks=[16,31,43,51]
                if name=="chant":
                    ticks=[13,27,37,47]
                if n=="door" and name=="run":
                    ticks=[7,16,22,90]
                if n=="flag_false" and name=="bite":
                    ticks=[3,18,28,33]
                if n=="roller" and name=="stuck":
                    ticks=[4,12,24,36]
                if n=="roller" and name=="roll":
                    ticks=[10,21,34,60]
                if n.startswith("fruit_") and name in ("drop","rise"):
                    ticks=[8,18,24,31]
                if n=="crown" and name in ("drop","rise"):
                    ticks=[18,29,37,43]
                if name=="steal":
                    ticks=[18,26,34,41]
                if name=="escape":
                    ticks=[6,17,25,34]
                if name=="triple":
                    ticks=[15,21,30,39]
                if n=="eclipse" and name=="down":
                    ticks=[12,23,35,53]
                if n=="eclipse" and name=="cage_swing":
                    ticks=[8,24,40,56]
                if n=="eclipse" and name=="cage_open":
                    ticks=[1,18,28,52]
                if name=="court_flip":
                    ticks=[0,14,23,46]
                if name=="queen_fan":
                    ticks=[11,21,28,38]
                if name=="diamond_glint":
                    ticks=[6,12,14,20]
                if name=="spade_burrow":
                    ticks=[12,20,25,40]
                if name=="joker_juggle":
                    ticks=[10,23,33,43]
                if name=="joker_rule":
                    ticks=[13,25,31,44]
                if name=="joker_last":
                    ticks=[10,22,33,49]
                if name=="joker_wild":
                    ticks=[13,27,37,69]
                if name=="bridge_board":
                    ticks=[10,24,33,47]
                if name=="mist_breath":
                    ticks=[9,29,39,52]
                if name=="tail_wave":
                    ticks=[21,32,40,49]
                if name=="hog_plate":
                    ticks=[0,15,25,40]
                if name=="hog_roll":
                    ticks=[10,29,45,68]
                if n=="iron_hog" and name=="hurt":
                    ticks=[1,5,10,20]
                if n=="iron_hog" and name=="down":
                    ticks=[7,16,40,48]
                if name=="worm_mound":
                    ticks=[5,18,28,44]
                if name in ("worm_break","worm_emerge"):
                    ticks=[1,12,23,40]
                if n=="bridge_board" and name=="down":
                    ticks=[1,8,16,25]
            for j,t in enumerate(ticks):
                out.paste(tile(n,name,t,h,121),(x+123*j,z+26))
        y+=53+r*162
    if copy:
        out.save(copy,quality=91)
    if not blind:
        for x,y,label,px,ink,anchor in labels:
            d.text((x,y),label,font=font(px),fill=ink,anchor=anchor)
    out.save(path)


def reel(names,path,blind=False):
    sequences=[]
    for n in names:
        if not clips(n):
            raise ValueError(f"{n} has no motion clips")
        seq=[]
        for name,c in clips(n).items():
            span=int(c.length)+(0 if c.loop else 1)
            # These two channels are discrete lookups. Hold each whole sample
            # long enough to see the weight/peg count, never interpolate them.
            hold=15 if name in ("ballast","pitch") else 1
            seq.extend((name,t) for t in range(span) for _ in range(hold))
        print(n,len(seq),flush=True)
        sequences.append(seq)
    hts=list(map(camera,names))
    total=max(map(len,sequences))
    assert total<=1800
    side=240
    rows=math.ceil(len(names)/5)
    cols=math.ceil(len(names)/rows)
    with open(path,"wb") as f:
        last={}
        for i in range(total):
            im=Image.new("RGB",(side*cols,(side+32)*rows),"#102530")
            d=ImageDraw.Draw(im)
            for col,(n,seq,h) in enumerate(zip(names,sequences,hts)):
                if i<len(seq):
                    c,t=seq[i]
                    last[n]=(c,tile(n,c,t,h,side-2,ss=1,marks=True))
                c,part=last[n]
                x,y=(col%cols)*side,(col//cols)*(side+32)
                im.paste(part,(x,y+32))
                if not blind:
                    d.text((x+6,y+4),n,font=font(14),fill=INK)
                    d.text((x+side-9,y+4),c if i<len(seq) else "·",font=font(14),fill=GOLD,anchor="ra")
            f.write(im.tobytes())
    print(f"{im.width}x{im.height}, {total} frames at 60 Hz")


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("kind",choices=["sheet","reel"])
    p.add_argument("names",nargs="+")
    p.add_argument("-o",required=True)
    p.add_argument("--blind",action="store_true")
    p.add_argument("--copy",help="Also save a contact sheet with all names withheld")
    a=p.parse_args()
    if a.kind=="sheet":
        sheet(a.names,a.o,a.blind,a.copy)
    else:
        reel(a.names,a.o,a.blind)
