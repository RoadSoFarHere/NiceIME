#!/usr/bin/env python3
"""Render README theme previews from the Rust theme presets.

Parses `crates/niceime-core/src/skin.rs` (single source of truth) and draws a
candidate-window mockup for every theme, plus a 3x4 showcase sheet:

    docs/themes/<id>.png   one image per theme
    docs/themes/showcase.png  all 12 themes on one sheet

Requires Pillow and Noto Sans CJK fonts (`fonts-noto-cjk`).
"""

from __future__ import annotations

import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
SKIN_RS = ROOT / "crates/niceime-core/src/skin.rs"
OUT_DIR = ROOT / "docs/themes"

NOTO_DIR = Path("/usr/share/fonts/opentype/noto")
NOTO_REGULAR = NOTO_DIR / "NotoSansCJK-Regular.ttc"
NOTO_MEDIUM = NOTO_DIR / "NotoSansCJK-Medium.ttc"
NOTO_BOLD = NOTO_DIR / "NotoSansCJK-Bold.ttc"
DEJAVU_MONO = Path("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf")

SS = 2  # supersampling factor for crisp text / corners

CANDIDATES = ["你好", "你号", "拟好"]
ACTIVE_INDEX = 0
PAGE_LABEL = "第 1 页"
FOOT_LEFT = "NiceIME · Rime"

PREVIEW_W, PREVIEW_H = 520, 170
LIGHT_BACKDROP = "#EFEBE2"
DARK_BACKDROP = "#0E1513"


def hex_to_rgb(value: str) -> tuple[int, int, int]:
    value = value.lstrip("#")
    return tuple(int(value[i : i + 2], 16) for i in (0, 2, 4))


def rgba(value: str, fallback=(0, 0, 0, 0.25)) -> tuple[int, int, int, int]:
    m = re.match(r"rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+))?\s*\)", value)
    if not m:
        return tuple(int(c * 255) for c in fallback[:3]) + (int(fallback[3] * 255),)
    r, g, b = (int(float(m.group(i))) for i in (1, 2, 3))
    a = float(m.group(4)) if m.group(4) is not None else 1.0
    return (r, g, b, int(round(a * 255)))


def parse_themes() -> list[dict]:
    text = SKIN_RS.read_text(encoding="utf-8")
    pattern = re.compile(
        r'preset\(\s*"(?P<id>[^"]+)"\s*,\s*"(?P<name>[^"]+)"\s*,\s*"(?P<subtitle>[^"]+)"\s*,'
        r"\s*(?P<dark>true|false)\s*,\s*ThemeTokens\s*\{(?P<body>.*?)\}\s*,?\s*\)",
        re.S,
    )
    themes = []
    for m in pattern.finditer(text):
        tokens = dict(re.findall(r'(\w+):\s*"([^"]+)"', m.group("body")))
        tokens.pop("ibus_scheme", None)
        themes.append(
            {
                "id": m.group("id"),
                "name": m.group("name"),
                "subtitle": m.group("subtitle"),
                "dark": m.group("dark") == "true",
                "tokens": tokens,
            }
        )
    if len(themes) != 12:
        raise SystemExit(f"expected 12 theme presets in skin.rs, parsed {len(themes)}")
    return themes


def pick_sc_face(path: Path) -> int:
    for index in range(12):
        try:
            font = ImageFont.truetype(str(path), 16, index=index)
        except OSError:
            break
        family = font.getname()[0]
        if "SC" in family:
            return index
    return 0


SC_INDEX: dict[Path, int] = {}


def font(path: Path, size: float):
    if path == DEJAVU_MONO and not path.is_file():
        path = NOTO_REGULAR
    if path not in SC_INDEX:
        SC_INDEX[path] = pick_sc_face(path) if str(path).endswith(".ttc") else 0
    return ImageFont.truetype(str(path), int(round(size * SS)), index=SC_INDEX[path])


def draw_theme(theme: dict) -> Image.Image:
    t = theme["tokens"]
    backdrop = DARK_BACKDROP if theme["dark"] else LIGHT_BACKDROP
    img = Image.new("RGB", (PREVIEW_W * SS, PREVIEW_H * SS), backdrop)
    draw = ImageDraw.Draw(img)

    f_word = font(NOTO_MEDIUM, 15)
    f_index = font(DEJAVU_MONO if DEJAVU_MONO.is_file() else NOTO_MEDIUM, 10.5)
    f_foot = font(NOTO_REGULAR, 9.5)
    f_foot_right = font(NOTO_REGULAR, 9.5)

    # ---- measure the panel ------------------------------------------------
    pad_x, pad_y = 10, 8
    gap = 7
    chip_pad = (8, 4, 9, 4)  # left, top, right, bottom
    chip_gap = 6
    index_w = f_index.getlength("1") + 2

    def chip_width(word: str) -> float:
        return chip_pad[0] + index_w + chip_gap + f_word.getlength(word) + chip_pad[2]

    row_w = sum(chip_width(w) for w in CANDIDATES) + 4 * (len(CANDIDATES) - 1)
    row_h = chip_pad[1] + f_word.getbbox("你好")[3] + chip_pad[3] + 2
    foot_h = 1 + 6 + 15
    panel_w = max(300, int(row_w + pad_x * 2))
    panel_h = int(pad_y * 2 + row_h + gap + foot_h)

    px = int((PREVIEW_W - panel_w) / 2) * SS
    py = int((PREVIEW_H - panel_h) / 2 - 3) * SS
    pw, ph = panel_w * SS, panel_h * SS
    radius = 8 * SS

    # ---- shadow -----------------------------------------------------------
    shadow = Image.new("RGBA", img.size, (0, 0, 0, 0))
    sdraw = ImageDraw.Draw(shadow)
    sr, sg, sb, sa = rgba(t["shadow"])
    sdraw.rounded_rectangle(
        [px + 2 * SS, py + 8 * SS, px + pw - 2 * SS, py + ph + 8 * SS],
        radius=radius,
        fill=(sr, sg, sb, min(255, int(sa * 1.35))),
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(9 * SS))
    img.paste(shadow, (0, 0), shadow)
    draw = ImageDraw.Draw(img)

    # ---- panel ------------------------------------------------------------
    draw.rounded_rectangle(
        [px, py, px + pw, py + ph],
        radius=radius,
        fill=hex_to_rgb(t["background"]),
        outline=hex_to_rgb(t["border"]),
        width=SS,
    )

    # ---- candidate row ----------------------------------------------------
    x = px + pad_x * SS
    y = py + pad_y * SS
    text_rgb = hex_to_rgb(t["text"])
    muted_rgb = hex_to_rgb(t["muted"])
    hl_bg = hex_to_rgb(t["highlight_bg"])
    hl_text = hex_to_rgb(t["highlight_text"])
    for i, word in enumerate(CANDIDATES):
        active = i == ACTIVE_INDEX
        cw = int(chip_width(word) * SS)
        color = hl_text if active else text_rgb
        idx_color = hl_text if active else muted_rgb
        if active:
            draw.rounded_rectangle([x, y, x + cw, y + row_h * SS], radius=4 * SS, fill=hl_bg)
        mid_y = y + (row_h * SS) / 2
        ix = x + chip_pad[0] * SS
        draw.text((ix + index_w * SS, mid_y), str(i + 1), font=f_index, fill=idx_color, anchor="rm")
        draw.text(
            (ix + (index_w + chip_gap) * SS, mid_y),
            word,
            font=f_word,
            fill=color,
            anchor="lm",
        )
        x += cw + 4 * SS

    # ---- footer -----------------------------------------------------------
    foot_top = py + ph - foot_h * SS
    page_rgb = hex_to_rgb(t["page"])
    draw.line(
        [px + pad_x * SS, foot_top, px + pw - pad_x * SS, foot_top],
        fill=hex_to_rgb(t["border"]),
        width=SS,
    )
    foot_mid = foot_top + (1 + 6) * SS + 7 * SS
    draw.text((px + pad_x * SS, foot_mid), FOOT_LEFT, font=f_foot, fill=page_rgb, anchor="lm")
    draw.text(
        (px + pw - pad_x * SS, foot_mid),
        PAGE_LABEL,
        font=f_foot_right,
        fill=page_rgb,
        anchor="rm",
    )

    return img.resize((PREVIEW_W, PREVIEW_H), Image.LANCZOS)


def draw_showcase(themes: list[dict], previews: dict[str, Image.Image]) -> Image.Image:
    cols = 3
    cell_w = PREVIEW_W
    cell_h = PREVIEW_H + 58
    gap_x, gap_y = 18, 14
    pad = 26
    rows = (len(themes) + cols - 1) // cols
    sheet_w = pad * 2 + cols * cell_w + (cols - 1) * gap_x
    sheet_h = pad * 2 + rows * cell_h + (rows - 1) * gap_y

    sheet = Image.new("RGB", (sheet_w * SS, sheet_h * SS), "#F4F1E9")
    draw = ImageDraw.Draw(sheet)
    f_name = ImageFont.truetype(str(NOTO_BOLD), 17 * SS, index=pick_sc_face(NOTO_BOLD))
    f_sub = ImageFont.truetype(str(NOTO_REGULAR), 11.5 * SS, index=pick_sc_face(NOTO_REGULAR))
    f_tag = ImageFont.truetype(str(DEJAVU_MONO), 9 * SS) if DEJAVU_MONO.is_file() else f_sub

    for i, theme in enumerate(themes):
        col, row = i % cols, i // cols
        cx = pad + col * (cell_w + gap_x)
        cy = pad + row * (cell_h + gap_y)
        card = previews[theme["id"]].resize((cell_w * SS, PREVIEW_H * SS), Image.LANCZOS)
        mask = Image.new("L", card.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, card.size[0], card.size[1]], radius=10 * SS, fill=255)
        sheet.paste(card, (cx * SS, cy * SS), mask)

        cap_y = (cy + PREVIEW_H + 11) * SS
        name = theme["name"]
        draw.text((cx * SS + 2 * SS, cap_y), name, font=f_name, fill="#2A2620")
        name_w = f_name.getlength(name)
        tag = "DARK" if theme["dark"] else "LIGHT"
        tag_w = f_tag.getlength(tag)
        tag_x = cx * SS + 2 * SS + name_w + 10 * SS
        tag_y = cap_y + 3 * SS
        draw.rounded_rectangle(
            [tag_x - 5 * SS, tag_y, tag_x + tag_w + 5 * SS, tag_y + 13 * SS],
            radius=4 * SS,
            fill="#2F3B36" if theme["dark"] else "#E2DACB",
        )
        draw.text(
            (tag_x, tag_y + 6.5 * SS),
            tag,
            font=f_tag,
            fill="#F2EDE1" if theme["dark"] else "#6E5E45",
            anchor="lm",
        )
        draw.text((cx * SS + 2 * SS, cap_y + 23 * SS), theme["subtitle"], font=f_sub, fill="#7A7266")

    return sheet.resize((sheet_w, sheet_h), Image.LANCZOS)


def main() -> None:
    themes = parse_themes()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    previews = {}
    for theme in themes:
        img = draw_theme(theme)
        previews[theme["id"]] = img
        img.save(OUT_DIR / f"{theme['id']}.png", optimize=True)
        print(f"wrote docs/themes/{theme['id']}.png")
    showcase = draw_showcase(themes, previews)
    showcase.save(OUT_DIR / "showcase.png", optimize=True)
    print("wrote docs/themes/showcase.png")


if __name__ == "__main__":
    main()
