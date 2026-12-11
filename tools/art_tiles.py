#!/usr/bin/env python3
"""Gera os tilesets e objetos de cenário (16x16) em assets/tiles/. Determinístico."""
import random
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "assets/tiles"
(OUT / "props").mkdir(parents=True, exist_ok=True)
T = 16


def c(h, a=255):
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:], 16), a)


# paleta de fim de tarde: sombras frias, luzes quentes
INK = c("1a1426")
GRASS = [c("35503f"), c("456449"), c("587a4c"), c("739150"), c("98a858")]
DIRT = [c("5a4140"), c("7a5a4c"), c("977258"), c("b48e66"), c("cfab78")]
STONE = [c("3b3850"), c("575269"), c("767083"), c("98909a"), c("bcb0a8"), c("dccbb4")]
ROCK = [c("2c2438"), c("43344a"), c("5e4756"), c("7c5d61"), c("9d786c")]
WATER = [c("1d3560"), c("27497a"), c("316492"), c("4a89a8"), c("8cc4c4"), c("e8f4e8")]
LEAF = [c("233a38"), c("2f5142"), c("42694a"), c("62854c"), c("8fa055")]
GOLD = [c("7a4a24"), c("b0763a"), c("e0a64a"), c("ffd884")]
TEAL = [c("145a70"), c("238f9e"), c("4fd8cf"), c("c4fff0")]
WOOD = [c("3a2430"), c("54323a"), c("7a4c40"), c("9c6a4c")]
FLOWER = [c("e8b4c0"), c("f4efe6"), c("e0a64a")]


def tile(fill=(0, 0, 0, 0), w=T, h=T):
    return Image.new("RGBA", (w, h), fill)


def put(im, x, y, col):
    if 0 <= x < im.width and 0 <= y < im.height:
        im.putpixel((x, y), col)


def speck(im, r, cols, n, size=(1, 2)):
    for _ in range(n):
        x, y = r.randrange(im.width), r.randrange(im.height)
        col = r.choice(cols)
        for i in range(r.randint(*size)):
            put(im, (x + i) % im.width, y, col)


def grass(seed):
    r = random.Random(seed)
    im = tile(GRASS[2])
    speck(im, r, [GRASS[1]], 9, (2, 3))
    speck(im, r, [GRASS[3]], 5, (1, 2))
    for _ in range(r.randint(1, 3)):  # tufos
        x, y = r.randrange(1, 13), r.randrange(3, 14)
        for dx, dy, k in ((0, 0, 1), (1, -1, 3), (2, 0, 1), (3, -2, 4), (3, -1, 3)):
            put(im, x + dx, y + dy, GRASS[k])
    if seed % 8 in (5, 7):  # florzinhas
        for _ in range(2):
            x, y = r.randrange(2, 13), r.randrange(2, 13)
            col = r.choice(FLOWER)
            put(im, x, y, col), put(im, x + 1, y, col), put(im, x, y + 1, GRASS[0])
    return im


def dirt(seed):
    r = random.Random(100 + seed)
    im = tile(DIRT[2])
    speck(im, r, [DIRT[1]], 8, (2, 3))
    speck(im, r, [DIRT[3]], 7, (1, 3))
    for _ in range(r.randint(0, 2)):  # pedrinhas
        x, y = r.randrange(1, 13), r.randrange(1, 13)
        put(im, x, y, DIRT[4]), put(im, x + 1, y, DIRT[3]), put(im, x, y + 1, DIRT[0]), put(im, x + 1, y + 1, DIRT[0])
    return im


def slab(seed):
    """Piso do templo: lajes de pedra com juntas, rachaduras e musgo."""
    r = random.Random(200 + seed)
    im = tile(STONE[3])
    splits = [(0, 0, 16, 8), (0, 8, 7, 8), (7, 8, 9, 8)] if seed % 2 == 0 else [(0, 0, 9, 8), (9, 0, 7, 8), (0, 8, 16, 8)]
    d = ImageDraw.Draw(im)
    for x, y, w, h in splits:
        d.rectangle([x, y, x + w - 1, y + h - 1], fill=r.choice([STONE[3], STONE[3], STONE[4]]))
        d.line([x, y, x + w - 1, y], fill=STONE[4])
        d.line([x, y + h - 1, x + w - 1, y + h - 1], fill=STONE[2])
        d.line([x + w - 1, y, x + w - 1, y + h - 1], fill=STONE[2])
    speck(im, r, [STONE[2]], 4, (1, 1))
    if seed in (2, 5, 6):  # rachadura
        x, y = r.randrange(2, 12), 1
        for _ in range(11):
            put(im, x, y, STONE[1])
            put(im, x + 1, y, STONE[4])
            x += r.choice((-1, 0, 1))
            y += 1
    if seed in (3, 6, 7):  # musgo nas juntas
        speck(im, r, [GRASS[1], GRASS[2]], 8, (1, 3))
    return im


def encroach(base, mask, seed):
    """Grama invadindo o tile pelos lados indicados (N=1, L=2, S=4, O=8)."""
    r = random.Random(300 + seed)
    im = base.copy()
    g = grass(1)
    depth = [r.choice((2, 3, 3, 4)) for _ in range(T)]
    cells = set()
    for i in range(T):
        d = depth[(i + mask) % T] if i % 3 else depth[(i + mask) % T] - 1
        for k in range(d):
            if mask & 1:
                cells.add((i, k))
            if mask & 2:
                cells.add((15 - k, i))
            if mask & 4:
                cells.add((i, 15 - k))
            if mask & 8:
                cells.add((k, i))
    for x, y in cells:
        im.putpixel((x, y), g.getpixel((x, y)))
    for x, y in cells:  # sombra da borda da grama
        for nx, ny in ((x, y + 1), (x + 1, y), (x - 1, y)):
            if 0 <= nx < 16 and 0 <= ny < 16 and (nx, ny) not in cells:
                im.putpixel((nx, ny), GRASS[0] if ny > y else GRASS[1])
    return im


def cliff_face(seed, left=False, right=False, base=False):
    """Rocha em blocos irregulares (células de Voronoi que se repetem na largura do tile)."""
    r = random.Random(400 + seed)
    im = tile(ROCK[2])
    stones = [((gx * 8 + r.randint(0, 5)) % 16, gy * 6 + r.randint(0, 3), r.choice((2, 2, 2, 3))) for gy in range(4) for gx in range(2)]

    def owner(x, y):
        return min(range(len(stones)), key=lambda k: min(abs(x - stones[k][0]), 16 - abs(x - stones[k][0])) ** 2 + ((y - stones[k][1]) * 1.3) ** 2)

    for y in range(16):
        for x in range(16):
            k = owner(x, y)
            col = ROCK[stones[k][2]]
            if owner((x + 1) % 16, y) != k or owner(x, y + 1) != k:
                col = ROCK[0] if (x + y + seed) % 7 else ROCK[1]
            elif owner((x - 1) % 16, y) != k or owner(x, y - 1) != k:
                col = ROCK[min(4, stones[k][2] + 1)]
            im.putpixel((x, y), col)
    if seed % 3 == 1:  # tufo pendurado numa saliência
        x, y = r.randrange(3, 11), r.randrange(2, 9)
        for dx, dy, col in ((0, 0, GRASS[3]), (1, 0, GRASS[4]), (2, 0, GRASS[3]), (0, 1, GRASS[1]), (2, 1, GRASS[1]), (1, 1, GRASS[0]), (0, 2, GRASS[0])):
            put(im, x + dx, y + dy, col)
    d = ImageDraw.Draw(im)
    if left:
        d.rectangle([0, 0, 1, 15], fill=INK)
        d.line([2, 0, 2, 15], fill=ROCK[4])
    if right:
        d.rectangle([14, 0, 15, 15], fill=INK)
        d.line([13, 0, 13, 15], fill=ROCK[1])
    if base:
        for x in range(16):
            h = r.randint(2, 4)
            for y in range(16 - h, 16):
                im.putpixel((x, y), ROCK[0] if y > 16 - h else ROCK[1])
    return im


def cliff_lip(seed, left=False, right=False, under=None):
    """Beirada do platô: grama em cima, queda de rocha embaixo."""
    r = random.Random(500 + seed)
    im = (under or grass(seed % 4)).copy()
    face = cliff_face(seed, left, right)
    for x in range(16):
        edge = 9 + r.choice((0, 0, 1, 1, 2))
        for y in range(edge, 16):
            im.putpixel((x, y), face.getpixel((x, y)))
        put(im, x, edge - 1, GRASS[4])
        put(im, x, edge, GRASS[0])
        put(im, x, edge + 1, ROCK[0])
    if left or right:
        xs = (0, 1) if left else (14, 15)
        for y in range(16):
            for x in xs:
                put(im, x, y, INK if x in (0, 15) else ROCK[3])
    return im


def side_edge(seed, left):
    """Borda lateral do platô (queda para o lado)."""
    im = grass(seed)
    face = cliff_face(seed)
    r = random.Random(550 + seed)
    for y in range(16):
        w = 3 + r.choice((0, 1))
        for k in range(w):
            x = k if left else 15 - k
            im.putpixel((x, y), face.getpixel((x, y)))
        put(im, w if left else 15 - w, y, GRASS[0])
        put(im, 0 if left else 15, y, INK)
    return im


def north_shore():
    """Beirada norte do platô: rocha clara caindo para o mar, por trás."""
    im = grass(2)
    r = random.Random(900)
    for x in range(16):
        h = 3 + (x % 5 in (1, 2)) + r.choice((0, 0, 1))
        for y in range(h):
            im.putpixel((x, y), INK if y == 0 else ROCK[4] if y < h - 1 else ROCK[1])
        put(im, x, h, GRASS[4])
        put(im, x, h + 1, GRASS[1])
    return im


def deep_grass(seed):
    """Mancha de grama alta, para quebrar o campo liso."""
    r = random.Random(950 + seed)
    im = grass(seed)
    speck(im, r, [GRASS[1]], 26, (2, 4))
    for _ in range(5):
        x, y = r.randrange(1, 13), r.randrange(3, 14)
        for dx, dy, k in ((0, 0, 0), (1, -1, 2), (2, 0, 0), (1, -2, 3), (3, -1, 3)):
            put(im, x + dx, y + dy, GRASS[k])
    return im


def wall(kind, seed):
    """Muro do templo: 'top' (capa), 'face' (blocos), 'base'."""
    r = random.Random(600 + seed)
    im = tile(STONE[2])
    d = ImageDraw.Draw(im)
    if kind == "top":
        d.rectangle([0, 0, 15, 15], fill=STONE[4])
        d.line([0, 0, 15, 0], fill=INK)
        d.line([0, 1, 15, 1], fill=STONE[5])
        d.rectangle([0, 11, 15, 15], fill=STONE[3])
        d.line([0, 11, 15, 11], fill=STONE[5])
        d.line([7, 2, 7, 10], fill=STONE[3])
        speck(im, r, [STONE[3]], 6)
    else:
        for row in range(4):
            y = row * 4
            off = 0 if row % 2 else 4
            d.rectangle([0, y, 15, y + 3], fill=r.choice([STONE[2], STONE[2], STONE[3]]))
            d.line([0, y, 15, y], fill=STONE[3])
            d.line([0, y + 3, 15, y + 3], fill=STONE[0])
            for x in range(off, 16, 8):
                d.line([x, y, x, y + 3], fill=STONE[0])
        speck(im, r, [STONE[1], STONE[3]], 8)
        if kind == "base":
            d.rectangle([0, 12, 15, 14], fill=STONE[1])
            d.line([0, 15, 15, 15], fill=INK)
        if seed % 3 == 2:  # hera
            x = r.randrange(3, 12)
            for y in range(16):
                x += r.choice((-1, 0, 1))
                put(im, x, y, LEAF[2]), put(im, x + 1, y, LEAF[1])
                if y % 3 == 0:
                    put(im, x - 1, y, LEAF[3]), put(im, x + 2, y + 1, LEAF[4])
    return im


def stairs(left=False, right=False):
    im = tile(STONE[3])
    d = ImageDraw.Draw(im)
    for y in range(0, 16, 4):
        d.line([0, y, 15, y], fill=STONE[5])
        d.line([0, y + 1, 15, y + 1], fill=STONE[4])
        d.line([0, y + 2, 15, y + 2], fill=STONE[3])
        d.line([0, y + 3, 15, y + 3], fill=STONE[1])
    if left:
        d.rectangle([0, 0, 2, 15], fill=STONE[2])
        d.line([0, 0, 0, 15], fill=INK)
        d.line([2, 0, 2, 15], fill=STONE[4])
    if right:
        d.rectangle([13, 0, 15, 15], fill=STONE[2])
        d.line([15, 0, 15, 15], fill=INK)
        d.line([13, 0, 13, 15], fill=STONE[1])
    return im


def water(frame, seed=0, foam=False):
    r = random.Random(700 + seed)
    im = tile(WATER[1])
    for _ in range(7):  # ondas que andam com o quadro
        x, y, w = r.randrange(16), r.randrange(16), r.randint(3, 6)
        for i in range(w):
            put(im, (x + i + frame * 2) % 16, y, WATER[2])
            put(im, (x + i + frame * 2 + 2) % 16, (y + 1) % 16, WATER[0])
    for _ in range(2):  # reflexo do sol
        x, y = r.randrange(16), r.randrange(16)
        if (frame + x) % 4 < 2:
            put(im, x, y, WATER[4]), put(im, (x + 1) % 16, y, WATER[3])
    if foam:  # espuma no pé do penhasco (topo do tile)
        for x in range(16):
            h = 2 + ((x + frame * 3) % 8 in (0, 1, 2)) + ((x + frame * 2) % 5 == 0)
            for y in range(h):
                im.putpixel((x, y), WATER[5] if y < h - 1 else WATER[4])
            put(im, x, h, WATER[3])
    return im


def sheet(rows, cols=8):
    im = tile(w=cols * T, h=len(rows) * T)
    for j, row in enumerate(rows):
        for i, t in enumerate(row):
            im.paste(t, (i * T, j * T))
    return im


# ---------- tilesets (a ordem é o contrato com src/level.rs) ----------
terrain = [
    [grass(i) for i in range(8)],                                          # 0
    [dirt(i) for i in range(8)],                                           # 1
    [encroach(dirt(m % 4), m, m) for m in range(8)],                       # 2
    [encroach(dirt(m % 4), m, m) for m in range(8, 16)],                   # 3
    [cliff_lip(0, left=True), cliff_lip(1), cliff_lip(2), cliff_lip(3, right=True),
     side_edge(0, True), side_edge(1, False), north_shore(), deep_grass(3)],         # 4
    [cliff_face(0, left=True), cliff_face(1), cliff_face(2), cliff_face(3, right=True),
     cliff_face(4, left=True, base=True), cliff_face(5, base=True), cliff_face(6, base=True), cliff_face(7, right=True, base=True)],  # 5
]
sheet(terrain).save(OUT / "terrain.png")
temple = [
    [slab(i) for i in range(8)],                                           # 0
    [encroach(slab(m % 8), m, 20 + m) for m in range(8)],                  # 1
    [encroach(slab(m % 8), m, 20 + m) for m in range(8, 16)],              # 2
    [wall("top", 0), wall("top", 1), wall("face", 0), wall("face", 1), wall("face", 2), wall("base", 3), wall("base", 5), wall("face", 5)],  # 3
    [stairs(left=True), stairs(), stairs(right=True), cliff_lip(0, under=slab(0)), cliff_lip(1, under=slab(1)), cliff_lip(2, left=True, under=slab(2)), cliff_lip(3, right=True, under=slab(3)), slab(1)],  # 4
]
sheet(temple).save(OUT / "temple.png")
sheet([[water(f, 0) for f in range(4)], [water(f, 1) for f in range(4)], [water(f, 2, True) for f in range(4)]], 4).save(OUT / "water.png")


# ---------- objetos ----------
def outline(im):
    src = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            if src.getpixel((x, y))[3] == 0:
                for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if 0 <= nx < im.width and 0 <= ny < im.height and src.getpixel((nx, ny))[3] == 255:
                        im.putpixel((x, y), INK)
                        break
    return im


def save(name, im, line=True):
    (outline(im) if line else im).save(OUT / "props" / f"{name}.png")


def cylinder(d, x0, y0, x1, y1, ramp):
    w = x1 - x0 + 1
    for i in range(w):
        k = [3, 4, 5, 4, 3, 3, 2, 2, 1, 1][min(9, i * 10 // w)]
        d.line([x0 + i, y0, x0 + i, y1], fill=ramp[k])


def column(h, broken, seed):
    r = random.Random(seed)
    im = tile(w=18, h=h)
    d = ImageDraw.Draw(im)
    top = 8 if broken else 7
    cylinder(d, 4, top, 13, h - 6, STONE)
    for x in (6, 9, 11):
        d.line([x, top, x, h - 7], fill=STONE[2])
    for y in range(top + 9, h - 8, 10):
        d.line([4, y, 13, y], fill=STONE[1])
    d.rectangle([2, h - 6, 15, h - 2], fill=STONE[3])
    d.line([2, h - 6, 15, h - 6], fill=STONE[5])
    d.line([2, h - 2, 15, h - 2], fill=STONE[1])
    if broken:
        for x in range(4, 14):
            for y in range(top, top + r.randint(1, 5)):
                im.putpixel((x, y), (0, 0, 0, 0))
    else:
        d.rectangle([2, 2, 15, 6], fill=STONE[4])
        d.line([2, 2, 15, 2], fill=STONE[5])
        d.line([2, 6, 15, 6], fill=STONE[1])
    x = 5
    for y in range(h - 6, top + 6, -1):  # hera
        x = max(4, min(12, x + r.choice((-1, 0, 1))))
        put(im, x, y, LEAF[2]), put(im, x + 1, y, LEAF[1])
        if y % 3 == 0:
            put(im, x - 1, y, LEAF[3]), put(im, x + 2, y, LEAF[4])
    return im


save("column", column(48, False, 1))
save("column_broken", column(32, True, 2))


def rubble(seed):
    r = random.Random(seed)
    im = tile(w=18, h=14)
    d = ImageDraw.Draw(im)
    for _ in range(4):
        x, y, w, h = r.randrange(1, 10), r.randrange(3, 8), r.randint(4, 7), r.randint(3, 5)
        d.rectangle([x, y, x + w, y + h], fill=STONE[3])
        d.line([x, y, x + w, y], fill=STONE[5])
        d.line([x, y + h, x + w, y + h], fill=STONE[1])
        d.line([x + w, y, x + w, y + h], fill=STONE[2])
    speck(im.crop((0, 0, 1, 1)), r, [STONE[1]], 0)
    return im


save("rubble_a", rubble(3))
save("rubble_b", rubble(9))


def blob(d, cx, cy, rx, ry, col):
    d.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=col)


def foliage(im, cx, cy, rx, ry, seed):
    r = random.Random(seed)
    d = ImageDraw.Draw(im)
    clumps = [(cx + r.randint(-rx // 2, rx // 2), cy + r.randint(-ry // 2, ry // 2)) for _ in range(9)]
    blob(d, cx, cy + 2, rx, ry, LEAF[1])
    for x, y in sorted(clumps, key=lambda p: p[1]):
        blob(d, x, y + 1, rx // 3 + 2, ry // 3 + 2, LEAF[1])
        blob(d, x, y, rx // 3 + 1, ry // 3 + 1, LEAF[2])
        blob(d, x - 1, y - 2, rx // 4, ry // 4, LEAF[3])
        put(im, x - 3, y - 4, LEAF[4]), put(im, x - 2, y - 4, LEAF[4]), put(im, x, y - 3, LEAF[4])


def bush():
    im = tile(w=30, h=22)
    foliage(im, 15, 11, 12, 8, 5)
    return im


def tree():
    im = tile(w=56, h=68)
    d = ImageDraw.Draw(im)
    d.polygon([(23, 66), (25, 40), (31, 40), (34, 66)], fill=WOOD[1])
    d.line([25, 42, 24, 65], fill=WOOD[3])
    d.line([31, 42, 33, 65], fill=WOOD[0])
    d.polygon([(22, 66), (26, 60), (28, 66)], fill=WOOD[2])
    foliage(im, 20, 27, 17, 14, 11)
    foliage(im, 36, 30, 16, 13, 12)
    foliage(im, 29, 17, 18, 15, 13)
    return im


save("bush", bush())
save("tree", tree())


def flowers(seed):
    r = random.Random(seed)
    im = tile()
    for _ in range(5):
        x, y = r.randrange(2, 13), r.randrange(4, 12)
        col = r.choice(FLOWER)
        put(im, x, y + 2, GRASS[0]), put(im, x, y + 1, GRASS[1])
        for dx, dy in ((0, 0), (1, 0), (0, -1), (-1, 0)):
            put(im, x + dx, y + dy, col)
    return im


save("flowers_a", flowers(4), False)
save("flowers_b", flowers(8), False)


def brazier():
    im = tile(w=18, h=30)
    d = ImageDraw.Draw(im)
    d.rectangle([6, 17, 11, 26], fill=STONE[2])
    d.line([6, 17, 6, 26], fill=STONE[4])
    d.rectangle([3, 26, 14, 28], fill=STONE[3])
    d.polygon([(2, 13), (15, 13), (12, 18), (5, 18)], fill=STONE[3])
    d.line([2, 13, 15, 13], fill=STONE[5])
    # chama de luz turquesa, herança da era dourada
    d.polygon([(8, 2), (12, 8), (11, 12), (6, 12), (5, 8)], fill=TEAL[1])
    d.polygon([(9, 5), (11, 9), (10, 12), (7, 12), (7, 9)], fill=TEAL[2])
    d.rectangle([8, 9, 9, 11], fill=TEAL[3])
    return im


save("brazier", brazier())


def statue():
    im = tile(w=28, h=46)
    d = ImageDraw.Draw(im)
    d.rectangle([3, 34, 24, 43], fill=STONE[2])
    d.line([3, 34, 24, 34], fill=STONE[5])
    d.rectangle([5, 31, 22, 33], fill=STONE[3])
    d.polygon([(10, 31), (11, 16), (17, 16), (19, 31)], fill=STONE[3])  # manto
    d.line([11, 17, 10, 30], fill=STONE[5])
    d.line([16, 20, 17, 30], fill=STONE[1])
    d.ellipse([10, 7, 18, 16], fill=STONE[4])
    d.line([12, 11, 13, 11], fill=STONE[1])
    d.line([15, 11, 16, 11], fill=STONE[1])
    d.line([20, 4, 20, 31], fill=STONE[4])  # cajado
    d.polygon([(20, 0), (23, 4), (20, 7), (17, 4)], fill=GOLD[2])
    for x, y in ((6, 33), (7, 33), (7, 32), (21, 35), (22, 36), (10, 30)):
        put(im, x, y, LEAF[3])
    return im


save("statue", statue())


def gate():
    """Fachada do templo abandonado: frontão quebrado, colunas e porta escura."""
    r = random.Random(42)
    W, H = 128, 96
    im = tile(w=W, h=H)
    d = ImageDraw.Draw(im)
    d.rectangle([8, 34, 119, 92], fill=STONE[2])
    for row, y in enumerate(range(34, 92, 7)):
        d.line([8, y, 119, y], fill=STONE[3])
        d.line([8, y + 6, 119, y + 6], fill=STONE[1])
        for x in range(8 + (row % 2) * 8, 120, 16):
            d.line([x, y, x, y + 6], fill=STONE[1])
    d.polygon([(4, 32), (64, 3), (124, 32)], fill=STONE[3])
    d.line([4, 32, 64, 3], fill=STONE[5], width=2)
    d.line([64, 3, 124, 32], fill=STONE[4], width=2)
    d.polygon([(20, 29), (64, 11), (108, 29)], fill=STONE[2])
    d.ellipse([56, 15, 72, 29], outline=GOLD[1], width=2)
    d.ellipse([61, 19, 67, 25], fill=TEAL[2])
    d.rectangle([2, 32, 125, 39], fill=STONE[4])
    d.line([2, 32, 125, 32], fill=STONE[5])
    d.line([2, 39, 125, 39], fill=STONE[1])
    for x in range(8, 122, 8):
        d.rectangle([x, 34, x + 2, 37], fill=STONE[2])
    d.rectangle([48, 52, 79, 92], fill=INK)  # porta
    d.pieslice([48, 40, 79, 66], 180, 360, fill=INK)
    d.arc([46, 38, 81, 68], 180, 360, fill=STONE[5], width=2)
    d.line([46, 53, 46, 92], fill=STONE[5], width=2)
    d.line([80, 53, 80, 92], fill=STONE[3], width=2)
    d.line([64, 60, 64, 92], fill=ROCK[1])
    for x in (14, 32, 86, 104):
        col = column(56, x == 104, x)
        im.alpha_composite(col, (x, 92 - 56))
    for x, y in ((116, 4), (112, 8), (118, 10), (114, 14)):  # canto quebrado
        d.rectangle([x - 4, y, x + 12, y + 18], fill=(0, 0, 0, 0))
    for start in (10, 24, 40, 92, 118):  # trepadeiras
        x, y = start, 32 + r.randrange(0, 6)
        for _ in range(r.randint(14, 40)):
            x += r.choice((-1, 0, 1))
            y += 1
            put(im, x, y, LEAF[2]), put(im, x + 1, y, LEAF[1])
            if y % 3 == 0:
                put(im, x - 1, y, LEAF[3]), put(im, x + 2, y + 1, LEAF[4])
    d.rectangle([4, 92, 123, 94], fill=STONE[3])
    d.line([4, 92, 123, 92], fill=STONE[5])
    return im


save("temple_gate", gate())
print("ok")


# copas de floresta vistas de cima, muito abaixo do platô: 6 variações que se repetem sem emenda (blobs com wrap)
CAN = [c("152a30"), c("1f3d3e"), c("2a5748"), c("386e50"), c("52885a")]


def canopy(seed):
    r = random.Random(2000 + seed)
    im = tile(CAN[1])
    d = ImageDraw.Draw(im)
    for _ in range(5):
        cx, cy, rad = r.randrange(16), r.randrange(16), r.randint(4, 6)
        for ox in (-16, 0, 16):
            for oy in (-16, 0, 16):
                x, y = cx + ox, cy + oy
                d.ellipse([x - rad, y - rad + 1, x + rad, y + rad + 1], fill=CAN[0])
                d.ellipse([x - rad, y - rad, x + rad - 1, y + rad - 1], fill=CAN[2])
                d.ellipse([x - rad + 1, y - rad + 1, x + rad - 3, y + rad - 3], fill=CAN[3])
                d.ellipse([x - rad + 2, y - rad + 2, x + rad - 5, y + rad - 5], fill=CAN[4])
    return im


sheet([[canopy(i) for i in range(6)]], 6).save(OUT / "canopy.png")
