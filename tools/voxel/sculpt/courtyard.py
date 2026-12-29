"""The water courtyard. All loose ice is keyed from the same waterline."""
import math
import numpy as np
from forms import Form, clip, tr, save, COORD

x,y,z=COORD


def sprout():
    soil=Form("mound").orb("E",(0,1,0),(10,2,7)).orb("F",(-1,2,0),(7,2,6))
    stalk=Form("stem",(0,2,0),"mound").path("B",[(0,2,0),(-1,8,1),(1,14,0),(0,23,0)],2)
    parts=[soil,stalk]
    for j in range(4):
        s=1 if j%2==0 else -1
        h=5+j*3
        leaf=Form("leaf_"+str(j),(0,h,0),"stem")
        leaf.path("BCCB"[j],[(0,h,0),(s*6,h+3,0),(s*11,h+7,-1)],(1.2,3.6,1.1))
        leaf.line("C" if j!=1 else "Q",(s*4,h+3,3),(s*9,h+6,1),1.08)
        parts.append(leaf)
    bud=Form("bud",(0,22,0),"stem").orb("C",(0,22,0),(4,4.3,4))
    bud.orb("v",(0,24,1),(3.2,3,3))
    parts.append(bud)
    for i in range(5):
        a=math.tau*i/5
        p=Form("petal_"+str(i),(0,24,2),"stem")
        p.orb("w",(math.sin(a)*6,24+math.cos(a)*6,2),(4.2,4.3,2.5))
        parts.append(p)
    parts.append(Form("sun",(0,24,4),"stem").orb("y",(0,24,4),4).orb("d",(-1,25,6),2.3))

    def stage(j,bend=0,bob=0):
        b=min(1,j*.25)
        pose={"stem":tr(rot=(0,0,bend),scale=(1,.46+.54*b+bob,1)),
              "bud":tr(scale=[0,0,.45,1,.86][j]), "sun":tr(scale=int(j==4))}
        for i in range(4):
            a=(1 if i%2 else -1)*(23*(1-b)+bend*2)
            pose["leaf_"+str(i)]=tr(rot=(0,0,a),scale=min(1,.74+.14*j) if i<j+2 else 0)
        for i in range(5):
            pose["petal_"+str(i)]=tr(rot=(0,0,(1-b)*48),scale=int(j==4))
        return pose

    actions=[clip("grow",96,[(i*24,stage(i),"smooth") for i in range(5)])]
    for i in range(5):
        actions.append(clip("idle" if i==0 else "stage_"+str(i+1),72,
                            [(0,stage(i)),(19,stage(i,5,.025),"smooth"),
                             (52,stage(i,-5,.024),"smooth"),(72,stage(i),"smooth")],True))
    actions.append(clip("hurt",24,[(0,stage(3)),(5,stage(3,22,-.12),"out"),
                                   (15,stage(3,-8),"smooth"),(24,stage(3),"smooth")]))
    wilt=stage(0,49,-.17)
    for i in (0,1):
        wilt["leaf_"+str(i)]=tr(rot=(0,0,-42),scale=.31)
    actions.append(clip("down",38,[(0,stage(3)),(11,stage(2,-14,-.08)),(28,stage(1,31,-.12),"in"),
                                   (38,wilt,"out")]))
    save("sprout",parts,"One new pair of leaves, a tightly held bud and five unfurling petals.",actions)


def water():
    basin=Form("bowl").orb("7",(0,2,0),(19,3,11))
    basin.orb("I",(0,4,0),(15,2,8)).orb("K",(0,5,0),(10,1.6,6))
    for i in range(10):
        a=math.tau*i/10
        basin.orb("7889"[i%4],(16*math.sin(a),4,9*math.cos(a)),(4.6,3,3.4),2.8)
    water=Form("jet",(0,5,0),"bowl").line("I",(0,5,0),(0,14,0),3.2,1.7)
    water.path("K",[(-8,7,0),(-6,11,0),(-3,12,0),(0,9,0),(4,13,0),(8,9,0)],1.4)
    parts=[basin,water]
    for i in range(5):
        parts.append(Form("drop_"+str(i),(0,6,0),"bowl").orb("KSISI"[i],(0,6,0),1.75))
    def fountain(t,freeze=0):
        pose={"jet":tr(scale=(1,1+.18*math.sin(t*math.pi/12)+freeze,1))}
        for i in range(5):
            a=(i*.2+t/24)%1.
            pose["drop_"+str(i)]=tr(pos=((i-2)*6*a,math.sin(a*math.pi)*(9+i*1.2+freeze*12),i-2),
                                      scale=math.sin(a*math.pi)**.6*(1+.5*freeze))
        return pose
    end={"jet":tr(scale=0)}
    end.update({"drop_"+str(i):tr(scale=0) for i in range(5)})
    save("spring",parts,"Water spout and cut stone lip.",[
        clip("idle",24,[(t,fountain(t),"linear") for t in range(25)],True),
        clip("freeze",26,[(t,fountain(t,t/12),"linear") for t in range(15)]+[(23,end),(26,end)]),
        clip("frozen",12,[(0,end),(12,end)],True)])
    # Three mutually supporting spires. White ribs catch the flash as they grow.
    pieces=[]
    for i,(u,h,v) in enumerate([(-4,47,1),(4,51,-2),(0,64,2)]):
        p=Form("ice_"+str(i),(u,0,v))
        mask=(abs(x-u)/4.5+abs(z-v)/5.5<=1.2)&(y>=0)&(y+2.4*abs(x-u)+1.5*abs(z-v)<h)
        p.mark("J",mask).mark("I",mask&(x<=u)).mark("K",mask&(y>h-12))
        p.mark("T",mask&((y+1.4*(x-u))%19<5)).mark("S",mask&((x-u<-1)&(z>v+2)|(y>h-6)))
        if i==2:
            p.line("K",(0,1,6),(0,38,6),1.5,1.3)
            for b in [12,28]:
                for sign in [-1,1]:
                    p.line("K",(0,b,6),(5*sign,b+6,6),1.4)
            p.orb("W",(0,37,6),(1.8,3,1.7))
        pieces.append(p)
    for i in range(8):
        p=Form("shard_"+str(i),(0,0,0),hidden=True)
        p.orb("KSIW"[i%4],(0,0,0),(1.6,3.4,1.4))
        pieces.append(p)
    def rise(t):
        pose={}
        for i in range(3):
            a=min(1,max(0,(t-3*i)/16))
            h=1-(1-a)**3
            pose["ice_"+str(i)]=tr(scale=(min(h*2,1),h,min(h*2,1)))
        for i in range(8):
            a=max(0,min(1,(t-i-3)/22))
            side=(1 if i%2 else -1)
            pose["shard_"+str(i)]=tr(pos=(side*(6+a*(11+i)),(1-(1-a)**2)*(38+6*i)-12*a*a,8),
                                      rot=(0,0,side*(36*a+9*i)),scale=math.sin(math.pi*a))
        return pose
    def crack(t):
        pose={}
        for i in range(3):
            side=-1 if i==0 else 1
            pose["ice_"+str(i)]=tr(rot=(0,0,-side*t*25),scale=1-t*t)
        for i in range(8):
            side=-1 if i%2==0 else 1
            pose["shard_"+str(i)]=tr(pos=(side*(6+t*(7+i)),(6+6*i)*(1-t*t)+t*(1-t)*41,8),
                                      rot=(0,0,side*(124*t+9*i)),scale=math.sin(math.pi*t)*1.55)
        return pose
    save("ice_wall",pieces,"Freeze in three waves. Sparkles peak as the spires settle.",[
        clip("enter",34,[(t,rise(t),"linear") for t in range(35)]),
        clip("idle",80,[(0,{"root":tr(scale=1)}),(80,{"root":tr(scale=1)})],True),
        clip("break",28,[(t,crack(t/28),"linear") for t in range(29)])])


if __name__=="__main__":
    sprout()
    water()
