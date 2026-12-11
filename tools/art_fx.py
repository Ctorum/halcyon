#!/usr/bin/env python3
"""Efeitos (cortes, pilar de luz, impactos, poeira, aura) e o slime. Cada PNG é uma tira horizontal de quadros."""
import math
import random
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent / "assets"
(ROOT / "fx").mkdir(exist_ok=True)
(ROOT / "enemies").mkdir(exist_ok=True)

INK = (26, 20, 38, 255)
WHITE = (244, 239, 230, 255)
LAV = (195, 191, 214, 255)
STEEL = (143, 166, 188, 255)
CORE = (255, 255, 240, 255)
GOLD = (255, 216, 132, 255)
AMBER = (224, 166, 74, 255)
T1, T2, T3 = (35, 143, 158, 255), (79, 216, 207, 255), (196, 255, 240, 255)


def strip(frames, path):
    w, h = frames[0].size
    im = Image.new("RGBA", (w * len(frames), h))
    for i, f in enumerate(frames):
        im.paste(f, (i * w, 0))
    im.save(path)


def blank(w, h=None):
    return Image.new("RGBA", (w, h or w))


def put(im, x, y, c):
    x, y = int(round(x)), int(round(y))
    if 0 <= x < im.width and 0 <= y < im.height:
        im.putpixel((x, y), c)


def arc(size, centre_deg, start, end, r0, r1, cols):
    """Crescente entre os ângulos start..end (relativos à direção), grosso no meio. y para baixo."""
    im = blank(size)
    cx = cy = size / 2
    for y in range(size):
        for x in range(size):
            dx, dy = x + .5 - cx, y + .5 - cy
            d = math.hypot(dx, dy)
            rel = (math.degrees(math.atan2(dy, dx)) - centre_deg + 180) % 360 - 180
            if not start <= rel <= end:
                continue
            t = (rel - start) / (end - start)
            thick = (r1 - r0) * math.sin(math.pi * min(.97, .15 + .85 * t))
            if r1 - thick <= d <= r1:
                k = (d - (r1 - thick)) / max(thick, .01)
                im.putpixel((x, y), cols[0] if k > .66 else cols[1] if k > .3 else cols[2])
    return im


# cortes: um conjunto por direção (S, SE, L, NE, N), 4 quadros. Oeste = espelhar.
DIRS = [("S", 90), ("SE", 45), ("E", 0), ("NE", -45), ("N", -90)]
for kind, cols, radius in (("slash", [WHITE, LAV, STEEL], 25), ("slash_light", [CORE, T3, T2], 30)):
    for name, ang in DIRS:
        for combo, sign in ((1, 1), (2, -1)):
            frames = []
            for a, b, thin in ((-100, -10, 0), (-95, 80, 0), (-30, 100, 3), (40, 105, 6)):
                lo, hi = (a, b) if sign > 0 else (-b, -a)
                f = arc(72, ang, lo, hi, radius - 11 + thin, radius, cols)
                if sign < 0:  # o corte de volta engrossa para o outro lado
                    f = arc(72, ang, lo, hi, radius - 11 + thin, radius, cols)
                frames.append(f)
            strip(frames, ROOT / f"fx/{kind}{combo}_{name}.png")
        frames = []  # golpe 3: estocada
        rad = math.radians(ang)
        for reach, tail, w in ((24, 6, 4), (35, 8, 7), (35, 18, 4), (35, 28, 2)):
            f = blank(72)
            # varre os pixels (e não os pontos girados) para não deixar furos nas diagonais
            for y in range(72):
                for x in range(72):
                    dx, dy = x - 36, y - 36
                    along = dx * math.cos(rad) + dy * math.sin(rad)
                    across = abs(dy * math.cos(rad) - dx * math.sin(rad))
                    if not tail <= along <= reach:
                        continue
                    t = (along - tail) / max(1, reach - tail)
                    half = w * math.sin(math.pi * min(.95, .2 + .75 * t))
                    if across <= half:
                        f.putpixel((x, y), cols[0] if across < half * .4 else cols[1] if across < half * .8 else cols[2])
            frames.append(f)
        strip(frames, ROOT / f"fx/{kind}6_{name}.png")
        # 3 varrida larga, 4 giro (anel, igual em todas as direções), 5 corte de cima, 7 golpe ascendente do dash
        wide = [arc(72, ang, a, b, radius - 9 + thin, radius + 4, cols) for a, b, thin in ((-150, -60, 0), (-150, 30, 0), (-110, 150, 3), (-40, 165, 6))]
        strip(wide, ROOT / f"fx/{kind}3_{name}.png")
        ring = [arc(72, 0, -180, b, radius - 6 + thin, radius + 5, cols) for b, thin in ((-90, 0), (0, 0), (100, 2), (180, 5))]
        strip(ring, ROOT / f"fx/{kind}4_{name}.png")
        chop = [arc(72, ang, a, b, radius - 4 + thin, radius + 9, cols) for a, b, thin in ((-12, 12, 0), (-30, 30, 0), (-30, 30, 3), (-26, 26, 6))]
        strip(chop, ROOT / f"fx/{kind}5_{name}.png")
        rr = random.Random(77)
        rise = []
        for n, (a, b, thin) in enumerate(((-30, 30, 0), (-55, 55, 0), (-55, 55, 3), (-40, 40, 6))):
            f = arc(72, ang, a, b, radius - 3 + thin, radius + 9, cols)
            for _ in range(5 + n * 2):
                x, y = 36 + rr.randint(-22, 22), 30 + rr.randint(-14, 10)
                for k in range(rr.randint(3, 7)):
                    put(f, x, y - k - n * 3, cols[1] if k else cols[0])
            rise.append(f)
        strip(rise, ROOT / f"fx/{kind}7_{name}.png")


def light_sword():
    """Espada de luz em voo: 8 direções (0,45,..315 graus, a de viagem), ponta no centro da célula de 48x48."""
    out = []
    for k in range(8):
        th = math.radians(k * 45)
        f = blank(48)
        for y in range(48):
            for x in range(48):
                dx, dy = x + .5 - 24, y + .5 - 24
                back = -(dx * math.cos(th) + dy * math.sin(th))
                side = abs(-dx * math.sin(th) + dy * math.cos(th))
                if 0 <= back <= 17:
                    half = 1.6 * min(1, (17 - back) / 3 + .3) if back > 1 else .9
                    if side <= half:
                        f.putpixel((x, y), CORE if side < half * .5 else T3)
                    elif side <= half + 1 and back > 1:
                        f.putpixel((x, y), T2)
                elif 17 < back <= 18.5 and side <= 4.2:
                    f.putpixel((x, y), GOLD)
                elif 18.5 < back <= 23 and side <= 1.2:
                    f.putpixel((x, y), T1)
                elif 23 < back <= 24 + 9 and side <= .7 and (int(back) % 2):
                    f.putpixel((x, y), T2)
        out.append(f)
    return out


strip(light_sword(), ROOT / "fx/sword_light.png")


def burst(size, frames, cols, rays, seed, ring=False):
    """Impacto: clarão em estrela que abre e vira faíscas."""
    r = random.Random(seed)
    angs = [i * 2 * math.pi / rays + r.uniform(-.25, .25) for i in range(rays)]
    out = []
    c = size / 2
    for i in range(frames):
        t = i / (frames - 1)
        f = blank(size)
        d = ImageDraw.Draw(f)
        if i < 2:
            rad = size * (.14 + .1 * i)
            d.ellipse([c - rad, c - rad, c + rad, c + rad], fill=cols[1])
            d.ellipse([c - rad * .6, c - rad * .6, c + rad * .6, c + rad * .6], fill=cols[0])
        for k, a in enumerate(angs):
            far = size * (.2 + .29 * min(1, t * 1.6)) * (1 if k % 2 == 0 else .7)
            near = far * (.15 + .75 * t)
            for s in range(int(near), int(far) + 1):
                col = cols[0] if s > far - 2 else cols[1] if s > (near + far) / 2 else cols[2]
                x, y = c + math.cos(a) * s, c + math.sin(a) * s
                put(f, x, y, col)
                if t < .5:
                    put(f, x + 1, y, col)
        if ring and 0 < i < frames - 1:
            rad = size * (.18 + .3 * t)
            d.ellipse([c - rad, c - rad * .55, c + rad, c + rad * .55], outline=cols[2 if t > .5 else 1])
        out.append(f)
    return out


strip(burst(32, 5, [CORE, AMBER, (200, 90, 70, 255)], 7, 3), ROOT / "fx/impact.png")
strip(burst(48, 6, [CORE, T3, T2], 10, 8, ring=True), ROOT / "fx/impact_light.png")


def pillar():
    """Pilar de luz que desce do céu: aviso no chão, queda, coluna e dissipação. Base em (32, 112)."""
    r = random.Random(5)
    W, H, gy = 64, 128, 112
    frames = []
    # (largura da coluna, até onde desceu, raio do anel, alfa)
    for i, (w, bottom, ring, alpha) in enumerate([(0, 0, 10, 255), (0, 0, 20, 255), (6, 60, 22, 255), (20, gy, 26, 255),
                                                  (34, gy, 30, 255), (26, gy, 31, 220), (14, gy, 31, 160), (4, gy, 28, 90)]):
        f = blank(W, H)
        d = ImageDraw.Draw(f)
        a = lambda c: c[:3] + (alpha,)
        d.ellipse([32 - ring, gy - ring * .45, 32 + ring, gy + ring * .45], outline=a(T2), width=2)
        d.ellipse([32 - ring * .6, gy - ring * .27, 32 + ring * .6, gy + ring * .27], outline=a(GOLD))
        if w:
            for k, (scale, col) in enumerate(((1, T1[:3] + (min(alpha, 150),)), (.72, a(T2)), (.46, a(T3)), (.22, a(CORE)))):
                hw = w * scale / 2
                d.rectangle([32 - hw, 0, 32 + hw, bottom], fill=col)
                d.ellipse([32 - hw, bottom - hw * .45, 32 + hw, bottom + hw * .45], fill=col)
        for _ in range(14 if i >= 3 else 4):  # fagulhas subindo
            x = 32 + r.uniform(-ring, ring)
            y = gy - r.uniform(0, 10 + i * 9)
            d.line([x, y, x, y - r.randint(1, 3)], fill=a(r.choice((GOLD, T3, CORE))))
        frames.append(f)
    return frames


strip(pillar(), ROOT / "fx/pillar.png")


def dust():
    frames = []
    for i, rad in enumerate((3, 5, 6, 7)):
        f = blank(32)
        d = ImageDraw.Draw(f)
        for k, (dx, dy) in enumerate(((-6, 2), (2, 0), (8, 3))):
            rr = max(1, rad - k % 2 - (i == 3) * 3)
            x, y = 16 + dx * (1 + i * .25), 20 + dy - i
            d.ellipse([x - rr, y - rr * .7, x + rr, y + rr * .7], fill=(207, 190, 170, 220 - i * 50))
        frames.append(f)
    return frames


strip(dust(), ROOT / "fx/dust.png")


def aura():
    """Fagulhas de luz em volta do personagem enquanto a katana está imbuída."""
    r = random.Random(11)
    seeds = [(r.uniform(-15, 15), r.uniform(0, 40), r.choice((T2, T3, GOLD))) for _ in range(16)]
    frames = []
    for i in range(6):
        f = blank(64)
        for x, y, col in seeds:
            yy = 56 - (y + i * 40 / 6) % 40
            put(f, 32 + x, yy, col)
            put(f, 32 + x, yy + 1, col[:3] + (150,))
        frames.append(f)
    return frames


strip(aura(), ROOT / "fx/aura.png")


# ---------- slime: 32x32, base em y=28 ----------
SL = [(35, 74, 70, 255), (58, 128, 104, 255), (96, 172, 128, 255), (150, 214, 160, 255), (228, 255, 224, 255)]


def slime(rx, ry, lift=0, flash=False, eyes=True):
    f = blank(32)
    cx, base = 16, 28 - lift
    for y in range(32):
        for x in range(32):
            dx = (x + .5 - cx) / rx
            h = (base - (y + .5)) / ry  # 0 no chão, ~2 no topo
            if h < 0 or dx * dx + max(0, h - .75) ** 2 / 1.5625 > 1 or h > 2:
                continue
            lit = -dx * .5 + (h - .8) * .7
            f.putpixel((x, y), SL[3] if lit > .45 else SL[2] if lit > -.25 else SL[1])
    src = f.copy()
    for y in range(32):
        for x in range(32):
            if src.getpixel((x, y))[3] == 0:
                if any(0 <= nx < 32 and 0 <= ny < 32 and src.getpixel((nx, ny))[3] for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))):
                    f.putpixel((x, y), INK)
    top = base - int(ry * 1.75)
    put(f, cx - rx * .45, top + 3, SL[4]), put(f, cx - rx * .45 + 1, top + 3, SL[4]), put(f, cx - rx * .45, top + 4, SL[4])
    if eyes:
        ey = base - int(ry * .9)
        for ex in (cx - 4, cx + 3):
            for k in range(3):
                put(f, ex, ey + k, INK), put(f, ex + 1, ey + k, INK)
            put(f, ex, ey, WHITE)
    if flash:
        for y in range(32):
            for x in range(32):
                p = f.getpixel((x, y))
                if p[3] and p != INK:
                    f.putpixel((x, y), WHITE)
    return f


# 0-3 parado, 4-9 pulo, 10-11 atingido, 12-16 morte
frames = [slime(10, 8), slime(11, 7), slime(10, 8), slime(9, 9)]
frames += [slime(12, 6), slime(8, 10, 2), slime(8, 10, 7), slime(9, 9, 8), slime(9, 9, 4), slime(13, 6)]
frames += [slime(12, 6, flash=True, eyes=False), slime(8, 10)]
frames += [slime(12, 7, flash=True, eyes=False), slime(13, 5, eyes=False), slime(14, 3, eyes=False)]
for i, spread in enumerate((9, 13)):  # gotas
    f = blank(32)
    d = ImageDraw.Draw(f)
    for k in range(6):
        a = math.pi * (1 + k / 5)
        x, y = 16 + math.cos(a) * spread, 26 + math.sin(a) * spread * .6 + i * 3
        d.ellipse([x - 2 + i, y - 2 + i, x + 1, y + 1], fill=SL[2], outline=INK if i == 0 else None)
    d.ellipse([16 - 10, 25, 16 + 10, 29], fill=SL[1][:3] + (170 - i * 90,))
    frames.append(f)
strip(frames, ROOT / "enemies/slime.png")
print("ok")
