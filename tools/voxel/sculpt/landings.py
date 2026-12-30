"""Portrait lighting and turntable angles for the harbor cast."""
from preview import actor
from emblems import OUT, render_icon

HARBOR = "tide_pan balloon_ray brass_crab bell_shell baton whistler harbor_lamp fog_whale ink_puff".split()


def portrait(name):
    scene = {
        "tide_pan": ("ballast", 3, 10),
        "brass_crab": ("idle", 33, -9),
        "balloon_ray": ("idle", 42, 15),
        "bell_shell": ("ring", 17, 10),
        "baton": ("idle", 19, -5),
        "whistler": ("idle", 9, 24),
        "harbor_lamp": ("lit", 18, 12),
        "fog_whale": ("idle", 21, -26),
        "ink_puff": ("idle", 40, 22),
    }
    action, tick, yaw = scene[name]
    return render_icon(actor(name, action, tick, turn=yaw))


def build(names, out=OUT):
    folder = out/"portrait"
    folder.mkdir(parents=True, exist_ok=True)
    for name in names:
        portrait(name).save(folder/(name+".png"))


if __name__ == "__main__":
    build(HARBOR)
