"""Verify transparent icons and compare each design with its 48 pixel version."""
import argparse
from pathlib import Path
from PIL import Image, ImageDraw
from preview import ASSETS, font

ICONS = Path(ASSETS).parent / "icons"


def catalogue(groups, path, captions):
    files = [p for group in groups for p in sorted((ICONS/group).glob("*.png"))]
    width, height, cols = 204, 148 if captions else 126, 8
    rows = (len(files)+cols-1)//cols
    im=Image.new("RGB",(cols*width,rows*height),"#14232E")
    d=ImageDraw.Draw(im)
    for i,src in enumerate(files):
        icon=Image.open(src)
        assert icon.mode=="RGBA" and icon.size==(256,256),src
        a=icon.getchannel("A")
        assert a.getextrema()==(0,255) and a.getbbox(),src
        x,y=i%cols*width,i//cols*height
        d.rectangle((x+1,y+1,x+width-2,y+height-2),fill="#30434E" if i%2 else "#283C46")
        for off,side in [(6,112),(138,48)]:
            thumb=icon.resize((side,side),Image.Resampling.LANCZOS)
            im.paste(thumb,(x+off,y+62-side//2),thumb)
        if captions:
            d.text((x+width//2,y+119),src.stem,font=font(14),fill="#D5DFD5",anchor="ma")
    im.save(path)
    print(len(files), "icons", path)


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("groups",nargs="+")
    p.add_argument("-o",required=True)
    p.add_argument("--blind",action="store_true")
    args=p.parse_args()
    catalogue(args.groups,args.o,not args.blind)
