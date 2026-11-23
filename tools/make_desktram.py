"""يولّد أيقونات DeskTram (نسختان) + الرمز الشفاف + ملف .ico.

يعيد استخدام نفس هوية الأيقونة الأصلية:
  - مربع أزرق بحواف دائرية  #0078D7
  - نافذة بيضاء بشريط عنوان داكن #0058A9 وثلاث نقاط
  - عناصر الحركة/الأسطح بلون #E1EEFA
"""

from __future__ import annotations

import os
import sys

from PIL import Image, ImageDraw

BLUE = (0, 120, 215, 255)
DARK = (0, 88, 169, 255)
WHITE = (255, 255, 255, 255)
SOFT = (225, 238, 250, 255)

BASE = 1024
SS = 2  # supersampling
S = BASE * SS


def rounded(draw: ImageDraw.ImageDraw, box, radius: float, fill) -> None:
    draw.rounded_rectangle(box, radius=radius, fill=fill)


def draw_window(d: ImageDraw.ImageDraw, x0: float, y0: float, x1: float, y1: float, r: float, title_h: float) -> None:
    rounded(d, (x0, y0, x1, y1), r, WHITE)
    rounded(d, (x0, y0, x1, y0 + title_h), r, DARK)
    d.rectangle((x0, y0 + r, x1, y0 + title_h), fill=DARK)
    dot_r = (x1 - x0) * 0.032
    cy = y0 + title_h * 0.5
    for index in range(3):
        cx = x0 + (x1 - x0) * (0.14 + index * 0.085)
        d.ellipse((cx - dot_r, cy - dot_r, cx + dot_r, cy + dot_r), fill=SOFT)


def rail(d: ImageDraw.ImageDraw, x0: float, x1: float, y: float, thickness: float, color) -> None:
    rounded(d, (x0, y, x1, y + thickness), thickness / 2, color)


def tie(d: ImageDraw.ImageDraw, cx: float, y0: float, y1: float, width: float, color) -> None:
    rounded(d, (cx - width / 2, y0, cx + width / 2, y1), width / 2, color)


def concept_rails_under() -> Image.Image:
    """النافذة تسير على قضبان أفقية، مع خطوط حركة على اليمين."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    rounded(d, (8 * SS, 8 * SS, S - 8 * SS, S - 8 * SS), 0.205 * S, BLUE)

    # النافذة (يسار أعلى)
    draw_window(d, 0.145 * S, 0.235 * S, 0.625 * S, 0.600 * S, 0.045 * S, 0.085 * S)

    # خطوط حركة (يمين النافذة) — نفس هوية الأيقونة الأصلية
    for i in range(3):
        y = 0.300 * S + i * 0.062 * S
        rail(d, 0.690 * S, 0.860 * S - i * 0.035 * S, y, 0.022 * S, SOFT)

    # القضبان أسفل النافذة
    rail_y = 0.700 * S
    rail(d, 0.120 * S, 0.880 * S, rail_y, 0.028 * S, WHITE)
    rail(d, 0.120 * S, 0.880 * S, rail_y + 0.085 * S, 0.028 * S, WHITE)
    for i in range(5):
        cx = 0.190 * S + i * 0.160 * S
        tie(d, cx, rail_y - 0.010 * S, rail_y + 0.095 * S, 0.022 * S, SOFT)
    return img.resize((BASE, BASE), Image.LANCZOS)


def concept_track_right() -> Image.Image:
    """النافذة تنظر إلى قضبان على اليمين (امتداد ثلاث خطوط الأصلية)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    rounded(d, (8 * SS, 8 * SS, S - 8 * SS, S - 8 * SS), 0.205 * S, BLUE)

    draw_window(d, 0.115 * S, 0.215 * S, 0.585 * S, 0.560 * S, 0.040 * S, 0.080 * S)

    # قضيبان أفقيان يمتدان لليمين، بحيث يبدو أن النافذة تتحرك عليهما
    rail_y = 0.330 * S
    rail(d, 0.640 * S, 0.900 * S, rail_y, 0.026 * S, WHITE)
    rail(d, 0.640 * S, 0.900 * S, rail_y + 0.115 * S, 0.026 * S, WHITE)
    for i in range(4):
        cx = 0.700 * S + i * 0.068 * S
        tie(d, cx, rail_y - 0.008 * S, rail_y + 0.127 * S, 0.020 * S, SOFT)

    # ظل/مسار خفيف أسفل القضبان يوحي بالحركة
    rail(d, 0.660 * S, 0.860 * S, 0.560 * S, 0.016 * S, (225, 238, 250, 120))
    return img.resize((BASE, BASE), Image.LANCZOS)


def glyph(source: Image.Image, color) -> Image.Image:
    """يحوّل الأيقونة إلى رمز بلون واحد بخلفية شفافة (بدون المربع الأزرق)."""
    import numpy as np

    arr = np.array(source.convert("RGBA"))
    rgb = arr[..., :3].astype(int)
    alpha = arr[..., 3].astype(int)

    is_blue = (np.abs(rgb - np.array(BLUE[:3])).sum(axis=2) < 40)
    mask = (alpha > 200) & (~is_blue)

    out = np.zeros_like(arr)
    out[..., 0] = color[0]
    out[..., 1] = color[1]
    out[..., 2] = color[2]
    out[..., 3] = np.where(mask, 255, 0)
    return Image.fromarray(out.astype("uint8"), "RGBA")

def save_pngs(image: Image.Image, folder: str, stem: str) -> None:
    os.makedirs(folder, exist_ok=True)
    for size in (1024, 512, 256, 128, 96, 64, 48, 40, 32, 24, 20, 16):
        image.resize((size, size), Image.LANCZOS).save(os.path.join(folder, f"{stem}-{size}.png"))
    image.save(os.path.join(folder, f"{stem}-1024.png"))
    image.save(
        os.path.join(folder, f"{stem}.ico"),
        format="ICO",
        sizes=[(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (96, 96), (128, 128), (256, 256)],
    )


def main() -> None:
    out = sys.argv[1] if len(sys.argv) > 1 else "."
    os.makedirs(out, exist_ok=True)

    concept_a = concept_rails_under()
    concept_b = concept_track_right()

    save_pngs(concept_a, os.path.join(out, "A-rails"), "desktram")
    save_pngs(concept_b, os.path.join(out, "B-track"), "desktram")

    glyph(concept_a, WHITE).resize((1024, 1024), Image.LANCZOS).save(
        os.path.join(out, "glyph-white-1024.png")
    )
    glyph(concept_a, (255, 255, 255, 255)).resize((512, 512), Image.LANCZOS).save(
        os.path.join(out, "glyph-white-512.png")
    )

    concept_a.save(os.path.join(out, "preview-A.png"))
    concept_b.save(os.path.join(out, "preview-B.png"))
    print("done:", out)


if __name__ == "__main__":
    main()
