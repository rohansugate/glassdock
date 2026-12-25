#!/usr/bin/env python3
"""Generate the GlassDock app icon: icon_1024_transparent.png and app_icon.ico."""
from PIL import Image, ImageDraw, ImageFilter

S = 1024
SS = 2
W = S * SS


def vertical_gradient(size, top, bottom):
    w, h = size
    base = Image.new("RGB", (1, h))
    px = base.load()
    for y in range(h):
        t = y / (h - 1)
        px[0, y] = tuple(int(top[i] * (1 - t) + bottom[i] * t) for i in range(3))
    return base.resize((w, h))


# Rounded-square tile with deep indigo gradient
mask = Image.new("L", (W, W), 0)
ImageDraw.Draw(mask).rounded_rectangle([0, 0, W - 1, W - 1], radius=int(0.235 * W), fill=255)
img = vertical_gradient((W, W), (16, 20, 52), (52, 34, 140)).convert("RGBA")

# Aurora glows
glow = Image.new("RGBA", (W, W), (0, 0, 0, 0))
gd = ImageDraw.Draw(glow)
gd.ellipse([int(-0.15 * W), int(0.45 * W), int(0.55 * W), int(1.15 * W)], fill=(40, 160, 255, 150))
gd.ellipse([int(0.45 * W), int(-0.15 * W), int(1.15 * W), int(0.55 * W)], fill=(190, 70, 255, 120))
glow = glow.filter(ImageFilter.GaussianBlur(int(0.09 * W)))
img.alpha_composite(glow)
img.putalpha(mask)

# Rim highlight
rim = Image.new("RGBA", (W, W), (0, 0, 0, 0))
m = int(0.014 * W)
ImageDraw.Draw(rim).rounded_rectangle(
    [m, m, W - 1 - m, W - 1 - m],
    radius=int(0.23 * W),
    outline=(255, 255, 255, 80),
    width=int(0.008 * W),
)
img.alpha_composite(rim)

draw = ImageDraw.Draw(img)

# Top notch pill with a cyan sensor dot
nx0, nx1 = int(0.265 * W), int(0.735 * W)
ny0, ny1 = int(0.125 * W), int(0.225 * W)
draw.rounded_rectangle([nx0, ny0, nx1, ny1], radius=int(0.05 * W), fill=(6, 8, 18, 255))
r = int(0.017 * W)
cx, cy = int(0.66 * W), (ny0 + ny1) // 2
draw.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(80, 220, 255, 255))

# Glass dock bar
bx0, bx1 = int(0.115 * W), int(0.885 * W)
by0, by1 = int(0.50 * W), int(0.845 * W)
radius = int(0.115 * W)

shadow = Image.new("RGBA", (W, W), (0, 0, 0, 0))
ImageDraw.Draw(shadow).rounded_rectangle(
    [bx0, by0 + int(0.02 * W), bx1, by1 + int(0.02 * W)], radius=radius, fill=(6, 8, 30, 150)
)
shadow = shadow.filter(ImageFilter.GaussianBlur(int(0.02 * W)))
img.alpha_composite(shadow)

bar_mask = Image.new("L", (W, W), 0)
ImageDraw.Draw(bar_mask).rounded_rectangle([bx0, by0, bx1, by1], radius=radius, fill=255)
bar = vertical_gradient((W, W), (246, 250, 255), (200, 213, 244)).convert("RGBA")
bar.putalpha(bar_mask.point(lambda v: int(v * 0.84)))
img.alpha_composite(bar)

# Five dock app tiles with running dots
colors = [(64, 156, 255), (76, 217, 100), (255, 149, 0), (255, 55, 95), (175, 82, 222)]
n = len(colors)
pad = int(0.055 * W)
gap = int(0.018 * W)
inner_w = (bx1 - bx0) - 2 * pad
cell = (inner_w - gap * (n - 1)) // n
sq_pad = int(0.018 * W)
draw = ImageDraw.Draw(img)
for i, c in enumerate(colors):
    x0 = bx0 + pad + i * (cell + gap) + sq_pad
    x1 = bx0 + pad + i * (cell + gap) + cell - sq_pad
    y0 = by0 + int(0.075 * W)
    y1 = y0 + (x1 - x0)
    draw.rounded_rectangle([x0, y0, x1, y1], radius=int(0.022 * W), fill=c + (255,))
    draw.rounded_rectangle(
        [x0 + int(0.008 * W), y0 + int(0.008 * W), x1 - int(0.008 * W), y0 + int(0.055 * W)],
        radius=int(0.012 * W),
        fill=(255, 255, 255, 70),
    )
    dx = (x0 + x1) // 2
    dy = y0 + (x1 - x0) + int(0.028 * W)
    rr = int(0.008 * W)
    draw.ellipse([dx - rr, dy - rr, dx + rr, dy + rr], fill=(255, 255, 255, 235))

out = img.resize((S, S), Image.LANCZOS)
out.save("app/icon_1024_transparent.png")
out.save(
    "app/app_icon.ico",
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print("wrote app/icon_1024_transparent.png and app/app_icon.ico")
