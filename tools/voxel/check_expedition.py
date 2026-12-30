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


def cycles(names):
    """A complete rotation at the seam leaves the same orientation."""
    for n in names:
        for c in clips(n).values():
            if not c.loop:
                continue
            for (part,key),track in c.tracks.items():
                diff=np.array(track[-1][1])-track[0][1]
                if key=="rot":
                    diff=(diff+180)%360-180
                assert np.allclose(diff,0,atol=1.e-5),(n,c.name,part,key)


def trenches():
    from crossing import MOVES, TRACKS, FINDS, groups
    from odds import KEYS as initial
    from perils import KEYS as extra
    registry=groups()
    registry["status"]+=FINDS
    registry["curse"]=initial+extra
    assert len(set(registry["curse"]))==23 and "scarce" not in registry["curse"]
    assert sum(icons(k,v) for k,v in registry.items())==50
    info=theme("expedition")
    config=info["trench"]
    assert config["tracks"]==TRACKS and config["finds"]==FINDS
    assert [i//.25 for i in info["depth"]["threshold"]]==config["band"]
    for n in [*FINDS,"trench_pebble"]:
        assert 0<sum(faces(p.grid) for p in model(n).parts.values())<5000,n
    for n,ts in zip(MOVES,[(44,33),(32,18,12,29),(10,20,34)],strict=True):
        for m,t in zip(MOVES[n],ts,strict=True):
            release(n,m,t)
    for n in ["worm_mound","bridge_board"]:
        release(n,"down",6)
    assert all("board_"+str(i) in model("trench_builder").parts for i in range(1,4))
    c=clips("iron_hog")["hog_plate"]
    for hits in range(5):
        pose=c.sample(10*hits)
        for i in range(4):
            lock="lock_"+str(i+1)
            assert model("iron_hog").parts[lock].hidden
            assert np.all(np.asarray(pose[lock]["scale"])>0)==(i<hits)
    cycles([*MOVES,"bridge_board","worm_mound"])
    print("50 trench and penalty icons, bands, release cues, armour steps and loops OK")


def suits():
    from table_signs import MOVES, TWINS, ROYALS, SUITS, RULES, entries
    from tabletop import rank
    assert sum(icons(k,v) for k,v in entries().items())==102
    cfg=theme("suits")["table"]
    assert cfg["lanes"]==list(SUITS)
    assert set(cfg["rule_face"].values())==set(RULES)
    keys=[rank(s,i) for s in SUITS for i in range(1,14)]+TWINS+["back"]
    designs=set()
    for n in keys:
        im=Image.open(THEMES/cfg["faces"]/(n+".png"))
        assert im.size==(192,288) and im.mode=="RGBA",n
        assert im.getpixel((0,0))[3]==0 and im.getpixel((96,144))[3]==255,n
        designs.add(im.tobytes())
    assert len(designs)==55
    assert Image.open(THEMES/cfg["cover"]).size==(1200,675)
    assert Image.open(THEMES/cfg["route"]).size==(1600,960)
    for s in SUITS:
        n="suit_"+s
        assert model("card_palace_"+s).count()
        for name in ["pip_"+str(i) for i in range(1,11)]+["pip_ace"]:
            assert model(n).parts[name].hidden==(name=="pip_ace")
            assert not any((name,"scale") in c.tracks for c in clips(n).values())
    ticks=dict(spade_thrust=20,spade_fill=26,spade_burrow=24,heart_mend=26,
               heart_toss=21,diamond_dash=20,diamond_glint=13,leaf_spin=18,
               jack_guard=23,jack_lunge=22,queen_deal=32,queen_fan=26,
               king_order=33,king_strike=29,court_flip=23,joker_rule=31,
               joker_juggle=28,joker_swap=24,joker_wild=27,joker_last=26)
    for n,attacks in MOVES.items():
        for move in attacks:
            if move=="club_swing":
                assert clips(n)[move].notes["event"]==[["release",str(t)] for t in (16,26,36)]
            else:
                release(n,move,ticks[move])
        assert {"idle","walk","hurt","down"}<=clips(n).keys()
        if n in ROYALS:
            assert clips(n)["court_flip"].sample(46)["card"]["rot"][-1]==180
    cycles([*MOVES,"card_pip"])
    a,b=(model(n) for n in TWINS)
    assert list(a.parts)==list(b.parts)
    for key,p in b.parts.items():
        assert np.array_equal(p.grid>0,a.parts[key].grid>0),key
        if key!="last":
            assert all(len(set(PAL.rgb[v]))==1 for v in np.unique(p.grid))
    assert (THEMES.parent/"voxel"/"anim"/"joker_color.txt").read_bytes()==(
        THEMES.parent/"voxel"/"anim"/"joker_plain.txt").read_bytes()
    print("54 cards and back, 102 icons, four suits, paired materials, cues and loops OK")


if __name__=="__main__":
    layers()
    vault()
    relics()
    suits()
    trenches()
    docs()
