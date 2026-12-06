#!/usr/bin/env python3
"""Generates Pipette's artwork: the template tray glyph and the app icon.

    python3 scripts/make_assets.py

Writes assets/tray.png (18 px), assets/tray@2x.png (36 px), Resources/AppIcon.png (1024 px) and
Resources/AppIcon.icns (via iconutil). Needs Pillow and macOS's iconutil.
"""

import math
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SUPERSAMPLE = 8

# The eyedropper in an 18 x 18 design space (y points down), tip at the lower left.
TIP = ((2.2, 15.8), (6.0, 12.0), 1.2)  # needle
BARREL = ((6.0, 12.0), (10.6, 7.4), 2.5)
COLLAR = ((10.2, 7.8), (11.4, 6.6), 4.6)
BULB = ((13.6, 4.4), 2.5)


def segment(draw, p0, p1, width, scale, origin, round_caps):
    """A thick line from p0 to p1 as a filled polygon, optionally with round ends."""
    (x0, y0), (x1, y1) = p0, p1
    dx, dy = x1 - x0, y1 - y0
    length = math.hypot(dx, dy)
    nx, ny = -dy / length * width / 2, dx / length * width / 2
    pts = [
        (x0 + nx, y0 + ny),
        (x1 + nx, y1 + ny),
        (x1 - nx, y1 - ny),
        (x0 - nx, y0 - ny),
    ]
    draw.polygon(
        [(origin[0] + x * scale, origin[1] + y * scale) for x, y in pts], fill=255
    )
    if round_caps:
        for cx, cy in (p0, p1):
            circle(draw, (cx, cy), width / 2, scale, origin)


def circle(draw, center, radius, scale, origin):
    cx, cy = origin[0] + center[0] * scale, origin[1] + center[1] * scale
    r = radius * scale
    draw.ellipse([cx - r, cy - r, cx + r, cy + r], fill=255)


def glyph_mask(size, scale, origin):
    """The eyedropper as an L-mode coverage mask, `size` px square, antialiased."""
    big = Image.new("L", (size * SUPERSAMPLE, size * SUPERSAMPLE), 0)
    draw = ImageDraw.Draw(big)
    s = scale * SUPERSAMPLE
    o = (origin[0] * SUPERSAMPLE, origin[1] * SUPERSAMPLE)
    segment(draw, TIP[0], TIP[1], TIP[2], s, o, True)
    segment(draw, BARREL[0], BARREL[1], BARREL[2], s, o, True)
    segment(draw, COLLAR[0], COLLAR[1], COLLAR[2], s, o, False)
    circle(draw, BULB[0], BULB[1], s, o)
    return big.resize((size, size), Image.LANCZOS)


def tray_icon(px):
    """A black glyph on transparent: macOS tints template images itself."""
    mask = glyph_mask(px, px / 18, (0, 0))
    img = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    img.putalpha(mask)
    return img


def app_icon(px=1024):
    # Rounded square with a diagonal gradient, macOS-style margins.
    inset = round(px * 0.098)
    body = px - 2 * inset
    corner = round(body * 0.2237)
    shape = Image.new("L", (px * 2, px * 2), 0)
    ImageDraw.Draw(shape).rounded_rectangle(
        [inset * 2, inset * 2, (px - inset) * 2 - 1, (px - inset) * 2 - 1],
        radius=corner * 2,
        fill=255,
    )
    shape = shape.resize((px, px), Image.LANCZOS)

    top, bottom = (255, 138, 76), (216, 52, 120)
    ramp = (
        Image.linear_gradient("L")
        .resize((px, px))
        .rotate(45, resample=Image.BICUBIC, expand=False)
    )
    ramp = ImageChops.add(ramp, Image.new("L", (px, px), 0))
    gradient = Image.composite(
        Image.new("RGB", (px, px), bottom), Image.new("RGB", (px, px), top), ramp
    )

    icon = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    icon.paste(gradient, (0, 0), shape)

    # White glyph, centred, over a soft shadow.
    scale = px * 0.036
    origin = (px / 2 - 9.15 * scale, px / 2 - 9.0 * scale)
    mask = glyph_mask(px, scale, origin)
    shadow = Image.new("RGBA", (px, px), (60, 10, 40, 0))
    shadow.putalpha(
        mask.point(lambda v: v * 0.45).filter(ImageFilter.GaussianBlur(px * 0.012))
    )
    shadow = ImageChops.offset(shadow, 0, round(px * 0.012))
    icon = Image.alpha_composite(icon, shadow)
    white = Image.new("RGBA", (px, px), (255, 255, 255, 0))
    white.putalpha(mask)
    return Image.alpha_composite(icon, white)


def write_icns(master, out):
    with tempfile.TemporaryDirectory() as tmp:
        iconset = Path(tmp) / "AppIcon.iconset"
        iconset.mkdir()
        for size in (16, 32, 128, 256, 512):
            master.resize((size, size), Image.LANCZOS).save(
                iconset / f"icon_{size}x{size}.png"
            )
            master.resize((size * 2, size * 2), Image.LANCZOS).save(
                iconset / f"icon_{size}x{size}@2x.png"
            )
        subprocess.run(
            ["iconutil", "-c", "icns", str(iconset), "-o", str(out)], check=True
        )


def main():
    (ROOT / "assets").mkdir(exist_ok=True)
    (ROOT / "Resources").mkdir(exist_ok=True)
    tray_icon(18).save(ROOT / "assets/tray.png")
    tray_icon(36).save(ROOT / "assets/tray@2x.png")
    master = app_icon()
    master.save(ROOT / "Resources/AppIcon.png")
    write_icns(master, ROOT / "Resources/AppIcon.icns")
    print(
        "wrote assets/tray.png, assets/tray@2x.png, Resources/AppIcon.png, Resources/AppIcon.icns"
    )


if __name__ == "__main__":
    main()
