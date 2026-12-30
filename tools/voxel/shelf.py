"""Small and large sizes of each transparent icon, grouped for visual inspection."""
from math import ceil
from pathlib import Path
import sys

from PIL import Image, ImageDraw, ImageOps
from atlas import stamp
from journey import icon
from check_expedition import icons

sys.path.insert(0,str(Path(__file__).resolve().parent/"sculpt"))


def sheet(groups,cols=8):
    paths=[]
    for group,names in groups.items():
        assert icons(group,names)==len(names)
        paths.extend((group,n) for n in names)
    size=(190*cols,193*ceil(len(paths)/cols))
    im=Image.new("RGB",size,"#0D182A")
    d=ImageDraw.Draw(im)
    for i,(key,n) in enumerate(paths):
        x=i%cols*190+95
        y=i//cols*193+3
        d.rounded_rectangle((x-93,y,x+93,y+187),radius=22,fill="#1F334D")
        stamp(im,icon(key,n,130),x,y+67)
        stamp(im,icon(key,n,48),x-53,y+157)
        stamp(im,icon(key,n,32),x,y+157)
        thumb=icon(key,n,32)
        mono=ImageOps.grayscale(thumb).convert("RGBA")
        mono.putalpha(thumb.getchannel("A"))
        stamp(im,mono,x+51,y+157)
    print(len(paths),"icons in",len(groups),"families")
    return im


def regions():
    from relic_grove import RELICS as grove
    from relic_palace import RELICS as palace
    from relic_finds import RELICS as finds
    keys=[*grove,*palace,*finds]
    ordered=[n for family in ("jungle","temple","tower","orchard","suits")
             for n in keys if n.startswith(family+"_")]
    return sheet({"relic":[*ordered,*finds]})


if __name__=="__main__":
    import argparse
    p=argparse.ArgumentParser()
    p.add_argument("-o",required=True)
    args=p.parse_args()
    regions().save(args.o,quality=97)
