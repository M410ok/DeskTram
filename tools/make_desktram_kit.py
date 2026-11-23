"""يبني طقم DeskTram النهائي من أيقونة الترام (المفهوم B).

المدخل: icons/tram-b-front-1024.png (المفهوم المعتمد: واجهة ترام)
المخرج: final/icons, final/glyph, final/preview, final/wordmark
"""

from __future__ import annotations

import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

TARGET_BLUE = np.array([0, 120, 215], dtype=int)
FONT_BOLD = r"C:\Windows\Fonts\segoeuib.ttf"
FONT_REG = r"C:\Windows\Fonts\segoeui.ttf"


def recolor_blue(image: Image.Image) -> Image.Image:
    arr = np.array(image.convert("RGBA"))
    rgb = arr[..., :3].astype(int)
    # كل درجة قريبة من الأزرق الأصلي -> الأزرق المعتمد
    near = np.abs(rgb - np.array([11, 123, 214])).sum(axis=2) < 30
    arr[..., 0][near] = TARGET_BLUE[0]
    arr[..., 1][near] = TARGET_BLUE[1]
    arr[..., 2][near] = TARGET_BLUE[2]
    return Image.fromarray(arr, "RGBA")


def glyph(image: Image.Image, color) -> Image.Image:
    arr = np.array(image.convert("RGBA"))
    rgb = arr[..., :3].astype(int)
    alpha = arr[..., 3].astype(int)
    is_bg = np.abs(rgb - TARGET_BLUE).sum(axis=2) < 40
    mask = (alpha > 200) & (~is_bg)
    out = np.zeros_like(arr)
    out[..., 0], out[..., 1], out[..., 2] = color
    out[..., 3] = np.where(mask, 255, 0)
    return Image.fromarray(out.astype("uint8"), "RGBA")


def export_icon(image: Image.Image, folder: str) -> None:
    os.makedirs(folder, exist_ok=True)
    for size in (1024, 512, 256, 128, 96, 64, 48, 40, 32, 24, 20, 16):
        image.resize((size, size), Image.LANCZOS).save(os.path.join(folder, f"desktram-{size}.png"))
    image.save(
        os.path.join(folder, "desktram.ico"),
        format="ICO",
        sizes=[(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (96, 96), (128, 128), (256, 256)],
    )


def wordmark(text: str, color, height: int = 220) -> Image.Image:
    font_size = int(height * 0.72)
    font = ImageFont.truetype(FONT_BOLD, font_size)
    probe = Image.new("RGBA", (10, 10))
    bbox = ImageDraw.Draw(probe).textbbox((0, 0), text, font=font)
    width = bbox[2] - bbox[0] + 20
    canvas = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    draw = ImageDraw.Draw(canvas)
    draw.text((10 - bbox[0], (height - (bbox[3] - bbox[1])) / 2 - bbox[1]), text, font=font, fill=color)
    return canvas


def preview_sheet(primary: Image.Image, window_icon: Image.Image, out_path: str) -> None:
    width, height = 1200, 470
    canvas = Image.new("RGBA", (width, height), (15, 20, 25, 255))
    draw = ImageDraw.Draw(canvas)
    title_font = ImageFont.truetype(FONT_BOLD, 34)
    label_font = ImageFont.truetype(FONT_REG, 24)

    draw.text((48, 34), "DeskTram — identity", font=title_font, fill=(255, 255, 255, 255))

    icons = [
        (primary, "Tram front"),
        (window_icon, "Window on rails"),
    ]
    x = 48
    for image, label in icons:
        small = image.resize((220, 220), Image.LANCZOS)
        canvas.alpha_composite(small, (x, 110))
        draw.text((x, 348), label, font=label_font, fill=(190, 205, 220, 255))
        x += 320

    # رمز أبيض على شريط أزرق
    white = glyph(primary, (255, 255, 255))
    panel = Image.new("RGBA", (260, 220), tuple(TARGET_BLUE.tolist() + [255]))
    panel.alpha_composite(white.resize((150, 150), Image.LANCZOS), (55, 35))
    canvas.alpha_composite(panel, (x, 110))
    draw.text((x, 348), "Glyph", font=label_font, fill=(190, 205, 220, 255))

    canvas.save(out_path)


def main() -> None:
    out = sys.argv[1]
    source = os.path.join(out, "icons", "tram-b-front-1024.png")
    window_source = os.path.join(out, "icons", "tram-a-window-rails-1024.png")
    final = os.path.join(out, "final")
    os.makedirs(final, exist_ok=True)

    tram = recolor_blue(Image.open(source).convert("RGBA"))
    window_icon = recolor_blue(Image.open(window_source).convert("RGBA"))

    export_icon(tram, os.path.join(final, "icon"))
    tram.save(os.path.join(final, "icon", "desktram.png"))

    glyph_dir = os.path.join(final, "glyph")
    os.makedirs(glyph_dir, exist_ok=True)
    glyph(tram, (255, 255, 255)).resize((1024, 1024), Image.LANCZOS).save(
        os.path.join(glyph_dir, "glyph-white-1024.png")
    )
    glyph(tram, tuple(TARGET_BLUE)).resize((1024, 1024), Image.LANCZOS).save(
        os.path.join(glyph_dir, "glyph-blue-1024.png")
    )
    glyph(tram, (255, 255, 255)).resize((256, 256), Image.LANCZOS).save(
        os.path.join(glyph_dir, "glyph-white-256.png")
    )

    wm_dir = os.path.join(final, "wordmark")
    os.makedirs(wm_dir, exist_ok=True)
    wordmark("DeskTram", (255, 255, 255, 255)).save(os.path.join(wm_dir, "wordmark-white.png"))
    wordmark("DeskTram", tuple(TARGET_BLUE) + (255,)).save(os.path.join(wm_dir, "wordmark-blue.png"))

    preview_dir = os.path.join(final, "preview")
    os.makedirs(preview_dir, exist_ok=True)
    preview_sheet(tram, window_icon, os.path.join(preview_dir, "desktram-preview.png"))
    print("kit ready:", final)


if __name__ == "__main__":
    main()
