"""Lighting and encounter studies for a moonlit harbor and the terraced kilns."""
import argparse

from PIL import Image, ImageDraw
import numpy as np

from atlas import stamp
from covers import Cover, OUT
from journey import icon
from preview import actor, clips, font, shot
from stage import Stage, compare

AA=Image.Resampling.LANCZOS


def overlay(s,n,x,clip,tick,lookup,index,prefix,y=0,mirror=False):
    """Sample only the state-specific tracks, preserving the action beneath."""
    pose=clips(n)[clip].sample(tick)
    pose.update({part:key for part,key in clips(n)[lookup].sample(index).items()
                 if part.startswith(prefix)})
    side=round(s.u*7)
    img=shot(actor(n,pose=pose,mirror=mirror),side,side,s.u/40,(0,0,0),ss=3)
    u,v=x*s.u,s.y-y*s.u
    a=img.getbbox()
    w=.36*(a[2]-a[0])
    ImageDraw.Draw(s.im,"RGBA").ellipse((u-w,v-.15*w,u+w,v+.19*w),fill=(9,17,33,140))
    stamp(s.im,img,u,v)


def mark(s,x,y,key,value=None,hot=False,group="status"):
    r=round(.405*s.u)
    u,v=x*s.u,s.y-y*s.u
    d=ImageDraw.Draw(s.im,"RGBA")
    d.ellipse((u-r,v-r,u+r,v+r),fill=(17,34,53,241),
              outline="#FFF488" if hot else "#8DD6CF",width=max(2,r//13))
    stamp(s.im,icon(group,key,round(1.69*r)),u,v)
    if value is not None:
        d.text((u+r*.9,v+r*.7),str(value),anchor="mm",fill="#FFFBE3",
               stroke_width=3,stroke_fill="#152038",font=font(round(r*1.18)))


def lamps(s,lamps,lit,reach):
    # Darken the unlit space, retaining the far water and moon in the mist.
    u=s.u
    y,x=np.ogrid[:s.h,:s.w]
    dim=np.ones((s.h,s.w),np.float32)
    for k in lit:
        beam=np.hypot((x-lamps[k]*u)/u,(y-s.y+.35*u)/u)
        dim*=np.clip((beam-reach+.4)/.8,0,1)
    veil=np.clip(1.19-(s.y-y)/(8*u),.31,1)
    s.im.paste((17,28,64),(0,0,s.w,s.h),Image.fromarray(np.uint8(137*veil*dim)))
    for k in lit:
        x=lamps[k]
        s.light(x,1.32,reach*1.1,(251,218,116),.93)
        d=ImageDraw.Draw(s.im,"RGBA")
        a,b=(x-reach)*u,(x+reach)*u
        d.ellipse((a,s.y-.22*u,b,s.y+.21*u),(255,214,85,82),outline="#FFF095",width=3)
        for p in (a,b):
            d.line((p,s.y-.12*u,p,s.y+.13*u),fill="#FFF099",width=5)
    for k,x in enumerate(lamps):
        s.place("harbor_lamp",x,action="lit" if k in lit else "idle",tick=18)


def scale_beam(s,left,right):
    # Keep the beam above the play space. The pans stay at their true
    # positions so the display never promises a change in collision height.
    (x,a),(y,b)=left,right
    h=s.y-s.u*3.08
    lean=.14*s.u*np.clip(b-a,-4,4)
    d=ImageDraw.Draw(s.im,"RGBA")
    u,v=x*s.u,y*s.u
    mid=(u+v)*.5
    for m,k in ((u,h-lean),(v,h+lean)):
        d.line((m,k,m,s.y-.78*s.u),(25,39,49,205),6)
        d.line((m,k,m,s.y-.78*s.u),(247,211,127,245),3)
    d.line((u,h-lean,v,h+lean),(30,43,51),11)
    d.line((u,h-lean,v,h+lean),(255,198,96),6)
    d.line((u,h-lean-1,v,h+lean-1),(255,246,175),2)
    d.polygon([(mid,h),(mid-25,h+34),(mid+25,h+34)],
              "#265365",outline="#FFD477",width=3)
    for m,k in ((u,h-lean),(mid,h),(v,h+lean)):
        d.ellipse((m-11,k-11,m+11,k+11),"#203654","#F8C56C",width=3)
        d.ellipse((m-4,k-4,m+4,k+4),"#ABEFEE")


def harbor(i):
    s=Stage("harbor",1920,26,base=4.52).set()
    if i==0:
        pans=((8.6,1),(17.6,3))
        scale_beam(s,*pans)
        for x,k in pans:
            overlay(s,"tide_pan",x,"light" if k==1 else "idle",24,"ballast",k,"weight_")
            mark(s,x,1.73,"light_pan" if k==1 else "ballast",k,k==1)
        s.place("post",3.85,action="aim",tick=35)
        s.place("brass_crab",13.6,action="clamp_spray",tick=33,mirror=True)
        s.place("balloon_ray",21.45,action="bubble_arc",tick=38,mirror=True)
    if i==1:
        for k in (1,2,3):
            x=6.06+k*3.15
            overlay(s,"bell_shell",x,"ring" if k==2 else "idle",26,"pitch",k,"peg")
            mark(s,x,2.24,"pitch_"+str(k),hot=k==2)
        s.place("tide",4.56,action="charge",tick=19,mirror=True)
        s.place("baton",19.1,action="downbeat",tick=20,mirror=True)
        s.place("whistler",22.3,action="whistle",tick=34,mirror=True)
    if i==2:
        lamps(s,(4.55,13.4),(0,),3.14)
        s.place("post",6.52,action="aim",tick=36)
        mark(s,6.52,1.37,"lamplight",hot=True)
        s.place("star",9.54,mirror=True)
        s.place("ink_puff",16.5,action="walk",tick=28,mirror=True)
        s.place("fog_whale",21.5,action="mist_breath",tick=46,mirror=True)
    return s.im


def harbor_card():
    c=Cover("harbor")
    c.halo(.42,.42,.63,(97,253,245),.64)
    c.halo(.206,.52,.43,(255,190,77),.94)
    c.put("fog_whale",.553,.65,.512,tick=36,yaw=0,mirror=True)
    c.put("harbor_lamp",.194,.728,.414,"lit",16)
    c.put("bell_shell",.319,.736,.207,"ring",10)
    c.put("ink_puff",.794,.701,.222,tick=25,yaw=20,mirror=True)
    c.put("brass_crab",.647,.775,.196,tick=29,yaw=-16)
    c.put("port_eelgrass",.071,.847,.246,yaw=13,dim=.35)
    c.put("port_eelgrass",.933,.838,.29,yaw=-11,dim=.44)
    return c.finish()


def kiln(i):
    s=Stage("kiln",1920,24,base=4.52).set()
    s.place("post",11.6,action="aim",tick=24)
    s.place("star",10.65,mirror=True)
    s.place("tide",12.55,mirror=True)
    if i==0:
        s.place("wick_toad",2.5,tick=5)
        s.light(6,.85,1.38,(255,161,41),.68)
        s.place("wick_cat",6,action="wick",tick=12)
        mark(s,6,2.3,"wick",hot=True)
        s.place("wick_heron",21.5,action="tile_beak",tick=25,mirror=True)
    if i==1:
        s.place("glaze_jar",3.5,tick=19)
        s.place("spoon_finch",6.5,tick=32)
        s.place("bisque_elephant",20,action="clay_ball",tick=28,mirror=True)
        mark(s,20,2.84,"glaze_3",3)
    if i==2:
        s.place("bellows_badger",3.5,action="coal_puff",tick=26)
        s.light(18.75,1.19,2.38,(255,114,32),.59)
        s.place("kiln_maw",18.75,action="hard",tick=16,mirror=True)
        mark(s,18.75,3.21,"stoke_hard",hot=True)
    return s.im


def kiln_card():
    c=Cover("kiln")
    c.halo(.54,.40,.74,(247,99,37),.85)
    c.halo(.26,.44,.42,(75,164,245),.53)
    c.put("kiln_maw",.555,.679,.558,"hard",23,yaw=-8,pitch=6)
    c.put("bisque_elephant",.24,.728,.352,tick=11,yaw=19,pitch=7)
    c.put("wick_cat",.772,.743,.39,"wick",14,yaw=-13,pitch=8)
    c.put("glaze_jar",.364,.773,.199,tick=22,yaw=14)
    c.put("spoon_finch",.828,.353,.158,tick=9,yaw=-21,roll=-12,ground=False)
    c.put("kiln_bamboo",.033,.798,.455,yaw=-5,dim=.45)
    c.put("kiln_bamboo",.952,.823,.352,yaw=7,mirror=True,dim=.43)
    return c.finish()


def triptych(scene,width=1920):
    images=[scene(k) for k in range(3)]
    panel=Image.new("RGB",(width,2180),"#142037")
    for k,img in enumerate(images[:2]):
        panel.paste(img.crop((0,409,width,949)),(0,550*k))
    panel.paste(images[-1],(0,1100))
    return panel,images[-1]


def badges(groups):
    cells=[(group,key) for group,keys in groups.items() for key in keys]
    cols=6
    out=Image.new("RGB",(cols*233,((len(cells)+cols-1)//cols)*249),"#172738")
    for i,(group,key) in enumerate(cells):
        x,y=(i%cols)*233,(i//cols)*249
        d=ImageDraw.Draw(out)
        d.rounded_rectangle((x+4,y+4,x+229,y+245),20,"#293A50")
        stamp(out,icon(group,key,157),x+116,y+87)
        tiny=icon(group,key,36)
        stamp(out,tiny,x+44,y+206)
        d.rounded_rectangle((x+88,y+176,x+145,y+234),8,"#D2E2CD")
        stamp(out,tiny,x+116,y+206)
        grey=tiny.convert("L").convert("RGBA")
        grey.putalpha(tiny.getchannel("A"))
        stamp(out,grey,x+188,y+206)
    return out


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("name",choices=["harbor","kiln"])
    p.add_argument("--images",nargs=2,metavar=("SCENES","BADGES"))
    p.add_argument("--compare",nargs=2,metavar=("REFERENCE","OUTPUT"))
    p.add_argument("--cover",action="store_true")
    a=p.parse_args()
    import sys
    from pathlib import Path
    sys.path.insert(0,str(Path(__file__).parent/"sculpt"))
    if a.name=="harbor":
        import sonar
        from landings import HARBOR
        scene,card=harbor,harbor_card
        groups={"portrait":HARBOR,**sonar.groups()}
    else:
        import sparks
        from pottery import KILN
        scene,card=kiln,kiln_card
        groups={"portrait":KILN,**sparks.groups()}
    if a.cover:
        card().save(OUT/(a.name+".png"))
    if a.images:
        panel,full=triptych(scene)
        panel.save(a.images[0],quality=95)
        badges(groups).save(a.images[1],quality=96)
        if a.compare:
            compare(full,*a.compare)
    elif a.compare:
        compare(scene(2),*a.compare)
