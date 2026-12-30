"""Integrity checks for the expedition chart, its fittings and interface artwork."""
import ast
from itertools import combinations
from pathlib import Path
import re
import sys

from PIL import Image
import numpy as np

from preview import actor, model, clips, PAL, fitted
from stage import theme, rgb, THEMES
from check import faces

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE/"sculpt"))
from insignia import PIGMENT
from relic_tools import RELICS as TOOLS
from relic_post import RELICS as POST


def icons(group,keys):
    values=set()
    for name in keys:
        path=THEMES.parent/"icons"/group/(name+".png")
        im=Image.open(path)
        assert im.size==(256,256) and im.mode=="RGBA",path
        assert im.getchannel("A").getextrema()==(0,255),path
        x,y,u,v=im.getbbox()
        assert min(x,y,256-u,256-v)>=8,path
        assert max(u-x,v-y)>=205,path
        values.add(im.tobytes())
    assert len(values)==len(keys),group
    return len(values)


def layers():
    config=theme("expedition")
    colors=config["schools"]
    assert list(colors)==list(PIGMENT)
    assert len(POST)==len(TOOLS)==16 and not set(POST)&set(TOOLS)
    count=icons("school",colors)+icons("relic",{**POST,**TOOLS})+icons("route",config["route"]["stations"])
    for tag,size in [("background",(1600,720)),("cover",(1200,675))]:
        picture=Image.open(THEMES/config["route"][tag])
        assert picture.mode=="RGB" and picture.size==size
    depths=config["depth"]
    assert list(map(len,depths.values()))==[5]*5
    assert all(a<b for a,b in zip(depths["threshold"],depths["threshold"][1:]))
    for n in ["exp_compass",*depths["embedded"]]:
        assert model(n).count()>0,n
    for name,id_ in PIGMENT.items():
        assert tuple(PAL.rgb[PAL.index[id_]])==rgb(colors[name])
        for prefix,d in [("trim_",48),("badge_",96)]:
            n=prefix+name
            assert sum(faces(p.grid) for p in model(n).parts.values())<1500,n
            motion=clips(n)["idle"]
            assert motion.loop and motion.length==d
            for (part,_),keys in motion.tracks.items():
                assert part=="root" or part in model(n).parts
                assert 0<=keys[0][0]<=keys[-1][0]<=d
            for t in range(d):
                sc=actor(n,"idle",t)
                assert sc and all(np.isfinite(m).all() and np.linalg.det(m[:3,:3])>0 for _,m,_ in sc)
    sets=list(combinations(colors,4))
    out=set()
    for keys in sets:
        scene=actor("shot_normal")
        for name in keys:
            scene+=actor("trim_"+name)
        sprite=fitted(scene,104,72,ss=1)
        assert sprite.getbbox(),keys
        out.add(sprite.tobytes())
    assert len(out)==len(sets)==35
    print(count,"icons,",len(sets),"distinct loadouts, seven colour matches, 14 loops and five strata")


def docs():
    for script in HERE.rglob("*.py"):
        ast.parse(script.read_text(encoding="utf-8-sig"))
    for folder in (HERE,THEMES,THEMES.parent/"voxel",THEMES.parent/"icons"):
        for link in re.findall(r"\]\(([^)]+)\)",(folder/"README.md").read_text(encoding="utf-8")):
            assert (folder/link).exists(),(folder,link)
    print("Local links and Python sources OK")


def release(name,move,tick):
    assert clips(name)[move].notes["event"]==[["release",str(tick)]],(name,move,tick)


def vault():
    from underworld import entries, GLYPHS, MOVES
    keys=entries()
    assert sum(icons(k,v) for k,v in keys.items())==45
    assert model("vault_rail").count()>0
    assert Image.open(THEMES/"covers"/"exp_letters.png").size==(1200,675)
    for name,tick in zip(GLYPHS,[21,17,24,26,28]):
        assert {"idle","walk","hurt","down"} <= clips(name).keys()
        release(name,MOVES[name],tick)
    for move,tick in [("cage_lock",12),("cage_shift",18),("cage_swing",40),
                      ("cage_open",32),("cage_drop",32),("down",24)]:
        release("eclipse",move,tick)
    for name,move,tick in [("shot_flare","burst",6),("amulet","drop",24),
                           ("amulet","lift",19),("exit_stair","open",30)]:
        release(name,move,tick)
    for name in [*GLYPHS,"eclipse","shot_flare","amulet","exit_stair"]:
        for key,motion in clips(name).items():
            if motion.loop:
                start=actor(name,key,0)
                end=actor(name,key,motion.length)
                assert len(start)==len(end)
                assert all(np.allclose(a[1],b[1],atol=1.e-5) for a,b in zip(start,end)),(name,key)
    print("Vault models, 45 icons, release cues and loop boundaries OK")


def relics():
    from relic_grove import RELICS as grove
    from relic_palace import RELICS as palace
    from relic_finds import RELICS as finds
    from relic_vault import RELICS as vault_items
    keys=[*grove,*palace,*vault_items]
    assert len(keys)==48
    for place in ("jungle","temple","letters","tower","orchard","suits"):
        assert sum(n.startswith(place+"_") for n in keys)==8,place
    assert set(finds)=={"gather_ring","cracked_drum","ballast"}
    all_keys=[*TOOLS,*POST,*keys,*finds]
    assert icons("relic",all_keys)==83
    print("35 common and 48 regional relics OK")


if __name__=="__main__":
    layers()
    vault()
    relics()
    docs()
