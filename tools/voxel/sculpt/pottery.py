"""Turn-order portraits of the eight kiln actors in their idle poses."""
from emblems import OUT, render_icon
from preview import actor


# Frame, yaw and camera elevation. Keep the lamps unlit in the turn order.
SHOTS = {
    "wick_cat": (25, 8, 7),
    "wick_heron": (54, -12, 6),
    "wick_toad": (16, -14, 9),
    "glaze_jar": (42, 6, 17),
    "bisque_elephant": (16, -15, 5),
    "spoon_finch": (13, 23, 7),
    "bellows_badger": (14, 12, 7),
    "kiln_maw": (17, -7, 6),
}
KILN = tuple(SHOTS)


def build(folder=OUT):
    target = folder / "portrait"
    target.mkdir(parents=True, exist_ok=True)
    for name, (tick, yaw, pitch) in SHOTS.items():
        scene = actor(name, tick=tick, turn=yaw)
        render_icon(scene, pitch).save(target / (name + ".png"))


if __name__ == "__main__":
    build()
