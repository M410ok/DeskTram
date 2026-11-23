"""يعيد تلوين مفاهيم الشعار إلى لون التمييز في ويندوز أو أي لون تختاره.

الاستخدام:
    python recolor_branding.py --out <dir> --color 0078D7
"""

from __future__ import annotations

import argparse
import os

from PIL import Image, ImageDraw

BASE_BLUE = (0, 120, 215)
BASE_DARK = (0, 90, 170)
BASE_PALE = (200, 228, 255)


def mix(a: tuple[int, int, int], b: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return tuple(int(round(a[i] * (1 - t) + b[i] * t)) for i in range(3))


def map_color(pixel: tuple[int, int, int, int], target: tuple[int, int, int]) -> tuple[int, int, int, int]:
    r, g, b, a = pixel
    if a == 0:
        return pixel

    def close(c: tuple[int, int, int], ref: tuple[int, int, int], tol: int) -> bool:
        return all(abs(c[i] - ref[i]) <= tol for i in range(3))

    if close((r, g, b), BASE_BLUE, 8):
        return (*target, a)
    if close((r, g, b), BASE_DARK, 8):
        return (*mix(target, (0, 0, 0), 0.25), a)
    if close((r, g, b), BASE_PALE, 6):
        return (*mix(target, (255, 255, 255), 0.72), a)
    return pixel


def recolor(path: str, target: tuple[int, int, int]) -> Image.Image:
    img = Image.open(path).convert("RGBA")
    pixels = img.load()
    width, height = img.size
    for y in range(height):
        for x in range(width):
            pixels[x, y] = map_color(pixels[x, y], target)
    return img


def parse_hex(value: str) -> tuple[int, int, int]:
    value = value.lstrip("#")
    return (int(value[0:2], 16), int(value[2:4], 16), int(value[4:6], 16))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--src", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--color", required=True)
    args = parser.parse_args()

    target = parse_hex(args.color)
    os.makedirs(args.out, exist_ok=True)

    results = {}
    for index in range(1, 9):
        source = os.path.join(args.src, f"{index:02d}.png")
        if not os.path.exists(source):
            continue
        img = recolor(source, target)
        results[index] = img
        img.save(os.path.join(args.out, f"{index:02d}.png"))
        img.save(
            os.path.join(args.out, f"{index:02d}.ico"),
            format="ICO",
            sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
        )

    # ورقة معاينة
    cols = 4
    cell = 240
    pad = 20
    rows = (len(results) + cols - 1) // cols
    sheet = Image.new("RGBA", (cols * cell + pad * 2, rows * cell + pad * 2), (24, 24, 24, 255))
    for i, (index, img) in enumerate(sorted(results.items())):
        x = pad + (i % cols) * cell
        y = pad + (i // cols) * cell
        thumb = img.resize((cell - 30, cell - 30), Image.LANCZOS)
        sheet.alpha_composite(thumb, (x + 15, y + 15))
    sheet.save(os.path.join(os.path.dirname(args.out), f"sheet-{args.color}.png"))
    print(f"{args.out} ({args.color})")


if __name__ == "__main__":
    main()
