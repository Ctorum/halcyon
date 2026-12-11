#!/usr/bin/env python3
"""Poses de ação (combo de 6, dash, conjurar imbuição, conjurar pilar) montadas com as peças aprovadas.

Antes: rode tools/export_layers.lua no Aseprite. Saída em assets/characters/:
  <nome>_actions.png       45 colunas x 5 direções, células 64x64
  <nome>_actions_glow.png  só a lâmina, em luz, mesma grade (sobrepor quando imbuída)
  <nome>_sheet_glow.png    o mesmo para idle/corrida (grade do _sheet.png)
"""
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageOps

ROOT = Path(__file__).resolve().parent.parent
LAYERS = ROOT / "tools/.layers"
OUT = ROOT / "assets/characters"

INK = (26, 20, 38, 255)
W, Wd = (244, 239, 230, 255), (195, 191, 214, 255)
SKIN, SKIN_D = (255, 207, 163, 255), (217, 143, 120, 255)
NAVY, NAVY_D, NAVY_L = (58, 70, 120, 255), (39, 44, 86, 255), (86, 106, 168, 255)
M, K = (232, 244, 248, 255), (143, 166, 188, 255)
GOLD, GRIP = (224, 166, 74, 255), (84, 50, 58, 255)
L1, L2, L3 = (255, 255, 240, 255), (196, 255, 240, 255), (79, 216, 207, 255)

DIRS = ["S", "SE", "E", "NE", "N"]
FACING = {"S": 90, "SE": 45, "E": 0, "NE": -45, "N": -90}
SWORD_SHOULDER = {"S": (25, 33), "SE": (27, 33), "E": (31, 33), "NE": (37, 33), "N": (39, 33)}
SLEEVE_SHOULDER = {"S": (38, 33), "SE": (38, 33), "E": (33, 33), "NE": (28, 33), "N": (26, 33)}
# mesmos polígonos de assets/characters/anim.lua: (braço da espada, manga larga)
MASK = {
    "S": [[26,30, 28,33, 25,37, 23,45, 17,45, 17,41, 20,34, 22,31], [36,30, 40,30, 45,37, 47,45, 45,47, 40,48, 38,45, 37,37]],
    "SE": [[25,30, 29,32, 27,37, 26,45, 21,45, 21,41, 23,34], [36,30, 39,30, 43,37, 45,45, 42,48, 38,48, 36,38]],
    "E": [[29,30, 34,31, 33,37, 32,46, 27,46, 27,42, 29,36]],
    "NE": [[35,30, 39,30, 41,34, 43,42, 43,47, 38,47, 38,41, 35,36], [31,30, 27,30, 23,37, 21,45, 23,48, 28,48, 30,45, 30,37]],
    "N": [[34,30, 38,30, 41,34, 43,42, 43,47, 38,47, 37,41, 34,36], [29,30, 25,30, 21,37, 19,45, 21,48, 26,48, 28,45, 28,37]],
}
TORSO = {"S": (27, 36), "SE": (28, 37), "E": (29, 34), "NE": (27, 36), "N": (27, 36)}
ORDER = ["pernas", "cabelo_tras", "corpo", "rosto", "cabelo_frente"]


def load(name):
    p = LAYERS / f"{name}.png"
    return Image.open(p).convert("RGBA") if p.exists() else Image.new("RGBA", (64, 64))


def inside(poly, x, y):
    pts = list(zip(poly[::2], poly[1::2]))
    hit = False
    for (xi, yi), (xj, yj) in zip(pts, pts[-1:] + pts[:-1]):
        if (yi > y + .5) != (yj > y + .5) and x + .5 < (xj - xi) * (y + .5 - yi) / (yj - yi) + xi:
            hit = not hit
    return hit


def remove_arm(body, d, index):
    """Apaga um braço do corpo; o que cai sobre o tronco vira túnica."""
    if index >= len(MASK[d]):
        return body
    out = body.copy()
    lo, hi = TORSO[d]
    for y in range(29, 48):
        for x in range(64):
            if out.getpixel((x, y))[3] and inside(MASK[d][index], x, y):
                out.putpixel((x, y), NAVY if lo <= x <= hi else (0, 0, 0, 0))
    for y in range(29, 48):
        for x in range(1, 63):
            if not out.getpixel((x, y))[3] and NAVY in (out.getpixel((x - 1, y)), out.getpixel((x + 1, y))):
                out.putpixel((x, y), INK)
    return out


def shift(img, dx, dy=0, below=None):
    """Desloca; com below, as linhas >= below ficam paradas."""
    out = Image.new("RGBA", (64, 64))
    if below is None:
        out.alpha_composite(img, (0, 0)) if (dx, dy) == (0, 0) else out.paste(img, (dx, dy), img)
        return out
    top = img.crop((0, 0, 64, below))
    out.paste(top, (dx, dy), top)
    rest = img.crop((0, below, 64, 64))
    out.alpha_composite(rest, (0, below))
    return out


def dot(im, x, y, c, size=1):
    for j in range(size):
        for i in range(size):
            px, py = int(round(x)) + i, int(round(y)) + j
            if 0 <= px < 64 and 0 <= py < 64:
                im.putpixel((px, py), c)


def line(im, p0, p1, c, size=1):
    n = int(max(abs(p1[0] - p0[0]), abs(p1[1] - p0[1])) * 2) + 1
    for i in range(n + 1):
        t = i / n
        dot(im, p0[0] + (p1[0] - p0[0]) * t, p0[1] + (p1[1] - p0[1]) * t, c, size)


def outline(im):
    src = im.copy()
    for y in range(64):
        for x in range(64):
            if not src.getpixel((x, y))[3]:
                if any(0 <= nx < 64 and 0 <= ny < 64 and src.getpixel((nx, ny))[3] for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))):
                    im.putpixel((x, y), INK)
    return im


def katana(hand, angle, lit=False):
    """A mesma katana do idle (lâmina de 2 px, guarda dourada, cabo atrás da mão) em qualquer ângulo."""
    ux, uy = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    nx, ny = -uy, ux
    if ny < 0:
        nx, ny = -nx, -ny
    at = lambda s, o=0: (hand[0] + ux * s + nx * o, hand[1] + uy * s + ny * o)
    im = Image.new("RGBA", (64, 64))
    for s in range(1, 8):
        dot(im, *at(-s), GRIP if s % 3 else GOLD)
    line(im, at(3, -1.6), at(3, 1.6), GOLD)
    line(im, at(4), at(20), L1 if lit else M)
    line(im, at(4, 1), at(19, 1), L3 if lit else K)
    return outline(im)


def glow_of(blade):
    out = Image.new("RGBA", (64, 64))
    for y in range(64):
        for x in range(64):
            p = blade.getpixel((x, y))
            if p in (M, L1):
                out.putpixel((x, y), L2)
            elif p in (K, L3):
                out.putpixel((x, y), L3)
    return outline(out)


def sword_arm(shoulder, hand):
    im = Image.new("RGBA", (64, 64))
    mid = ((shoulder[0] + hand[0]) / 2, (shoulder[1] + hand[1]) / 2)
    line(im, shoulder, mid, NAVY, 3)
    line(im, mid, hand, W, 3)
    for t in (.35, .7):
        dot(im, mid[0] + (hand[0] - mid[0]) * t, mid[1] + (hand[1] - mid[1]) * t, Wd, 2)
    dot(im, hand[0] - 1, hand[1] - 1, SKIN, 3)
    dot(im, hand[0], hand[1] + 1, SKIN_D, 2)
    return outline(im)


def sleeve_arm(shoulder, hand):
    """Manga larga: afina no ombro e abre perto do punho."""
    im = Image.new("RGBA", (64, 64))
    d = ImageDraw.Draw(im)
    dx, dy = hand[0] - shoulder[0], hand[1] - shoulder[1]
    n = math.hypot(dx, dy) or 1
    px, py = -dy / n, dx / n
    a, b = shoulder, (shoulder[0] + dx * .8, shoulder[1] + dy * .8)
    d.polygon([(a[0] + px * 2, a[1] + py * 2), (b[0] + px * 4.5, b[1] + py * 4.5), (b[0] - px * 4.5, b[1] - py * 4.5), (a[0] - px * 2, a[1] - py * 2)], fill=NAVY)
    d.line([(b[0] + px * 4, b[1] + py * 4), (b[0] - px * 4, b[1] - py * 4)], fill=Wd, width=2)
    d.line([a, b], fill=NAVY_D)
    dot(im, hand[0] - 1, hand[1] - 1, SKIN, 3)
    return outline(im)


def polar(origin, angle, radius, squash=.75):
    return (origin[0] + math.cos(math.radians(angle)) * radius, origin[1] + math.sin(math.radians(angle)) * radius * squash)


def pose(name, d, legs="idle", lean=0, drop=0, sword=None, sleeve=None, lit=False):
    """sword = (mão, ângulo da lâmina); sleeve = mão. None mantém o braço do idle."""
    ux, uy = math.cos(math.radians(FACING[d])), math.sin(math.radians(FACING[d]))
    ox, oy = round(ux * lean), round(uy * lean * .5) + drop
    layers = {n: load(f"{name}_{d}_{n}") for n in ("cabelo_tras", "corpo", "rosto", "katana", "cabelo_frente")}
    body = layers["corpo"]
    if sword:
        body = remove_arm(body, d, 0)
    if sleeve:
        body = remove_arm(body, d, 1)
    if legs == "stride":
        body = body.crop((0, 0, 64, 48))
        full = Image.new("RGBA", (64, 64))
        full.paste(body, (0, 0))
        body = full
        layers["pernas"] = load(f"{name}_{d}_stride_pernas")
        if lean >= 4:  # dash: o cabelo vem da corrida (já arrastando)
            for n in ("cabelo_tras", "cabelo_frente"):
                layers[n] = load(f"{name}_{d}_stride_{n}")
    layers["corpo"] = body
    canvas = Image.new("RGBA", (64, 64))
    for n in ORDER:
        if n not in layers:
            continue
        img = layers[n]
        if n == "pernas":
            canvas.alpha_composite(img)
            continue
        planted = 48 if n == "corpo" and legs == "idle" else None
        canvas.alpha_composite(shift(img, ox, oy, planted))
    blade = Image.new("RGBA", (64, 64))
    arm = Image.new("RGBA", (64, 64))
    if sword:
        hand, angle = sword
        hand = (hand[0] + ox, hand[1] + oy)
        s = SWORD_SHOULDER[d]
        arm.alpha_composite(sword_arm((s[0] + ox, s[1] + oy), hand))
        blade = katana(hand, angle, lit)
    else:
        blade = shift(layers["katana"], ox, oy)
    if sleeve:
        s = SLEEVE_SHOULDER[d]
        canvas.alpha_composite(sleeve_arm((s[0] + ox, s[1] + oy), (sleeve[0] + ox, sleeve[1] + oy)))
    canvas.alpha_composite(blade)
    canvas.alpha_composite(arm)
    # brilho: só o que continua visível por cima do braço
    glow = glow_of(blade)
    if sword:
        for y in range(64):
            for x in range(64):
                if arm.getpixel((x, y))[3]:
                    glow.putpixel((x, y), (0, 0, 0, 0))
    return canvas, glow


RING = [("S", False), ("SE", False), ("E", False), ("NE", False), ("N", False), ("NE", True), ("E", True), ("SE", True)]


def hand_at(s, angle, radius, dy=0):
    x, y = polar(s, angle, radius)
    return (x, y + dy)


def actions(name, d):
    """45 colunas: 6 golpes x 5 quadros (preparo, golpe, impacto, seguimento, recuo), dash x2, imbuir x4, pilar x4,
    golpe após o dash x5. Golpes: 1 kesa (diagonal), 2 gyaku-kesa (volta), 3 yoko (varrida larga), 4 giro,
    5 corte de cima, 6 estocada (empurra)."""
    a0, s = FACING[d], SWORD_SHOULDER[d]
    side = -1 if s[0] < 32 else 1
    ux, uy = math.cos(math.radians(a0)), math.sin(math.radians(a0))
    frames = []

    def swing(table):
        for off, r, lean, drop, dy in table:
            a = a0 + off
            frames.append(pose(name, d, "stride", lean, drop, sword=(hand_at(s, a, r, dy), a)))

    swing([(-125, 7, -2, 0, -8), (-40, 11, 3, 0, -3), (30, 11, 4, 0, 2), (80, 9, 3, 0, 6), (95, 8, 1, 0, 6)])
    swing([(95, 8, -1, 1, 6), (50, 11, 3, 0, 2), (-20, 11, 4, 0, -3), (-85, 9, 3, 0, -7), (-100, 8, 1, 0, -7)])
    swing([(-150, 6, -3, 2, 0), (-60, 12, 2, 1, 0), (20, 13, 5, 0, 0), (100, 11, 4, 0, 0), (120, 8, 1, 0, 0)])
    # giro: o corpo passa por 4 direções com a lâmina esticada para o lado
    i = DIRS.index(d)
    for k, (turn, lean, drop) in enumerate(((0, -2, 2), (2, 0, 1), (4, 0, 1), (6, 0, 1), (8, 1, 0))):
        base, mirrored = RING[(i + turn) % 8]
        bs = SWORD_SHOULDER[base]
        ang = FACING[base] + (-130 if k == 0 else -90)
        img, glow = pose(name, base, "stride", lean, drop, sword=(hand_at(bs, ang, 10 if k else 6, 2), ang))
        if mirrored:
            img, glow = ImageOps.mirror(img), ImageOps.mirror(glow)
        frames.append((img, glow))
    for hand, ang, lean, drop in (
        ((s[0], s[1] - 9), -95, -2, 0),
        (hand_at(s, a0, 6, -7), a0 - 50, 2, 1),
        (hand_at(s, a0, 12, 1), a0, 5, 2),
        (hand_at(s, a0, 12, 1), a0, 4, 2),
        (hand_at(s, a0, 8, 3), a0, 1, 0),
    ):
        frames.append(pose(name, d, "stride", lean, drop, sword=(hand, ang)))
    for radius, lean, drop in ((-4, -3, 1), (12, 5, 0), (13, 6, 0), (12, 5, 0), (6, 2, 0)):
        frames.append(pose(name, d, "stride", lean, drop, sword=(polar((s[0], s[1] + 4), a0, radius), a0)))
    frames.append(pose(name, d, "stride", 4, 2))  # dash
    frames.append(pose(name, d, "stride", 5, 2))
    hx = s[0] + side * 3
    for hy, ang, lit in ((40, -45, False), (35, -75, False), (31, -90, True), (30, -90, True)):  # imbuir
        frames.append(pose(name, d, sword=((hx, hy), ang), lit=lit))
    ss = SLEEVE_SHOULDER[d]
    out = 1 if ss[0] >= 32 else -1
    for hand, drop in (((ss[0] + out * 8, 36), 0), ((ss[0] + out * 9, 26), 0), ((ss[0] + out * 8, 20), 0), ((ss[0] + out * 8, 21), 1)):  # pilar
        frames.append(pose(name, d, drop=drop, sleeve=hand))
    # golpe após o dash: agacha e sobe cortando de baixo para cima
    for off, r, dy, lean, drop, ang in ((160, 8, 8, -2, 2, a0 + 170), (95, 11, 4, 3, 1, a0 + 100), (30, 13, -4, 5, 0, a0 + 30), (-30, 12, -9, 4, 0, a0 - 45)):
        frames.append(pose(name, d, "stride", lean, drop, sword=(hand_at(s, a0 + off, r, dy), ang)))
    frames.append(pose(name, d, "stride", 2, 0, sword=((s[0] + ux * 3, s[1] - 9), -90)))
    return frames


COLS = 45


for name in ("heroina", "heroi"):
    sheet = Image.new("RGBA", (COLS * 64, 5 * 64))
    glows = Image.new("RGBA", sheet.size)
    for row, d in enumerate(DIRS):
        frames = actions(name, d)
        assert len(frames) == COLS, len(frames)
        for col, (img, glow) in enumerate(frames):
            sheet.paste(img, (col * 64, row * 64))
            glows.paste(glow, (col * 64, row * 64))
    sheet.save(OUT / f"{name}_actions.png")
    glows.save(OUT / f"{name}_actions_glow.png")
    k = Image.open(LAYERS / f"{name}_sheet_katana.png").convert("RGBA")
    out = Image.new("RGBA", k.size)
    for y in range(0, k.height, 64):
        for x in range(0, k.width, 64):
            out.paste(glow_of(k.crop((x, y, x + 64, y + 64))), (x, y))
    out.save(OUT / f"{name}_sheet_glow.png")
print("ok")
