"""Print the expedition deck from the same models as the table encounters."""
import argparse
from functools import lru_cache
from math import cos, pi, sin
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter
from preview import ASSETS, FONT, PAL, actor, clips, fitted, font, model
from voxels import assemble


WIDTH, HEIGHT, SS = 192, 288, 4
CANVAS = (WIDTH * SS, HEIGHT * SS)
SUITS = {
    # Ink, velvet, raised index on the court model.
    "spade":   ("#202E55", "#344B78", "j"),
    "heart":   ("#B42E52", "#8D2949", "M"),
    "diamond": ("#C34D16", "#A23F1F", "b"),
    "club":    ("#10624E", "#135548", "o"),
}
COURT = {"J": "jack", "Q": "queen", "K": "king"}
RANKS = ("A", *map(str, range(2, 11)), *COURT)
PAPER = "#FFFAED"
GILT = "#C79858"
LIGHT = "#FFF1B9"


def xy(x, y):
    return round(SS*x), round(SS*y)


def path(points):
    return [xy(x, y) for x, y in points]


def line(d, points, ink, w=1):
    d.line(path(points), ink, width=max(1, round(SS*w)), joint="curve")


def oval(d, x, y, rx, ry, fill=None, ink=None, w=1):
    d.ellipse([xy(x-rx, y-ry), xy(x+rx, y+ry)], fill, ink, width=max(1, round(SS*w)))


def star(d, x, y, r, ink, n=4, ratio=.31):
    points = []
    for i in range(n*2):
        a = i*pi/n-pi/2
        b = r*(ratio if i%2 else 1)
        points.append(xy(x+cos(a)*b, y+sin(a)*b))
    d.polygon(points, ink)


def curve(start, *knots):
    out = [start]
    for a,b,c in knots:
        start = out[-1]
        for i in range(1, 25):
            t = i/24
            s = 1-t
            out.append(tuple(s**3*u+3*s*s*t*v+3*s*t*t*w+t**3*z
                             for u,v,w,z in zip(start,a,b,c)))
    return out


# Right halves, top down. The fan at the foot stays open at small sizes.
_STEM = ((.12,.58), (.21,.84), (.49,1))
_HALF = {
    "heart": curve((0,-.51), ((.31,-1.34),(1,-1.02),(1,-.42)),
                   ((1,.12),(.34,.60),(0,1))),
    "spade": curve((0,-1), ((.31,-.56),(1,-.19),(1,.22)),
                   ((1,.68),(.43,.78),(.16,.42)), _STEM),
    "diamond": [(0,-1),(.94,0),(0,1)],
    "club": curve((0,-1), ((.47,-1),(.61,-.43),(.30,-.19)),
                  ((.70,-.42),(1,-.09),(1,.24)),
                  ((1,.70),(.48,.88),(.16,.46)), _STEM),
}


def pip(d, suit, x, y, w, ink, flip=False):
    half = _HALF[suit]
    h = w * {"heart": .95, "spade": 1.08, "diamond": 1.14, "club": 1.04}[suit]
    if flip:
        h = -h
    points = [(u,v) for u,v in half]+[(-u,v) for u,v in reversed(half)]
    d.polygon([xy(x+u*w/2, y+v*h/2) for u,v in points], ink)


@lru_cache(None)
def rank_mask(rank):
    if not FONT.is_file():
        raise FileNotFoundError(FONT)
    face = font(50*SS)
    edge = 2*SS
    box = face.getbbox(rank, stroke_width=edge)
    mask = Image.new("L", (box[2]-box[0], box[3]-box[1]))
    ImageDraw.Draw(mask).text((-box[0],-box[1]), rank, 255, font=face,
                              stroke_width=edge, stroke_fill=255)
    width = {"10":38, "A":34, "J":28, "Q":34, "K":31}.get(rank, 30)
    return mask.crop(mask.getbbox()).resize(xy(width,38), Image.Resampling.LANCZOS)


def corners(card, suit, rank):
    layer = Image.new("RGBA", CANVAS)
    ink = SUITS[suit][0]
    mask = rank_mask(rank)
    center = 27 if rank == "10" else 28
    layer.paste(ink, (center*SS-mask.width//2, 13*SS), mask)
    pip(ImageDraw.Draw(layer), suit, 28, 71, 29, ink)
    card.alpha_composite(layer)
    card.alpha_composite(layer.transpose(Image.Transpose.ROTATE_180))


def stock():
    card = Image.new("RGBA", CANVAS)
    d = ImageDraw.Draw(card)
    for margin, fill in [(0,"#AC8259"),(1.5,"#FFECB7"),(3,PAPER)]:
        k = round(margin*SS)
        d.rounded_rectangle((k,k,CANVAS[0]-1-k,CANVAS[1]-1-k),
                            15*SS-k, fill)
    return card


def trim(card, ink):
    d = ImageDraw.Draw(card)
    for s in (1,-1):
        u, v = 96+67*s, 144-s*132
        line(d, [(96-42*s,v),(u,v),(u+15*s,v+15*s),(u+15*s,144+47*s)], "#D5B988", .9)
        line(d, [(u+5*s,v),(u+15*s,v),(u+15*s,v+10*s)], ink, 1.4)
        star(d, u+11*s, v+4*s, 2.5, GILT)
        star(d, 96,v,4,ink)


def ace(card, suit):
    d = ImageDraw.Draw(card)
    ink = SUITS[suit][0]
    for i in range(48):
        a = i*pi/24
        r = (1,1.06,1.12,1.06)[i%4]
        line(d, [(96+cos(a)*65,144+sin(a)*76),
                 (96+cos(a)*68*r,144+sin(a)*81*r)], "#D7B876", 1.25 if i%4 else 2)
    for r in (1, .95):
        oval(d,96,144,62*r,73*r,ink=GILT,w=1 if r<1 else 2)
    for s in (-1,1):
        star(d,96,144+100*s,12,GILT)
        star(d,96,144+100*s,6,LIGHT)
    pip(d, suit, 96, 144, 106, ink)


def number(card, suit, n):
    d = ImageDraw.Draw(card)
    if n<4:
        marks = [(96,y) for y in (66,222)]
        width = 59
    else:
        rows = (49,239) if n<6 else (49,144,239) if n<9 else (45,111,177,243)
        left = 67 if n<9 else 66
        marks = [(x,y) for y in rows for x in (left,192-left)]
        width = 39 if n<=6 else 36 if n<9 else 33
    if n in (3,5,9):
        marks.append((96,144))
    if n in (7,8,10):
        gap = (rows[0]+rows[1])*.5
        marks.append((96,gap))
        if n != 7:
            marks.append((96,288-gap))
    assert len(marks) == n
    for x,y in marks:
        pip(d, suit, x, y, width, SUITS[suit][0], flip=y>144)


def fit_art(scene, width, height, pitch=0):
    large = fitted(scene, width*SS, height*SS, pitch=pitch, ss=1)
    crop = large.crop(large.getbbox())
    scale = min(width*SS/crop.width, height*SS/crop.height)
    size = round(crop.width*scale), round(crop.height*scale)
    return crop.resize(size, Image.Resampling.LANCZOS)


def mount(card, art):
    x, y = (CANVAS[0]-art.width)//2, (CANVAS[1]-art.height)//2
    shade = Image.new("L", CANVAS)
    shade.paste(art.getchannel("A"), (x, y+2*SS))
    shade = shade.filter(ImageFilter.GaussianBlur(2.4*SS))
    card.paste("#572C23", (0,0), shade.point(lambda v: v//3))
    card.alpha_composite(art,(x,y))


def court(card, suit, rank):
    _, velvet, index = SUITS[suit]
    d = ImageDraw.Draw(card)
    d.rounded_rectangle([xy(8,99),xy(184,189)], SS*9, velvet, GILT, width=3*SS)
    for y in (106,182):
        line(d,[(14,y),(178,y)],LIGHT,1)
    scene = []
    for part, transform in assemble(model(COURT[rank]+"_"+suit)):
        if part.name == "card":
            continue
        grid = part.grid
        if part.name.startswith("coat_"):
            # Omit the raised indices. All ranks use the same typeface in the hand.
            grid = grid.copy()
            grid[grid == PAL.index[index]] = 0
        scene.append((grid, transform, True))
    mount(card, fit_art(scene, 170, 248))


def face(suit, rank):
    card = stock()
    trim(card,SUITS[suit][0])
    if rank == "A":
        ace(card, suit)
    elif rank in COURT:
        court(card, suit, rank)
    else:
        number(card, suit, int(rank))
    corners(card, suit, rank)
    return card.resize((WIDTH,HEIGHT), Image.Resampling.LANCZOS)


def joker(key):
    card = stock()
    color = key == "joker_color"
    ink = "#B42E52" if color else "#282A34"
    rim = "#9861A0" if color else "#74757C"
    trim(card, ink)
    d = ImageDraw.Draw(card)
    for i in range(36):
        a = i*pi/18
        r = 1.12 if i%2 else 1.03
        line(d, [(96+62*cos(a),144+86*sin(a)),
                 (96+68*r*cos(a),144+94*r*sin(a))],
             (rim if i%2 else GILT) if color else "#A8A5A0", 1.6)
    oval(d, 96, 144, 60, 84, "#FCE3BF" if color else "#E2DEDC", rim, 2)
    oval(d, 96, 144, 56, 80, ink="#FFF8DC", w=2)
    # The open eyes and wink are two distinct poses from the table.
    beat = clips(key)["idle"].length*.5 if color else 0
    mount(card, fit_art(actor(key, "idle", beat), 151, 212, pitch=5))
    for s in (-1,1):
        x, y = 96+68*s, 144+112*s
        star(d, x, y, -23*s, PAPER, 5, .51)
        star(d, x, y, -20*s, ink, 5, .47)
        star(d, x-19*s, y+16*s, 5, rim)
    return card.resize((WIDTH,HEIGHT), Image.Resampling.LANCZOS)


def back():
    """A reversible blue and gold lozenge, matching the table's bridge cards."""
    card = stock()
    d = ImageDraw.Draw(card)
    night, sea, sky, gold = "#1C3153","#244A68","#477D99","#EAB970"
    for k, ink in ((7,night),(10,gold),(12,night),(16,sky),(17,sea)):
        d.rounded_rectangle([xy(k,k),xy(192-k,288-k)], SS*max(1,14-k/2), ink)

    def lozenge(w, h, fill, rim, stroke):
        pts = [(96,144-h),(96+w,144),(96,144+h),(96-w,144),(96,144-h)]
        d.polygon(path(pts),fill)
        line(d, pts, rim, stroke)

    for s in (-1,1):
        for t in (-1,1):
            def panel(x,y):
                return 96+x*s,144+y*t
            for i in range(8):
                arc = curve(panel(17,122),
                            (panel(18+7*i,122),panel(74,20+12*i),panel(74,18)))
                line(d,arc,sky,1)
            for r in (14,8):
                oval(d,*panel(56,105),r,r,fill=night,ink=gold,w=1.2)
            star(d,*panel(56,105),10,LIGHT)
            line(d,[panel(74,42),panel(74,122),panel(22,122)],gold,1.2)
        star(d,96+68*s,144,8,LIGHT)

    lozenge(70,118,night,gold,2)
    lozenge(62,104,sea,sky,1.2)
    lozenge(52,88,sky,gold,3)
    lozenge(43,75,night,LIGHT,1.4)
    for i in range(24):
        a = pi*i/12
        r = 1 if i%2 else 1.25
        line(d, [(96+19*cos(a),144+30*sin(a)),
                 (96+24*r*cos(a),144+36*r*sin(a))], gold, 1.4)
    lozenge(15,27,gold,LIGHT,2)
    star(d,96,144,10,night)
    for s in (-1,1):
        star(d,96,144+89*s,9,LIGHT)
        star(d,96,144+57*s,5,gold)
    return card.resize((WIDTH,HEIGHT), Image.Resampling.LANCZOS)


def build(out_dir):
    target = Path(out_dir)
    target.mkdir(parents=True, exist_ok=True)
    for suit in SUITS:
        for rank in RANKS:
            face(suit, rank).save(target / f"{suit}_{rank.lower()}.png")
    for key in ("joker_plain","joker_color"):
        joker(key).save(target / f"{key}.png")
    back().save(target / "back.png")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out_dir", type=Path, nargs="?",
                        default=Path(ASSETS).parent / "themes" / "cards")
    build(parser.parse_args().out_dir)
