"""Side-on set dressing proof. One unit is forty cubes, viewed from ten degrees."""
import argparse
from functools import lru_cache
from pathlib import Path
from random import Random
import math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageOps

from preview import actor, bounds, shot, PLAYERS, ASSETS, rotation
from capture import look

try:
    import tomllib
except ModuleNotFoundError:
    import toml as tomllib

THEMES=Path(ASSETS).parent / "themes"
COLOURS="zenith horizon far hills foliage grass tips root clay deep rock fruit".split()


def theme(name):
    info=tomllib.loads((THEMES/(name+".toml")).read_text(encoding="utf8"))
    assert info["style"] in ("smooth","block")
    assert set(info["palette"])==set(COLOURS)
    assert len(info["layers"])>=3
    used=info["ground"]["grass"]+info["ground"]["embedded"]+[info["air"]["particle"]]
    used+=list(info.get("tiles",{}).values())
    for l in info["layers"]:
        used+=l["models"]
        for index,x,y,h in l["layout"]:
            assert h>0 and 0<=index<len(l["models"])
    for n in used:
        assert (Path(ASSETS)/(n+".txt")).is_file(),(name,n)
    return info


def rgb(c):
    return tuple((c>>i)&255 for i in (16,8,0)) if isinstance(c,int) else c


def mix(c,d,t):
    return tuple(int(u*(1-t)+v*t) for u,v in zip(rgb(c),rgb(d)))


@lru_cache(maxsize=96)
def render(n,h,action="idle",tick=0,yaw=0,roll=0,px=0):
    scene=actor(n,action,tick,turn=yaw,roll=roll)
    if n in ("cage","shield","ice_block"):
        fit=np.diag([1.24,.64,1.,1.])
        scene=[(g,fit@m,s) for g,m,s in scene]
    lo,hi=bounds(scene)
    scale=px or h/max(1,hi[1]-lo[1])
    w,k=np.ceil((hi-lo)*scale).astype(int)+6
    center=rotation(-10,0,0) @ np.r_[(lo+hi)*.5,0]
    im=shot(scene,w,k,scale,center,ss=2 if h>380 else 3)
    ox,oy=w*.5-(lo[0]+hi[0])*.5*scale,k*.5+(lo[1]+hi[1])*.5*scale
    return im,ox,oy


class Stage:
    def __init__(self,name,width=1920,span=24,base=4,seed=7):
        self.name=name
        self.t=theme(name)
        self.c={k:rgb(v) for k,v in self.t["palette"].items()}
        self.r=Random(seed)
        self.w,self.h=width,width*9//16
        self.u=width/span
        self.y=round(self.h-self.u*base)
        self.span=span
        self.im=Image.new("RGB",(self.w,self.h))

    def light(self,x,y,r,color,power):
        radius=round(self.u*r)
        # The corners of Pillow's radial gradient reach 255, the sides reach
        # only about 180. Fade all the way out before the edge of the square.
        mask=Image.radial_gradient("L").point(
            lambda u:round(255*power*(1-u/255)**2*min(1,max(0,(178-u)/38))))
        mask=mask.resize((2*radius,2*radius))
        self.im.paste(rgb(color),(round(x*self.u)-radius,round(self.y-self.u*y)-radius,
                                  round(x*self.u)+radius,round(self.y-self.u*y)+radius),mask)

    def inlet(self,level):
        """Darken the water toward the pier and break reflected light into ripples."""
        d=ImageDraw.Draw(self.im)
        y0=round(self.y-level*self.u)
        if y0>=self.y:
            return
        for y in range(y0,self.y):
            q=(y-y0)/(self.y-y0)
            d.line((0,y,self.w,y),fill=mix(self.c["horizon"],self.c["hills"],.19+.81*q**.57))
        d=ImageDraw.Draw(self.im,"RGBA")
        for _ in range(380):
            q=self.r.random()
            x=self.r.random()*self.w
            y=y0+q*(self.y-y0)
            dx=self.u*(.08+self.r.random()*.67)*(.5+q)
            if abs(x/self.u-14)<1.6+q:
                ink=(214,249,224,175)
            else:
                ink=(151,206,229,self.r.randrange(34,91))
            d.line((x-dx,y,x+dx,y),fill=ink,width=max(1,round(self.u*.03)))

    def sky(self):
        c,r=self.c,self.r
        d=ImageDraw.Draw(self.im)
        for i in range(self.h):
            d.line((0,i,self.w,i),fill=mix(c["zenith"],c["horizon"],min(1,i/self.y*1.4)**.83))
        if self.t["sky"] in ("dawn","dusk"):
            tx,h=self.span*{"tower":.625,"mound":.38,"bowl":.49}.get(self.t["world"],.55),5.75
            self.light(tx,h,5.2,(255,181,107),.76)
            x,y=tx*self.u,self.y-h*self.u
            rad=.73*self.u
            d.ellipse((x-rad,y-rad,x+rad,y+rad),fill=(255,229,164))
        if self.t["sky"]=="sun":
            self.light(self.span*.34,6.7,5.4,(255,243,185),.78)
            self.light(self.span*.34,6.7,1.7,(255,255,212),1.)
        if self.t["sky"]=="stars":
            self.light(14.1,5.65,4.25,(121,126,224),.32)
            self.light(6.1,4.3,5.25,(170,91,192),.23)
            for _ in range(158):
                x,y=r.randrange(self.w),r.randrange(self.y)
                rad=r.choice([.008,.012,.014,.023,.03])*self.u
                d.ellipse((x-rad,y-rad,x+rad,y+rad),fill=(208,214,238))
        if self.t["sky"]=="blue_hour":
            self.light(14,7.6,4.4,(183,255,233),.46)
            for _ in range(68):
                x,y=r.random()*self.w,r.random()*.43*self.y
                rad=r.uniform(.006,.025)*self.u
                d.ellipse((x-rad,y-rad,x+rad,y+rad),fill=(195,241,250))
        for layer in self.t["layers"]:
            if "waterline" in layer:
                self.inlet(layer["waterline"])
            for i,(k,x,y,h) in enumerate(layer["layout"]):
                n=layer["models"][k]
                self.place(n,x,y,h,mirror=i%2==1,yaw=0,shadow=False,
                           tint=c[layer["tone"]],fog=layer["fog"])
                if n=="lamp_post":
                    tx=x+h*(.38 if i%2==0 else -.38)
                    self.light(tx,y+h*.53,h*.44,(255,146,48),.65)
                    self.light(tx,y+h*.53,h*.17,(255,232,127),.92)
                if n=="torch":
                    self.light(x,y+h*.65,h*2.03,(255,122,39),.52)
                    self.light(x,y+h*.65,h*.43,(255,215,100),.84)
                if n=="port_beacon":
                    self.light(x,y+h*.73,h*.73,(255,179,76),.54)
                    self.light(x,y+h*.73,h*.17,(255,242,147),.96)
        # A cool wash keeps the low silhouettes behind the bright cast.
        limit=self.h if self.name=="isles" else self.y
        veil=Image.linear_gradient("L").resize((self.w,limit)).point(lambda n:int(185*(n/255)**7))
        self.im.paste(c["far" if self.name=="isles" else "foliage"],(0,0,self.w,limit),veil)
        if self.t["sky"]=="sun" and self.name!="isles":
            glow=Image.new("L",self.im.size)
            m=ImageDraw.Draw(glow)
            for tx,s in [(3,2.7),(4.2,.23),(7,1.1),(7.9,.35),(15,1.55),(16.2,.37)]:
                left=tx*self.u
                m.polygon([(left,0),(left+self.u*s,0),(left+self.u*(s+4.3),self.y),(left+self.u*4,self.y)],35)
            self.im.paste((255,240,167),(0,0,self.w,self.h),glow.filter(ImageFilter.GaussianBlur(self.u*.13)))
        return self

    def place(self,n,x,y=0,h=None,action="idle",tick=0,yaw=None,mirror=False,shadow=True,
              tint=None,fog=0.,roll=0,scale=1):
        if yaw is None:
            yaw=PLAYERS.get(n,look(n))
        px=0 if h else self.u/40*scale
        fg,ox,oy=render(n,round(self.u*(h or 1)),action,tick,yaw,roll,px)
        if mirror:
            fg=ImageOps.mirror(fg)
            ox=fg.width-ox
        if fog:
            a=fg.getchannel("A")
            fg=Image.blend(fg,Image.new("RGBA",fg.size,rgb(tint)),fog)
            fg.putalpha(a)
        cx,cy=x*self.u,self.y-y*self.u
        if shadow:
            w=fg.width*.36
            d=ImageDraw.Draw(self.im,"RGBA")
            for a,b in [(1.18,40),(1,54),(.6,90)]:
                d.ellipse((cx-w*a,cy-w*.16*a,cx+w*a,cy+w*.18*a),fill=(13,17,31,b))
            if self.t["sky"]=="vault":
                lights=[tx for l in self.t["layers"] for k,tx,_,_ in l["layout"] if l["models"][k]=="torch"]
                source=min(lights,key=lambda tx:abs(tx-x))
                shift=(x-source)*self.u*.19
                black=fg.getchannel("A").filter(ImageFilter.GaussianBlur(2)).point(lambda a:int(.53*a))
                dx,dy=round(cx-ox+shift),round(cy-oy+.12*self.u)
                self.im.paste((8,7,23),(dx,dy,dx+fg.width,dy+fg.height),black)
        self.im.paste(fg,(round(cx-ox),round(cy-oy)),fg)

    def air(self):
        r,t=self.r,self.t["air"]
        if self.t["sky"]=="rain":
            d=ImageDraw.Draw(self.im,"RGBA")
            for _ in range(round(480*t["density"])):
                x,y=r.random()*self.w,r.random()*self.y
                span=(.16+r.random()*.46)*self.u
                d.line((x,y,x-.32*span,y+span),fill=(213,245,254,r.randint(35,86)),
                       width=max(1,round(.018*self.u)))
            return self
        for _ in range(int(120*t["density"])):
            x,y=r.random()*self.span,r.random()*(self.y/self.u-.3)+.3
            self.place(t["particle"],x,y,.05+r.random()*.075,shadow=False,roll=r.randrange(360))
        return self

    def ground(self):
        u,b,r,c=self.u,self.y,self.r,self.c
        d=ImageDraw.Draw(self.im)
        def band(y,col,amp,period):
            p=[(x,b+u*(y+amp*(math.sin(x/(u*period))*.64+math.sin(x/(u*.41))*.24+r.uniform(-.09,.09))))
               for x in range(0,self.w+12,10)]
            d.polygon(p+[(self.w+12,self.h),(0,self.h)],col)
        band(-.11,c["grass"],.01,2)
        band(.11,mix(c["grass"],c["tips"],.52),.025,2)
        band(.2,mix(c["grass"],c["foliage"],.46),.13,.85)
        band(.36,c["root"],.12,.85)
        band(.55,mix(c["root"],c["deep"],.54),.125,.82)
        band(.7,c["clay"],.13,1.38)
        band(1.47,mix(c["clay"],c["deep"],.36),.22,1.92)
        band(2.4,mix(c["clay"],c["deep"],.72),.27,2.4)
        band(3.1,c["deep"],.31,1.6)
        for _ in range(int(self.span*12)):
            x=r.random()*self.w
            y=b+r.uniform(.55,3.45)*u
            size=r.uniform(.012,.083)*u
            d.ellipse((x-1.4*size,y-size,x+1.4*size,y+size),
                      fill=mix(self.im.getpixel((int(x),min(self.h-1,int(y)))),r.choice([c["tips"],c["deep"]]),r.uniform(.09,.29)))
        for _ in range(int(self.span*.58)):
            self.place(r.choice(self.t["ground"]["embedded"]),r.random()*self.span,-r.uniform(.87,3.1),
                       r.uniform(.21,.54),roll=r.randrange(-48,48),shadow=False,tint=c["deep"],fog=.43)
        if b+u*3.5<self.h:
            band(3.48,mix(c["rock"],c["deep"],.45),.07,2.1)
            for i in range(math.ceil(self.span)):
                x=i*u
                d.rounded_rectangle((x+2,b+3.52*u,x+u-1,b+4.12*u),radius=u*.12,fill=mix(c["rock"],c["deep"],r.uniform(0,.33)))
                d.line((x+.14*u,b+3.56*u,x+.76*u,b+3.56*u),fill=mix(c["rock"],c["tips"],.26),width=2)
        for _ in range(int(self.span*2.4)):
            x=r.uniform(.04,self.span)
            self.place(r.choice(self.t["ground"]["grass"]),x,.07,r.uniform(.11,.28),yaw=r.randint(-30,30),
                       shadow=False,tint=c["grass"],fog=.28)
        if self.t["ground"]["surface"]=="type_floor":
            for i in range(math.ceil(self.span)):
                l=i*u
                d.rounded_rectangle((l,b-u*.035,l+u-1,b+u*.38),radius=u*.07,fill=c["rock"])
                self.place("wall_dash",i+.5,-.295,.205,tint=c["grass"],fog=.52,shadow=False)
                self.place("hall_hash",i+.5,-3.96,.71,tint=c["rock"],fog=.72,shadow=False)
        if self.t["ground"]["surface"]=="paving":
            for i in range(math.ceil(self.span)):
                l=i*u
                d.rounded_rectangle((l,b-u*.06,l+u-1,b+u*.26),radius=u*.06,
                                    fill=mix(c["rock"],c["deep"],r.uniform(0,.32)))
                d.line((l+.04*u,b+1,l+.94*u,b+1),fill=mix(c["rock"],c["tips"],.44),width=4)
        return self

    def set(self):
        return self.sky().air().ground()

    def terrain(self,heights,bottom=None):
        """Clip the ground at one elevation per image column. NaNs leave air."""
        self.sky().air()
        sky=self.im
        if bottom is None:
            # Exposed rear wall of a cut. The distant fence remains anchored
            # on the shelf behind the cut, even below the projected skyline.
            d=ImageDraw.Draw(sky)
            for i in range(self.y,self.h):
                fade=min(1.,(i-self.y)/(1.25*self.u))
                d.line((0,i,self.w,i),fill=mix(self.c["foliage"],self.c["deep"],.36+.64*fade))
            d.line((0,self.y,self.w,self.y),fill=self.c["foliage"],width=4)
            if self.name=="bowl":
                for i in range(3):
                    border=[(x,self.y+self.u*(.24+.86*i+.3*math.sin(x/(1.21*self.u)+i*1.5)))
                            for x in range(0,self.w+12,10)]
                    d.polygon(border+[(self.w+12,self.h),(0,self.h)],
                              mix(self.c["hills"],self.c["deep"],.26+.26*i))
        self.im=Image.new("RGB",sky.size,(0,0,0))
        self.ground()
        soil=np.asarray(self.im)
        self.im=sky
        dest=np.array(sky)
        h=np.broadcast_to(heights,(self.w,))
        for x,z in enumerate(h):
            if not np.isfinite(z):
                continue
            dy=round(z*self.u)
            y0=max(0,round(self.y-.43*self.u)-dy)
            y1=self.h if bottom is None else min(self.h,self.y-round(bottom[x]*self.u))
            if y0>=y1:
                continue
            rows=np.arange(y0,y1)
            src=rows+dy
            if bottom is None:
                # Preserve the common, unbroken stone floor beneath shallow cuts.
                span=max(1,min(3.46*self.u,self.h-self.y-1)+dy)
                weight=np.clip((rows-self.y+dy)/span,0,1)
                src=rows+np.rint(dy*(1-weight**1.65)).astype(int)
            line=soil[np.clip(src,0,self.h-1),x]
            solid=np.any(line,axis=1)
            dest[y0:y1,x][solid]=line[solid]
        self.im=Image.fromarray(dest)
        return self


def orchard_scene(number=1):
    if number not in (1,2,3):
        raise ValueError("choose orchard, orchard_2 or orchard_3")
    s=Stage("orchard",span=30,base=4.7)
    x=np.arange(s.w)/s.u
    if number==1:
        path=np.zeros_like(x)
        path[(x>9.3)&(x<11.2)]=-.85
        path[(x>19.7)&(x<21.8)]=-1.24
        s.terrain(path)
        for at,h in [(8.7,2),(17.7,3),(23.4,2)]:
            for i in range(h):
                s.place("block_stone",at,i*.4,.43,shadow=False)
        s.place("thorn_wall",1.22,action="advance",tick=20)
        s.place("tide",4.6,action="walk",tick=9,mirror=True)
        s.place("fruit_down",6.68,2.38,shadow=False)
        s.place("fruit_up",12.12)
        s.place("flag",13.9,action="idle",tick=11)
        s.place("spike",15.22,action="stab",tick=20)
        s.place("flag_false",18.72,action="idle",tick=11)
        s.place("star",19.13,1.68,action="fly",tick=10,mirror=True,shadow=False)
        s.place("post",24.91,action="walk",tick=6)
        s.place("door",26.8,action="run",tick=31)
    if number==2:
        s.set()
        s.place("crown",25.6,action="drop",tick=26,mirror=True)
        for i,tx in enumerate((3.1,6.7,10.2,11.8,14.7,17,19.8,22.1)):
            s.place("fruit_down",tx,1.81+.51*(i%3),action="drop",tick=19,shadow=False)
            d=ImageDraw.Draw(s.im,"RGBA")
            d.ellipse(((tx-.37)*s.u,s.y-.13*s.u,(tx+.37)*s.u,s.y+.08*s.u),fill=(65,24,29,167))
        s.place("tide",8.4,action="aim",tick=43,mirror=True)
        s.place("post",15.9,action="item",tick=11)
        s.place("star",21,action="charge",tick=9,mirror=True)
    if number==3:
        s.terrain(-np.clip((1.44-np.abs(x-15))*2.1,0,1.01))
        for at in [.51,29.48]:
            for i in range(6):
                s.place("block_stone",at,i*.48,.53,shadow=False)
        s.place("tide",10.3,action="aim",tick=17,mirror=True)
        s.place("post",12.4,action="charge",tick=15)
        s.place("star",18.3,action="shoot",tick=1)
        s.place("roller",15,-1.01,action="stuck",tick=17)
    return s.im


def stage(name):
    if name.startswith("orchard"):
        if name not in {"orchard","orchard_1","orchard_2","orchard_3"}:
            raise ValueError("unknown orchard stage")
        return orchard_scene(1 if name=="orchard" else int(name.split("_")[1]))
    s=Stage(name).set()
    if name.startswith("tower"):
        s.place("tide",5.9,action="aim",tick=61,mirror=True)
        s.place("post",8.3,action="charge",tick=14)
        s.place("star",10.1,action="shoot",tick=6,mirror=True)
        s.place("shot_fork",12.47,1.65,shadow=False,roll=24)
        if name=="tower":
            s.place("glob",18.5,action="idle",tick=12,mirror=True)
            s.place("glue_drop",14.15,.77,shadow=False,roll=135)
        elif name=="tower_2":
            s.place("warden",14.3,action="smash",tick=20,mirror=True)
            for i in range(3):
                s.place("chanter",17.4+i*1.2,action="chant",tick=24+i*5,mirror=True)
        elif name=="tower_3":
            s.place("clock",17.6,action="gears",tick=59)
            for i in range(3):
                s.place("brass_gear",6.1+i*2.05,2.4+i*.45,roll=17*i,shadow=False)
        else:
            s.light(15.7,2.56,2.74,(146,56,152),.36)
            s.place("heart",15.7,1.67,action="limit",tick=31,shadow=False)
            for i in range(12):
                s.place("thorn_ray",4.55+i*.18,1.31+(i%4)*.33,shadow=False,roll=i-6)
    if name=="letters":
        s.place("tide",9.5,action="charge",tick=17)
        s.place("star",11.4,action="aim",tick=37,mirror=True)
        s.place("post",13.3,action="shoot",tick=4)
        for j,(x,y) in enumerate([(4.21,1.51),(6.4,2.33),(19.36,1.25)]):
            s.place("bat",x,y,action="walk",tick=j*8)
        s.place("hob",20.8,action="smash",tick=18)
        s.place("snake",7.73,action="walk",tick=3)
        s.place("snake",17.4,action="walk",tick=18)
        s.place("box_heal",5.51,action="still")
        s.place("box_heal",15.02,action="break",tick=7)
        s.place("mimic",15.02,action="reveal",tick=13)
        s.place("shot_fork",16.4,1.81,shadow=False,roll=-6)
    if name=="temple":
        u,b=s.u,s.y
        d=ImageDraw.Draw(s.im)
        for i in range(6):
            for j in range(2):
                a=(18+i)*u
                y=b-(j+1)*.5*u
                d.rounded_rectangle((a,y,a+u-1,y+.5*u-1),radius=.07*u,fill=mix(s.c["rock"],s.c["deep"],.14*j))
                d.line((a+.1*u,y+4,a+.88*u,y+4),fill=(155,137,129),width=4)
        s.place("spring",6.1,action="idle",tick=8)
        s.place("spring",14,action="freeze",tick=16)
        s.light(14,.87,1.55,(142,219,255),.58)
        s.place("ice_wall",14,action="enter",tick=15)
        s.place("tide",4.4,action="aim",tick=52,mirror=True)
        s.place("post",8.1,action="charge",tick=14)
        s.place("star",10.4,action="shoot",tick=7,mirror=True)
        s.place("drake",20.6,1,action="inhale",tick=54,mirror=True)
    if name=="jungle":
        s.place("old_tree",18,action="charge",tick=78,mirror=True)
        s.light(17.54,1.31,1.75,(255,220,96),.23)
        for i,x in enumerate([11.6,13.3,14.4]):
            s.place("spark",x,action="walk",tick=i*4,mirror=True)
        s.place("tide",4.5,action="aim",tick=31,mirror=True)
        s.place("post",6.5,action="shoot",tick=1)
        s.place("star",8.5,action="caged",tick=20,mirror=True)
        s.place("cage",8.5)
        s.place("shot_ice",13.21,2.88,shadow=False,roll=-8)
    return s.im


def compare(im,reference,path):
    out=Image.new("RGB",(1924,540),"#172a34")
    out.paste(ImageOps.fit(Image.open(reference).convert("RGB"),(960,540)),(0,0))
    out.paste(im.resize((960,540),Image.Resampling.LANCZOS),(964,0))
    out.save(path,quality=94)


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("name")
    p.add_argument("-o",required=True)
    p.add_argument("--compare",nargs=2)
    a=p.parse_args()
    im=stage(a.name)
    im.save(a.o)
    if a.compare:
        compare(im,*a.compare)
