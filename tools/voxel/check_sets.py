"""Verify the published encounter art and its action/state conventions."""
import numpy as np
from PIL import Image

from check_expedition import release, cycles, icons, theme, clips, THEMES
from landings import HARBOR
import sonar


def complete(name,actors,moves,groups,count):
    cfg=theme(name)
    assert cfg["world"]==name and len(cfg["layers"])>=4
    assert Image.open(THEMES/"covers"/(name+".png")).size==(1200,675)
    assert icons("portrait",actors)+sum(icons(k,v) for k,v in groups.items())==count
    cycles(actors)
    for n in actors:
        assert {"idle","down","hurt"}<=clips(n).keys()
    for n,m,tick in moves:
        release(n,m,tick)
    assert set(groups["intent"])=={n+"_"+m for n,m,t in moves}
    print(name,len(actors),"actors",sum(len(clips(n)) for n in actors),"clips",count,"icons")


def visible(pose,n):
    return int(np.all(np.asarray(pose[n]["scale"])>.5))


def harbor():
    moves=[("balloon_ray","bubble_arc",32),("brass_crab","clamp_spray",28),
           ("baton","downbeat",31),("whistler","whistle",28),
           ("fog_whale","mist_breath",36),("fog_whale","tail_wave",39),
           ("ink_puff","ink_splash",23)]
    complete("harbor",HARBOR,moves,sonar.groups(),24)
    from underworld import MARKS
    assert set(MARKS).isdisjoint(sonar.STATUS)
    release("tide_pan","load",15)
    release("bell_shell","ring",19)
    for c in ("fade","ignite"):
        release("harbor_lamp",c,14)
    for k in range(5):
        p=clips("tide_pan")["ballast"].sample(k)
        assert sum(visible(p,"weight_"+str(i)) for i in range(1,5))==k
    for k in range(1,4):
        p=clips("bell_shell")["pitch"].sample(k)
        assert sum(visible(p,n) for n in ("peg_l","peg","peg_r"))==k


def kiln():
    from pottery import KILN
    import sparks
    moves=[("wick_cat","oil_drop",34),("wick_heron","tile_beak",37),
           ("wick_toad","wick_pop",36),("glaze_jar","glaze_spout",24),
           ("bisque_elephant","clay_ball",33),("bisque_elephant","potter_stamp",40),
           ("spoon_finch","tea_seed",25),("bellows_badger","coal_puff",32),
           ("kiln_maw","kiln_coal",36),("kiln_maw","kiln_draft",38)]
    complete("kiln",KILN,moves,sparks.groups(),24)
    for name in ("wick_cat","wick_heron","wick_toad"):
        assert visible(clips(name)["wick"].sample(0),"wick_line")
    for heat in ("soft","hard"):
        flames=("pilot","blaze_l","blaze_mid","blaze_r")
        pose=clips("kiln_maw")[heat].sample(0)
        assert [visible(pose,key) for key in flames]==[heat=="soft"]+[heat=="hard"]*3


if __name__=="__main__":
    harbor()
    kiln()
