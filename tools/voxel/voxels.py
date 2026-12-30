"""Reads and writes the text models, and works out where every part goes in a pose.

The formats are described in assets/voxel/README.md. Nothing here draws.
"""
import math
import os
import re

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.normpath(os.path.join(HERE, "..", "..", "assets", "voxel"))


def lines_of(path):
    with open(path, encoding="utf-8") as f:
        for number, line in enumerate(f, 1):
            line = line.rstrip("\r\n")
            if line.strip() and not line.startswith("#"):
                yield number, line


class Palette:
    def __init__(self, path=None):
        self.chars, self.names, self.rgb, self.glow = ["."], ["empty"], [(0, 0, 0)], [0.0]
        for number, line in lines_of(path or os.path.join(ASSETS, "palette.txt")):
            word = line.split()
            code = word[2].lstrip("#")
            self.chars.append(word[0])
            self.names.append(word[1])
            self.rgb.append(tuple(int(code[i:i + 2], 16) for i in (0, 2, 4)))
            self.glow.append(float(word[3]) if len(word) > 3 else 0.0)
        self.index = {c: i for i, c in enumerate(self.chars)}
        if len(self.index) != len(self.chars):
            raise ValueError("a palette character is used twice")

    def __len__(self):
        return len(self.chars) - 1


class Part:
    """One rigid piece. grid[x, y, z] holds palette numbers, 0 is empty."""

    def __init__(self, name, grid, pivot, parent=None, joint=(0, 0, 0), hidden=False):
        self.name, self.grid, self.parent, self.hidden = name, grid, parent, hidden
        self.pivot = tuple(float(v) for v in pivot)
        self.joint = tuple(float(v) for v in joint)


class Model:
    def __init__(self, name, parts=(), note=""):
        self.name, self.note = name, note
        self.parts = {p.name: p for p in parts}

    def count(self):
        return int(sum((p.grid > 0).sum() for p in self.parts.values()))


def number(v):
    return ("%.2f" % v).rstrip("0").rstrip(".") if v % 1 else str(int(v))


def save_model(model, palette, path):
    out = ["# " + t if t else "#" for t in model.note.strip().splitlines()]
    out.append("model " + model.name)
    for p in model.parts.values():
        sx, sy, sz = p.grid.shape
        out += ["", "part " + p.name]
        if p.parent:
            out.append("parent " + p.parent)
        if p.hidden:
            out.append("hidden")
        out.append("joint " + " ".join(map(number, p.joint)))
        out.append("pivot " + " ".join(map(number, p.pivot)))
        out.append("size %d %d %d" % (sx, sy, sz))
        y = 0
        while y < sy:
            top = y
            while top + 1 < sy and np.array_equal(p.grid[:, top + 1], p.grid[:, y]):
                top += 1
            if p.grid[:, y].any():
                out.append("layer %d" % y if top == y else "layer %d-%d" % (y, top))
                for z in range(sz):
                    out.append("".join(palette.chars[i] for i in p.grid[:, y, z]))
            y = top + 1
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")


def load_model(name, palette, folder=ASSETS):
    path = name if name.endswith(".txt") else os.path.join(folder, name + ".txt")
    model, part, rows, span = Model(""), None, None, None
    number = 0

    def fail(number, why):
        raise ValueError("%s:%d: %s" % (os.path.basename(path), number, why))

    for number, line in lines_of(path):
        if rows is not None and rows < part.grid.shape[2]:
            if len(line) != part.grid.shape[0]:
                fail(number, "this row should have %d characters" % part.grid.shape[0])
            for x, c in enumerate(line):
                if c not in palette.index:
                    fail(number, "'%s' is not in the palette" % c)
                part.grid[x, span[0]:span[1] + 1, rows] = palette.index[c]
            rows += 1
            continue
        word = line.split()
        if word[0] == "model":
            model.name = word[1]
        elif word[0] == "part":
            if word[1] in model.parts:
                fail(number, "duplicate part name")
            if part is not None and part.grid is None:
                fail(number, "missing part size")
            part, rows = Part(word[1], None, (0, 0, 0)), None
            model.parts[part.name] = part
        elif part is None:
            fail(number, "expected a part")
        elif word[0] == "parent":
            part.parent = word[1]
        elif word[0] == "hidden":
            part.hidden = True
        elif word[0] in ("joint", "pivot"):
            setattr(part, word[0], tuple(map(float, word[1:4])))
        elif word[0] == "size":
            dims = tuple(map(int, word[1:]))
            if part.grid is not None or len(dims)!=3 or min(dims)<=0:
                fail(number, "expected one size with three positive dimensions")
            part.grid = np.zeros(dims, np.uint8)
        elif word[0] == "layer":
            if part.grid is None or len(word)!=2 or not re.fullmatch(r"[0-9]+(?:-[0-9]+)?",word[1]):
                fail(number, "expected a layer index or range after size")
            ends = [int(v) for v in word[1].split("-")]
            if not 0<=ends[0]<=ends[-1]<part.grid.shape[1]:
                fail(number, "layer range outside the part")
            span, rows = (ends[0], ends[-1]), 0
        else:
            fail(number, "unknown word '%s'" % word[0])
    if not model.name or part is None or part.grid is None:
        fail(number, "incomplete model")
    if rows is not None and rows<part.grid.shape[2]:
        fail(number, "incomplete layer at end of file")
    known = set()
    for item in model.parts:
        path_names = set()
        while item and item not in known:
            if item not in model.parts or item in path_names:
                fail(number, "missing or cyclic parent at "+item)
            path_names.add(item)
            item = model.parts[item].parent
        known.update(path_names)
    return model


# ---------------------------------------------------------------- motion

CHANNELS = {"rot": 0.0, "pos": 0.0, "scale": 1.0}


class Clip:
    def __init__(self, name):
        self.name, self.length, self.loop, self.over = name, 1.0, False, False
        self.tracks = {}  # (part, channel) -> [(tick, (x, y, z), ease)]
        self.notes = {}

    def sample(self, tick):
        if self.loop:
            tick = tick % self.length
        else:
            tick = min(max(tick, 0.0), self.length)
        out = {}
        for (part, channel), keys in self.tracks.items():
            out.setdefault(part, {})[channel] = self._at(keys, tick)
        return out

    def _at(self, keys, tick):
        after = next((i for i, k in enumerate(keys) if k[0] > tick), None)
        if after is None:
            if not self.loop:
                return keys[-1][1]
            a, b, span = keys[-1], keys[0], self.length - keys[-1][0] + keys[0][0]
        elif after == 0:
            if not self.loop:
                return keys[0][1]
            a, b = keys[-1], keys[0]
            span = self.length - a[0] + b[0]
            tick += self.length
        else:
            a, b = keys[after - 1], keys[after]
            span = b[0] - a[0]
        t = (tick - a[0]) / span if span else 1.0
        ease = b[2]
        if ease == "smooth":
            t = t * t * (3 - 2 * t)
        elif ease == "in":
            t = t * t
        elif ease == "out":
            t = 1 - (1 - t) ** 2
        elif ease == "step":
            t = 0.0
        return tuple(p + (q - p) * t for p, q in zip(a[1], b[1]))


def load_clips(name, folder=None):
    path = os.path.join(folder or os.path.join(ASSETS, "anim"), name + ".txt")
    clips, clip, tick, ease = {}, None, 0.0, "smooth"
    for number_, line in lines_of(path):
        word = line.split("#")[0].split()
        if not word:
            continue
        head = word[0]
        if head == "clip":
            clip = clips[word[1]] = Clip(word[1])
        elif head == "length":
            clip.length = float(word[1])
        elif head == "loop":
            clip.loop = True
        elif head == "over":
            clip.over = True
        elif head == "same":  # start from a copy of an earlier clip
            for k, v in clips[word[1]].tracks.items():
                clip.tracks[k] = list(v)
        elif head in ("stride", "event", "note"):
            clip.notes.setdefault(head, []).append(word[1:])
        elif head == "key":
            tick, ease = float(word[1]), word[2] if len(word) > 2 else "smooth"
        else:
            i = 1
            while i < len(word):
                channel = word[i]
                if channel not in CHANNELS:
                    raise ValueError("%s:%d: unknown channel '%s'" % (name, number_, channel))
                j = i + 1
                while j < len(word) and re.match(r"^[-+.\d]", word[j]):
                    j += 1
                v = [float(x) for x in word[i + 1:j]]
                if channel == "scale" and len(v) == 1:
                    v = v * 3
                if len(v) != 3:
                    raise ValueError("%s:%d: three numbers wanted" % (name, number_))
                keys = clip.tracks.setdefault((head, channel), [])
                keys[:] = [k for k in keys if k[0] != tick] + [(tick, tuple(v), ease)]
                keys.sort(key=lambda k: k[0])
                i = j
    return clips


def rotation(x, y, z):
    """Degrees. First roll about z, then pitch about x, then yaw about y."""
    x, y, z = (math.radians(v) for v in (x, y, z))
    cx, sx, cy, sy, cz, sz = math.cos(x), math.sin(x), math.cos(y), math.sin(y), math.cos(z), math.sin(z)
    rx = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    rz = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return ry @ rx @ rz


def place(m, t):
    out = np.eye(4)
    out[:3, :3], out[:3, 3] = m, t
    return out


def merge(base, over):
    """The overlay's parts replace the same parts of the base."""
    out = dict(base)
    out.update(over)
    return out


def mix(a, b, share, hidden=()):
    """From pose a (share 0) to pose b (share 1); used for the few ticks between two clips.
    Hidden parts are not mixed, they come from b as they are."""
    out = {}
    for part in set(a) | set(b):
        if part in hidden:
            if part in b:
                out[part] = b[part]
            continue
        out[part] = {}
        for channel, rest in CHANNELS.items():
            p, q = a.get(part, {}).get(channel), b.get(part, {}).get(channel)
            if p is None and q is None:
                continue
            p, q = p or (rest,) * 3, q or (rest,) * 3
            if channel == "rot":  # whole turns do not count
                p = tuple(v + 360 * round((w - v) / 360) for v, w in zip(p, q))
            out[part][channel] = tuple(v + (w - v) * share for v, w in zip(p, q))
    return out


def assemble(model, pose=None, root=None):
    """Matrices from each part's own grid to the world, in voxels."""
    pose, root, done = pose or {}, np.eye(4) if root is None else root, {}

    def joint_of(name):
        if name in done:
            return done[name]
        part, move = model.parts[name], pose.get(name, {})
        parent = joint_of(part.parent) if part.parent else root_moved
        at = np.add(part.joint, move.get("pos", (0, 0, 0)))
        done[name] = parent @ place(rotation(*move.get("rot", (0, 0, 0))) @ np.diag(move.get("scale", (1, 1, 1))), at)
        return done[name]

    move = pose.get("root", {})
    root_moved = root @ place(
        rotation(*move.get("rot", (0, 0, 0))) @ np.diag(move.get("scale", (1, 1, 1))), move.get("pos", (0, 0, 0)))
    out = []
    for name, part in model.parts.items():
        if part.hidden and "scale" not in pose.get(name, {}):
            continue
        out.append((part, joint_of(name) @ place(np.eye(3), np.negative(part.pivot))))
    return out
