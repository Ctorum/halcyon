#!/usr/bin/env python3
"""Fonte do pdrop (assets/font/font.png, 16 colunas de 6x11) com contorno, em células de 8x13."""
from pathlib import Path
from PIL import Image

D = Path(__file__).resolve().parent.parent / "assets/font"
src = Image.open(D / "font.png").convert("RGBA")
cols, rows = src.width // 6, src.height // 11
out = Image.new("RGBA", (cols * 8, rows * 13))
for j in range(rows):
    for i in range(cols):
        cell = Image.new("RGBA", (8, 13))
        on = {(x + 1, y + 1) for x in range(6) for y in range(11) if src.getpixel((i * 6 + x, j * 11 + y))[3] >= 128}
        for x, y in on:
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    if (x + dx, y + dy) not in on:
                        cell.putpixel((x + dx, y + dy), (26, 20, 38, 255))
        for p in on:
            cell.putpixel(p, (255, 255, 255, 255))
        out.paste(cell, (i * 8, j * 13))
out.save(D / "damage.png")
print(out.size)
