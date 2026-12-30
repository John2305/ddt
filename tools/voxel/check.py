"""Offline asset validation. Run from anywhere after changing a model or its motions."""
from pathlib import Path
import numpy as np

from voxels import ASSETS, Palette, assemble, load_clips, load_model, place, rotation

ROOT = Path(ASSETS)
PLAYERS = {"post":52,"tide":-52,"star":-52}
MOVES = set("idle walk aim charge shoot item hurt fall land fly ghost frozen caged cheer down".split())
BOSSES = set("captain old_tree elder younger drake medusa mirror glob clock heart crown roller".split())
BOSSES.add("eclipse")
BOSSES.add("fog_whale")
BOSSES.update(rank+"_"+suit for rank in ("jack","queen","king")
              for suit in ("spade","heart","diamond","club"))
BOSSES.update(("joker_color","joker_plain"))
SMALL = set(("crawler pitcher spark mudling slinger beetle bat snake hob mimic nymph leprechaun "
             "orc flytrap glob_mid glob_small chanter warden fruit_down fruit_up flag_false door").split())
SMALL.update("exp_bat exp_snake exp_t exp_d exp_z".split())
SMALL.update("suit_spade suit_heart suit_diamond suit_club club_leaf".split())
SMALL.update(("trench_builder","trench_worm","iron_hog"))
SMALL.update("tide_pan balloon_ray brass_crab bell_shell baton whistler harbor_lamp ink_puff".split())


def check_feet(model, walk):
    stride = float(walk.notes["stride"][0][0])
    yaw = PLAYERS[model.name]
    drift = 0
    for leg, start in (("leg_l",0),("leg_r",0),("arm_l",12),("arm_r",12)):
        samples = []
        for t in np.linspace(start,start+12,49):
            root = place(rotation(0,yaw,0), (np.sign(yaw)*stride*t/walk.length,0,0))
            m = next(m for p,m in assemble(model,walk.sample(t),root) if p.name==leg)
            samples.append(m[:3,3])
        drift = max(drift,np.max(np.ptp(samples, axis=0)))
    assert drift < .02, (model.name, drift)
    print("  planted forearm and boot range %.4f" % drift)


def faces(grid):
    mask = np.pad(grid!=0, 1)
    return sum(np.count_nonzero(np.diff(mask,axis=i)) for i in range(3))


def validate():
    palette = Palette()
    assert len(palette)<=96
    assert all(len(c)==1 and c!="#" for c in palette.chars)
    assets = {f.stem for f in ROOT.glob("*.txt")} - {"palette"}
    motions = {f.stem for f in (ROOT/"anim").glob("*.txt")}
    assert motions <= assets and PLAYERS.keys() <= motions
    total = samples = 0
    for name in sorted(assets):
        model = load_model(name,palette)
        assert name==model.name and model.count()
        assert len(model.parts)==sum(row.startswith("part ") for row in (ROOT/(name+".txt")).read_text().splitlines())
        count = sum(faces(p.grid) for p in model.parts.values())
        assert all(p.parent in model.parts or p.parent is None for p in model.parts.values())
        clips = load_clips(name) if name in motions else {}
        if name in BOSSES | SMALL:
            assert count <= (25000 if name in BOSSES else 8000), (name,count)
            assert {"idle","hurt","down"} <= clips.keys(), name
        if name in BOSSES:
            assert {"spawn","rage"} <= clips.keys(), name
        if name in PLAYERS:
            assert MOVES <= clips.keys()
            assert clips["aim"].length==90 and clips["shoot"].notes["event"]==[["release","0"]]
            check_feet(model,clips["walk"])
        for clip in clips.values():
            assert 0<clip.length<=1800 and clip.tracks
            for (part,_),keys in clip.tracks.items():
                assert part in model.parts or part=="root", (name,part)
                assert 0<=keys[0][0]<=keys[-1][0]<=clip.length, (name,clip.name,part)
                assert all(e in {"in","out","step","linear","smooth"} for _,_,e in keys)
            for t in range(int(clip.length)+1):
                pose = assemble(model,clip.sample(t))
                assert all(np.isfinite(m).all() for _,m in pose)
                samples += 1
        total += len(clips)
        print(f"{name:18} {len(model.parts):3} parts {count:6} faces {len(clips):2} clips")
    print(f"{len(assets)} models, {total} clips, {samples} samples, {len(palette)} colours")


if __name__=="__main__":
    validate()
