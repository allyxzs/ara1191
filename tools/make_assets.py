#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Royal-violet crown dashboard: six pillar gems, big index, sliders.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
VIOLET = (124, 58, 237)
MAGENTA = (192, 38, 211)
GOLD = (245, 196, 81)
PILLARS = [("COMMUNICATION", 4.0), ("RESPECT", 4.5), ("BOUNDARIES", 2.5),
           ("TRUST", 3.5), ("AUTONOMY", 4.0), ("REPAIR", 2.0)]


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def gem_color(v):
    return MAGENTA if v >= 4 else VIOLET if v >= 3 else GOLD


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (18, 5, 31))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(18 + 26 * y / H), int(5 + 8 * y / H), int(31 + 40 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=VIOLET + (70,))
    d.ellipse([820, 420, 1380, 920], fill=MAGENTA + (45,))
    # top pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1191 · Healthy Relationships", font=font(25, True), fill=(245, 240, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=VIOLET if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(255, 255, 255) if i == 0 else (230, 220, 250))
    # crown card (left)
    d.rounded_rectangle([48, 130, 580, 700], 32, fill=(255, 255, 255, 16), outline=(255, 255, 255, 50), width=2)
    cx, cy, s = 314, 300, 1.0
    crown = [(cx - 200, cy + 70), (cx - 215, cy - 90), (cx - 95, cy - 10),
             (cx, cy - 140), (cx + 95, cy - 10), (cx + 215, cy - 90), (cx + 200, cy + 70)]
    d.polygon(crown, fill=VIOLET + (90,))
    d.line(crown + [crown[0]], fill=GOLD, width=6, joint="curve")
    d.rounded_rectangle([cx - 200, cy + 70, cx + 200, cy + 96], 12, fill=GOLD)
    for i, (lab, v) in enumerate(PILLARS):
        gx = cx - 165 + i * 66
        gy = cy + 28 + (10 if i % 2 else -8) + int(3 * math.sin(t * 6.28 + i))
        r = 19
        d.ellipse([gx - r, gy - r, gx + r, gy + r], fill=gem_color(v), outline=(255, 255, 255), width=3)
    d.text((cx - 110, 450), "68.4", font=font(96, True), fill=(255, 255, 255))
    d.text((cx - 92, 560), "index /100 · Growing", font=font(24, True), fill=(221, 214, 254))
    d.rounded_rectangle([cx - 215, 605, cx + 215, 660], 27, fill=(168, 85, 247, 70), outline=(168, 85, 247))
    d.text((cx - 195, 621), "strongest Respect · weakest Repair", font=font(18, True), fill=(245, 240, 255))
    # sliders card (right)
    d.rounded_rectangle([612, 130, 1152, 700], 32, fill=(255, 255, 255, 16), outline=(255, 255, 255, 50), width=2)
    d.text((644, 156), "Score the six pillars", font=font(28, True), fill=(255, 255, 255))
    for i, (lab, v) in enumerate(PILLARS):
        y = 222 + i * 68
        d.text((644, y), lab, font=font(19, True), fill=(237, 233, 254))
        d.text((1072, y - 4), f"{v:.1f}", font=font(24, True), fill=GOLD)
        d.rounded_rectangle([644, y + 32, 1120, y + 46], 7, fill=(255, 255, 255, 35))
        w = 476 * v / 5 * (0.82 + 0.18 * t)
        d.rounded_rectangle([644, y + 32, 644 + w, y + 46], 7, fill=gem_color(v))
        hx = 644 + 476 * v / 5
        d.ellipse([hx - 13, y + 26, hx + 13, y + 52], fill=(255, 255, 255), outline=VIOLET, width=3)
    d.rounded_rectangle([644, 640, 1120, 692], 26, fill=VIOLET)
    d.text((852, 654), "Evaluate", font=font(24, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
