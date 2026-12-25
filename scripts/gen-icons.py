#!/usr/bin/env python3
"""Generate NiceIME application icons (PNG / ICO / ICNS) with Pillow.

Usage: python3 scripts/gen-icons.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "src-tauri" / "icons"
OUT.mkdir(parents=True, exist_ok=True)

SERIF_BOLD = "/usr/share/fonts/opentype/noto/NotoSerifCJK-Bold.ttc"
FALLBACKS = [
    "/usr/share/fonts/truetype/noto/NotoSerifCJK-Bold.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
]

INK_TOP = (26, 45, 38)
INK_BOTTOM = (14, 26, 22)
PAPER = (243, 239, 230)
TERRACOTTA = (198, 90, 63)
JADE = (127, 176, 155)


def font(size: int) -> ImageFont.FreeTypeFont:
    for path in [SERIF_BOLD, *FALLBACKS]:
        if Path(path).exists():
            # index 2 is the Simplified Chinese face in Noto CJK collections.
            for index in (2, 0):
                try:
                    return ImageFont.truetype(path, size, index=index)
                except Exception:
                    continue
    return ImageFont.load_default()


def render(size: int = 1024) -> Image.Image:
    scale = size / 1024.0
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))

    # Vertical gradient backdrop.
    grad = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = grad.load()
    for y in range(size):
        t = y / max(size - 1, 1)
        r = int(INK_TOP[0] * (1 - t) + INK_BOTTOM[0] * t)
        g = int(INK_TOP[1] * (1 - t) + INK_BOTTOM[1] * t)
        b = int(INK_TOP[2] * (1 - t) + INK_BOTTOM[2] * t)
        for x in range(size):
            px[x, y] = (r, g, b, 255)

    # Rounded square mask.
    radius = int(220 * scale)
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=255)
    img.alpha_composite(Image.composite(grad, Image.new("RGBA", (size, size), (0, 0, 0, 0)), mask))

    draw = ImageDraw.Draw(img)

    # Inner hairline border.
    inset = int(34 * scale)
    draw.rounded_rectangle(
        [inset, inset, size - 1 - inset, size - 1 - inset],
        radius=int(radius * 0.82),
        outline=(243, 239, 230, 38),
        width=max(2, int(5 * scale)),
    )

    # Subtle warm glow behind the glyph.
    glow = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse(
        [int(size * 0.18), int(size * 0.10), int(size * 0.82), int(size * 0.74)],
        fill=(243, 239, 230, 20),
    )
    glow = glow.filter(ImageFilter.GaussianBlur(int(40 * scale)))
    glow.putalpha(Image.composite(glow.split()[3], Image.new("L", (size, size), 0), mask))
    img.alpha_composite(glow)

    # Main glyph 拼.
    glyph = "拼"
    f = font(int(600 * scale))
    bbox = draw.textbbox((0, 0), glyph, font=f)
    gw = bbox[2] - bbox[0]
    gh = bbox[3] - bbox[1]
    gx = (size - gw) / 2 - bbox[0]
    gy = int(size * 0.47) - gh / 2 - bbox[1]
    # Soft shadow for depth.
    shadow = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.text((gx + 10 * scale, gy + 16 * scale), glyph, font=f, fill=(0, 0, 0, 110))
    shadow = shadow.filter(ImageFilter.GaussianBlur(int(14 * scale)))
    img.alpha_composite(Image.composite(shadow, Image.new("RGBA", (size, size), (0, 0, 0, 0)), mask))
    draw = ImageDraw.Draw(img)
    draw.text((gx, gy), glyph, font=f, fill=PAPER + (255,))

    # Terracotta seal bar + jade dot under the glyph.
    bar_w = int(300 * scale)
    bar_h = int(34 * scale)
    bar_x = (size - bar_w) // 2
    bar_y = int(size * 0.795)
    draw.rounded_rectangle(
        [bar_x, bar_y, bar_x + bar_w, bar_y + bar_h],
        radius=bar_h // 2,
        fill=TERRACOTTA + (255,),
    )
    dot_r = int(17 * scale)
    dot_cx = bar_x + bar_w + int(46 * scale)
    dot_cy = bar_y + bar_h // 2
    draw.ellipse(
        [dot_cx - dot_r, dot_cy - dot_r, dot_cx + dot_r, dot_cy + dot_r],
        fill=JADE + (255,),
    )

    return img


def main() -> None:
    base = render(1024)
    for name, size in [
        ("32x32.png", 32),
        ("128x128.png", 128),
        ("128x128@2x.png", 256),
        ("icon.png", 512),
        ("Square30x30Logo.png", 30),
        ("Square44x44Logo.png", 44),
        ("Square71x71Logo.png", 71),
        ("Square89x89Logo.png", 89),
        ("Square107x107Logo.png", 107),
        ("Square142x142Logo.png", 142),
        ("Square150x150Logo.png", 150),
        ("Square284x284Logo.png", 284),
        ("Square310x310Logo.png", 310),
        ("StoreLogo.png", 50),
    ]:
        base.resize((size, size), Image.LANCZOS).save(OUT / name)
    base.save(
        OUT / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    try:
        base.save(OUT / "icon.icns", format="ICNS")
    except Exception as exc:  # pragma: no cover - platform dependent
        print(f"warning: could not write icon.icns: {exc}")
    print(f"icons written to {OUT}")


if __name__ == "__main__":
    main()
