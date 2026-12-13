#!/usr/bin/env python3
"""Paint target/snap/*.tsv cell dumps to PNG. Braille, blocks and box lines are drawn
geometrically (as kitty does); everything else uses a monospace font.
usage: snap2png.py FONT.ttf SNAPDIR"""
import sys, pathlib
from PIL import Image, ImageDraw, ImageFont

CW, CH = 10, 20
font = ImageFont.truetype(sys.argv[1], 16)
BRAILLE = [(0, 0, 0x01), (0, 1, 0x02), (0, 2, 0x04), (1, 0, 0x08), (1, 1, 0x10), (1, 2, 0x20), (0, 3, 0x40), (1, 3, 0x80)]
LEFT8 = "▏▎▍▌▋▊▉█"
BOX = {  # (left, right, up, down) line arms; 2 = double
    "─": (1, 1, 0, 0), "│": (0, 0, 1, 1), "┌": (0, 1, 0, 1), "┐": (1, 0, 0, 1), "└": (0, 1, 1, 0),
    "┘": (1, 0, 1, 0), "┬": (1, 1, 0, 1), "═": (2, 2, 0, 0), "‾": None,
}

def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))

def cell(d, x, y, ch, fg, bg):
    px, py = x * CW, y * CH
    o = ord(ch) if len(ch) == 1 else 0
    if 0x2800 <= o <= 0x28FF:
        bits = o - 0x2800
        for dx, dy, m in BRAILLE:
            if bits & m:
                cx, cy = px + CW * (0.3 + 0.4 * dx), py + CH * (0.14 + 0.24 * dy)
                d.ellipse([cx - 1.4, cy - 1.4, cx + 1.4, cy + 1.4], fill=fg)
    elif ch in LEFT8:
        w = CW * (LEFT8.index(ch) + 1) / 8
        d.rectangle([px, py, px + w - 1, py + CH - 1], fill=fg)
    elif ch == "▀":
        d.rectangle([px, py, px + CW - 1, py + CH / 2 - 1], fill=fg)
    elif ch == "▄":
        d.rectangle([px, py + CH / 2, px + CW - 1, py + CH - 1], fill=fg)
    elif ch == "‾":
        d.line([px, py + 2, px + CW, py + 2], fill=fg)
    elif ch in BOX:
        l, r, u, dn = BOX[ch]
        mx, my = px + CW // 2, py + CH // 2
        for arm, (x0, y0, x1, y1) in ((l, (px, my, mx, my)), (r, (mx, my, px + CW, my)), (u, (mx, py, mx, my)), (dn, (mx, my, mx, py + CH))):
            if arm == 1:
                d.line([x0, y0, x1, y1], fill=fg)
            elif arm == 2:
                d.line([x0, y0 - 2, x1, y1 - 2], fill=fg)
                d.line([x0, y0 + 2, x1, y1 + 2], fill=fg)
    elif ch.strip():
        d.text((px, py + 1), ch, font=font, fill=fg)

for tsv in sorted(pathlib.Path(sys.argv[2]).glob("*.tsv")):
    rows = [l.split("\t") for l in tsv.read_text().splitlines()]
    w = max(int(r[0]) for r in rows) + 1
    h = max(int(r[1]) for r in rows) + 1
    img = Image.new("RGB", (w * CW, h * CH), (0, 0, 0))
    d = ImageDraw.Draw(img)
    for x, y, ch, fg, bg in rows:  # pass 1: backgrounds
        d.rectangle([int(x) * CW, int(y) * CH, int(x) * CW + CW - 1, int(y) * CH + CH - 1], fill=rgb(bg))
    ppm = tsv.with_suffix(".ppm")
    if ppm.exists():  # kitty z=-1: image above cell backgrounds, below glyphs
        cx, cy = map(int, tsv.with_suffix(".pos").read_text().split())
        layer = Image.open(ppm)
        img.paste(layer, (cx * CW, cy * CH), layer.convert("L").point(lambda v: 255 if v else 0))
    for x, y, ch, fg, bg in rows:  # pass 2: glyphs only
        if ch.strip():
            cell(d, int(x), int(y), ch, rgb(fg), rgb(bg))
    img.save(tsv.with_suffix(".png"))
    print(tsv.with_suffix(".png"))
