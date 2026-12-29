"""Small parametric sculptures in shared world coordinates."""
from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from voxels import ASSETS, Palette, Model, Part, save_model, number

PAL = Palette()
BASE = np.array([-48,-40,-48])
COORD = np.ogrid[-47.5:48, -39.5:88, -47.5:48]


class Form:
    def __init__(self, name="body", pivot=(0,0,0), parent=None, hidden=False):
        self.name, self.parent, self.hidden = name, parent, hidden
        self.pivot = np.array(pivot,float)
        self.grid = np.zeros((96,128,96),np.uint8)

    def mark(self, ink, mask, region=None, paint=False):
        view = self.grid if region is None else self.grid[region]
        view[mask & (view!=0) if paint else mask] = PAL.index[ink]
        return self

    def region(self,lo,hi):
        a = np.maximum(np.floor(lo).astype(int)-BASE,0)
        b = np.minimum(np.ceil(hi).astype(int)-BASE,self.grid.shape)
        if np.any(a>=b):
            raise ValueError((self.name,lo,hi))
        s = tuple(slice(i,j) for i,j in zip(a,b))
        return s, [np.arange(i,j).reshape(sh)+k+.5 for i,j,k,sh in
                   zip(a,b,BASE,[(-1,1,1),(1,-1,1),(1,1,-1)])]

    def orb(self, c, at, r, power=2, paint=False):
        a, r = np.array(at), np.broadcast_to(r,(3,))
        s, q = self.region(a-r,a+r)
        return self.mark(c,sum(abs((v-x)/d)**power for v,x,d in zip(q,a,r))<=1,s,paint)

    def line(self,c,a,b,r,taper=None,paint=False):
        a,b = np.array(a),np.array(b)
        end = r if taper is None else taper
        span = max(r,end)
        s,q = self.region(np.minimum(a,b)-span,np.maximum(a,b)+span)
        d = b-a
        t = np.clip(sum((x-o)*k for x,o,k in zip(q,a,d))/max(d@d,1.e-8),0,1)
        mask = sum((x-o-k*t)**2 for x,o,k in zip(q,a,d)) <= (r+(end-r)*t)**2
        return self.mark(c,mask,s,paint)

    def path(self,c,points,r):
        widths = np.broadcast_to(r,(len(points),))
        for i in range(len(points)-1):
            self.line(c,points[i],points[i+1],widths[i],widths[i+1])
        return self

    def ring(self,c,at,r,width,axis=2):
        a = np.array(at)
        s,q = self.region(a-r-width,a+r+width)
        x,y,z = [q[j]-a[j] for j in ((axis+1)%3,(axis+2)%3,axis)]
        return self.mark(c,(np.hypot(x,y)-r)**2+z*z<=width**2,s)

    def cross(self,c,at,r,w):
        for axis in [0,1]:
            d = np.eye(3)[axis]*(r-w)
            self.line(c,at-d,at+d,w)
        return self

    def part(self, joints):
        pts = np.argwhere(self.grid)
        lo,hi = pts.min(0),pts.max(0)+1
        grid = self.grid[tuple(slice(a,b) for a,b in zip(lo,hi))].copy()
        return Part(self.name,grid,self.pivot-lo-BASE,self.parent,
                    self.pivot-joints.get(self.parent,0),self.hidden)


def save(name, parts, comment="", actions=None):
    joints = {p.name:p.pivot for p in parts}
    assert len(joints)==len(parts)
    model = Model(name,[f.part(joints) for f in parts],comment)
    save_model(model,PAL,str(Path(ASSETS)/(name+".txt")))
    if actions:
        path = Path(ASSETS)/"anim"/(name+".txt")
        path.write_text("\n\n".join(actions)+"\n",encoding="utf-8",newline="\n")


def tr(pos=None,rot=None,scale=None):
    fields = []
    for channel,values in [("pos",pos),("rot",rot),("scale",scale)]:
        if values is not None:
            fields.extend([channel,*map(number,np.atleast_1d(values))])
    return " ".join(fields)


def clip(name,length,keys,loop=False,release=None,stride=None):
    out = ["clip "+name,"length "+str(length)]
    if loop:
        out.append("loop")
    if release is not None:
        out.append("event release "+str(release))
    if stride:
        out.append("stride "+str(stride))
    for t,pose,*ease in sorted(keys,key=lambda item:item[0]):
        out.append("key "+str(t)+(" "+ease[0] if ease else ""))
        out.extend("  "+part+" "+value for part,value in pose.items())
    return "\n".join(out)
