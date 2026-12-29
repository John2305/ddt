"""Bake the three prone performances. Cheer is the sole upright celebration."""
from pathlib import Path
import math
import numpy as np
from forms import clip
from prone import ASSETS, NATIVE, prone, crawl

ANIM=Path(ASSETS)/"anim"


def motion(label,length,poses,loop=False,release=None,stride=None):
    keys=[]
    prev={k:v[1] for k,v in prone(poses[0][1].name).pose.items()}
    for item in poses:
        t,f,*ease=item
        for name,(p,r,s) in f.pose.items():
            if name!="ring":
                last=prev.get(name,r)
                r=r+360*np.round((last-r)/360)
                f.pose[name]=(p,r,s)
                prev[name]=r
        keys.append((t,f.text(),ease[0] if ease else "smooth"))
    return clip(label,length,keys,loop,release,stride)


def pause(n,t):
    cycle=t/120*math.tau
    blink=53<=t<59
    tap=max(0,1-abs(t-60)/23)
    a=prone(n,chin=.48*math.sin(cycle*2)+.9*tap,
            kick=max(0,math.sin(cycle*2))*.59,other=max(0,-math.sin(cycle*2))*.43,
            nod=2*math.sin(cycle*2)-6*tap,look=-10*tap,tilt=3*tap,
            wave=math.sin(cycle*2),lean=t*3)
    j="arm_r" if n=="post" else "arm_l"
    a.put(j,1+3*tap,0,5.9,-63-23*tap,81,2*tap,(.92,.99,.9),floor=1.6*tap)
    a.relative("glad",s=(1,1,.18) if blink else 0)
    return a


def weapon(n,angle=20,power=0,k=0):
    high=angle/90
    push=max(0,1-k/16) if k else 0
    a=prone(n,nod=-high*20+push*9,look=-5,chin=1.2*high,
            arch=power*.52,kick=push*.68,other=.35*push,wave=power-push,lean=angle*2)
    if n=="tide":
        # The near arm passes the shoulder at release and follows through in front.
        pitch={1:205,3:249,5:267,8:279,12:301,18:307}.get(k,64+22*high+86*power)
        a.put("arm_l",-.25+2*push,7.5+1.55*power,8.9,pitch,74,-8,.99)
        a.put("arm_r",2.5,0,-5.4,-65-11*high,82,0,.98,floor=.1)
    elif n=="star":
        a.put("arm_l",-1.8,7.7+1.45*high,8.85,-58-25*high,65,-7,.97)
        scale=(.98+.30*power)*(1-.28*push)
        a.put("hole",-.8+1.2*push,14+3*high,12,60+10*high,1,0,scale)
    else:
        # The fork pivot is at the centre of the gripping palm.
        a.put("arm_r",-4.45,8.2+1.35*high,10.35,-44-18*high+6*push,74,0,.94)
        at,axes,unit=a.axes["arm_r"]
        grip=at+axes@(np.array([-2.8,-6.5,4.2])*unit)
        a.put("fork",*grip,pitch=-1-27*high+11*push,yaw=23,scale=.87)
        a.relative("band",s=(1,1,.2+.87*power))
        a.put("arm_l",1.4,0,-5.5,-60,75,-7,.94,floor=.08)
    return a


def release(n):
    keys=[]
    for t,p in [(0,1),(1,.95),(3,.04),(5,.24),(8,.12),(12,.05),(18,0),(26,0)]:
        a=weapon(n,20,p,t) if t<26 else prone(n)
        if n=="tide" and t==0:
            a.put("arm_l",.8,6.45,8.9,181,74,-8,.99)
        if n=="post":
            if t==26:
                a.put("fork",2,4,9,-7,34,scale=0)
                a.relative("band",s=(1,1,.2))
            elif t>=12:
                pos,r,scale=a.pose["fork"]
                a.pose["fork"]=(pos,r,scale*(18-t)/6)
        if n=="star":
            a.relative("ring",(0,720*t/26,0))
        keys.append((t,a,"out" if t==3 else "smooth"))
    return motion("shoot",26,keys,release=0)


def reactions(n):
    a=[]
    j="arm_r" if n=="post" else "arm_l"
    for t,r in [(0,0),(7,.26),(15,1),(21,.71),(30,0)]:
        g=prone(n,chin=r,nod=-9*r,kick=r*.4)
        if r:
            g.put(j,1-3*r,5+4*r,6.4,-62-102*r,79,5,.98)
        a.append((t,g))
    yield motion("item",30,a)
    for action,seq in [
        ("hurt",[(0,0.),(3,1.),(8,.95),(14,.18),(22,0.)]),
        ("land",[(0,.03),(4,.86),(9,.15),(20,0.)]),
        ("down",[(0,0.),(6,.05),(15,1.),(21,.68),(29,1.),(44,1.)])]:
        a=[]
        for t in range(seq[-1][0]+1):
            r=np.interp(t,*zip(*seq))
            g=prone(n,settle=r,tilt=r*6,elbow=.22*r,
                    kick=.75*r*max(0,1-t/24),other=.38*r*max(0,1-t/24),
                    nod=3*r,wave=-.7*r)
            g.relative("dizzy",s=(1,1,.21) if r>.6 and action!="land" else 0)
            a.append((t,g,"linear"))
        yield motion(action,seq[-1][0],a)
    for action,end in [("fall",32),("fly",52),("ghost",84),("frozen",18),("caged",42)]:
        seq=[]
        for i in range(5):
            t=round(i*end/4)
            j=math.sin(i*math.pi*.5)
            if action=="frozen":
                g=prone(n,nod=j*.7,tilt=-j*.95)
                g.relative("glad",s=(1,1,.2))
            elif action=="caged":
                g=prone(n,reach=j*.84,nod=j*8,tilt=4*j,kick=.42-.39*j,look=-j*14)
            else:
                g=prone(n,nod=4*j,tilt=3*j,chin=.46*j,wave=j,glide=action=="fly",
                        kick=.55+.43*j,other=.47-.41*j,elbow=.74 if action=="fall" else .18)
                if action=="ghost":
                    g.relative("root",r=(0,0,j*3),p=(0,4.8+j*2.8,0))
                if action=="fall":
                    g.relative("root",r=(7+5*j,0,0),p=(0,2,0))
            seq.append((t,g))
        yield motion(action,end,seq,True)


def make(n):
    path=ANIM/(n+".txt")
    cheer="clip cheer\n"+path.read_text(encoding="utf8").split("clip cheer\n",1)[1].split("\nclip ",1)[0].rstrip()
    if n=="star":
        cheer=cheer.replace("leg_l  rot -10 0 6","leg_l  rot 0 0 0").replace("leg_r  rot 6 0 -4","leg_r  rot 0 0 0")
    if n=="tide" and "key 26 smooth\n  leg_l" not in cheer:
        cheer=cheer.replace("key 26 smooth\n","key 26 smooth\n  leg_l rot 0 0 0\n  leg_r rot 0 0 0\n")
    if n!="tide" and "# Celebration jump" not in cheer:
        cheer+="\n# Celebration jump\nkey 12 in\n  root pos 0 0 0\nkey 22 out\n  root pos 0 8 0\nkey 32 in\n  root pos 0 0 0"
    keys=[(t,pause(n,t)) for t in (0,15,30,42,52,53,58,59,60,74,82,90,105,120)]
    actions=[motion("idle",120,keys,True),
             motion("walk",24,[(t,crawl(n,t),"linear") for t in range(25)],True,stride=12),
             motion("aim",90,[(a,weapon(n,a),"linear") for a in (0,45,90)])]
    charge=[]
    for t,p in [(0,.66),(12,1),(24,.74),(36,1),(48,.66)]:
        g=weapon(n,20,p)
        if n=="star":
            g.relative("ring",(0,t*15,0))
        charge.append((t,g))
    actions.extend([motion("charge",48,charge,True),release(n),*reactions(n),cheer])
    path.write_text("\n\n".join(actions)+"\n",encoding="utf8",newline="\n")


if __name__=="__main__":
    for name in NATIVE:
        make(name)
