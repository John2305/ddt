"""Author the crawl in camera space, then bake back to the original joint hierarchy."""
from functools import lru_cache
from pathlib import Path
import sys
import math

import numpy as np
from scipy.spatial.transform import Rotation

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from voxels import ASSETS, load_model, Palette, rotation

NATIVE={"tide":-52,"star":-52,"post":52}


@lru_cache
def rig(n):
    return load_model(n,Palette())


@lru_cache
def solid(n,part):
    p=rig(n).parts[part]
    return np.argwhere(p.grid).astype(float)+.5-p.pivot


def angles(m):
    y,x,z=Rotation.from_matrix(m).as_euler("YXZ",degrees=True)
    return np.round([x,y,z],5)


class Figure:
    def __init__(self,name):
        self.name=name
        self.sign=1 if name=="post" else -1
        self.skeleton=rig(name)
        self.pose={}
        self.axes={None:(np.zeros(3),rotation(0,NATIVE[name],0),1.)}

    def put(self,n,f,h,d,pitch=0,yaw=75,roll=0,scale=1,floor=None):
        p=self.skeleton.parts[n]
        base,axes,unit=self.axes[p.parent]
        at=np.array((f*self.sign,h,d),float)
        m=rotation(pitch,self.sign*yaw,self.sign*roll)
        if floor is not None:
            vertical=m[1]*np.array(scale)
            at[1]=floor-(solid(self.name,n)@vertical).min()+np.abs(vertical).sum()*.5
        self.axes[n]=(at,m,scale)
        self.pose[n]=((axes.T@(at-base))/unit-p.joint,angles(axes.T@m),np.asarray(scale)/unit)

    def relative(self,n,r=(0,0,0),p=(0,0,0),s=1):
        self.pose[n]=(np.array(p),np.array(r),np.asarray(s))

    def text(self):
        # Round after solving the parent space. Two decimals accumulate drift
        # at the end of a bent arm through several scaled joints.
        def values(a):
            return " ".join(("%.5f" % q).rstrip("0").rstrip(".") for q in np.atleast_1d(a))
        return {k:"pos "+values(p)+" rot "+values(r)+" scale "+values(s)
                for k,(p,r,s) in self.pose.items()}


def prone(n,reach=0,rear=0,arch=0,kick=0,other=0,elbow=0,
          nod=0,tilt=0,look=0,settle=0,chin=0,wave=0,lean=0,glide=False):
    a=Figure(n)
    put=a.put
    s=a.sign
    # Limb contacts can remain stationary while the belly moves between them.
    mid=(reach+rear)*.5
    f=-1.6+mid
    put("body",f,0,0,78-arch*13+settle*7,78,scale=.84,floor=.12+arch*1.4)
    h={"post":4.45,"tide":4.1,"star":4.22}[n]+.42*arch+chin-settle*1.7
    hf=7.45+reach+settle*.4
    hp=-10+nod+settle*47
    head_scale={"tide":.81,"star":.74,"post":.79}[n]
    put("head",hf,h,0,hp,48+look,tilt,head_scale,floor=-.25 if settle>=.8 else None)
    for side,j in (("l",1),("r",-1)):
        near=-s*j
        flex=kick if near>0 else other
        # Boots are horizontal with the toes touching down at rest.
        put("leg_"+side,-8.6+rear,0,near*3.05,94+flex*25,86,scale=(.97,1.04,.85),
            floor=max(0,flex)*2.1)
        put("arm_"+side,.9+reach+.75*(near<0),0,near*5.9,-63+elbow*17-4*settle,
            83,-near*3,(.92,.99,.9),floor=elbow*2.4)
    if n=="post":
        put("bag",-7.4+mid,13.6+.85*arch+wave*.35,3,6-arch*6,73,-5,.85)
        put("scarf",f-1,7.3+arch,-2,37+wave*11,82,0,(.88,.7,.78))
    else:
        put("skirt",f,0,0,82-7*arch,80,scale=(.84,1.05,.55),floor=.08+.3*arch)
        put("hair",hf-4.2,h+7.9,0,55-4*arch+wave*3,70,0,
            (.79,1.06,.64) if n=="tide" else (.74,.96,.57),floor=.35+arch*.3)
        if n=="tide":
            put("bow",f-3.4,8.7+arch,-1,45+wave*5,81,3,.82)
            put("lock",hf+1,0,-6.8,26,52,scale=.8,floor=.55)
        else:
            put("lock",hf+1,h+2,1,37+wave*3,53,0,(.72,.68,.76),floor=.25+chin*.35)
            for j,side in [(1,"l"),(-1,"r")]:
                put("coat_"+side,f,0,j*1.7,79+wave*6,80,scale=(.8,1.1,.55),floor=.12)
                put("tail_"+side,f-3,0,j*1.3,85+wave*7,83,scale=(.79,1.09,.64),floor=.15)
            put("cape",f,0,3.1,75+wave*10,72,scale=(.73,.95,.64),floor=.5)
            put("hole",-9.9+mid,12.4+arch+wave*.58,7.3,52,4,0,1.)
            a.relative("ring",(0,lean,0))
    if glide:
        a.relative("root",p=(0,1.85,0))
    return a


def crawl(n,t):
    half=t%24
    # The back foot pushes as the head reaches. Then the elbows hold while the
    # trailing legs catch up. Use linear interpolation over the support interval.
    if half<=12:
        u=half/12
        reach=-3*math.cos(math.pi*u)
        rear=3-6*u
        lift,fold=math.sin(math.pi*u),0
    else:
        u=(half-12)/12
        reach=3-6*u
        rear= -3*math.cos(math.pi*u)
        lift,fold=0,math.sin(math.pi*u)
    return prone(n,reach=reach,rear=rear,arch=.18*lift+.95*fold,
                 kick=fold*.9,other=fold*.55,elbow=lift*.83,
                 nod=-4*lift+4*fold,tilt=1.5*math.sin(t*math.pi/12),
                 chin=.35*fold,wave=lift-fold,lean=t*15)


if __name__=="__main__":
    from preview import actor, bounds, shot, Image
    im=Image.new("RGB",(1320,990),"#19313A")
    for j,n in enumerate(["tide","post","star"]):
        for i,g in enumerate([prone(n),crawl(n,6),crawl(n,12),crawl(n,18)]):
            pose={k:dict(pos=v[0],rot=v[1],scale=np.broadcast_to(v[2],3)) for k,v in g.pose.items()}
            sc=actor(n,pose=pose)
            lo,hi=bounds(sc)
            print(n,i,lo.round(1),hi.round(1))
            fg=shot(sc,330,328,6.6,(0,10,0),ss=2)
            im.paste(fg,(i*330,j*330),fg)
    im.save(sys.argv[1],quality=94)
