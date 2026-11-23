"""يولّد مفاهيم شعار للتطبيق (بدون نص) + ورقة معاينة.

المخرجات في branding/:
  concepts/01..08.png        شعار على خلفية زرقاء دائرية (512)
  concepts/glyphs/01..08.png الرمز فقط بخلفية شفافة (512)
  contact-sheet.png          ورقة مقارنة مرقّمة
"""

from __future__ import annotations

import math
import os

from PIL import Image, ImageDraw, ImageFilter

SIZE = 512
SS = 4  # supersampling
W = SIZE * SS

BLUE = (0, 120, 215, 255)
BLUE_DARK = (0, 90, 170, 255)
WHITE = (255, 255, 255, 255)
PALE = (200, 228, 255, 255)
SHADOW = (0, 40, 80, 70)


def canvas() -> tuple[Image.Image, ImageDraw.ImageDraw]:
    img = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    return img, ImageDraw.Draw(img)


def s(v: float) -> int:
    return int(round(v * SS))


def rr(d: ImageDraw.ImageDraw, box, radius, fill=None, outline=None, width=1):
    d.rounded_rectangle(
        [s(box[0]), s(box[1]), s(box[2]), s(box[3])],
        radius=s(radius),
        fill=fill,
        outline=outline,
        width=s(width),
    )


def base() -> tuple[Image.Image, ImageDraw.ImageDraw]:
    img, d = canvas()
    rr(d, (0, 0, SIZE, SIZE), 112, fill=BLUE)
    return img, d


# 1) نافذتان متداخلتان مع سهم
def concept_01() -> Image.Image:
    img, d = base()
    rr(d, (70, 150, 270, 390), 26, outline=WHITE, width=18)
    rr(d, (230, 120, 430, 360), 26, outline=PALE, width=18)
    d.line([(s(150), s(270)), (s(360), s(270))], fill=WHITE, width=s(16))
    d.polygon([(s(360), s(238)), (s(404), s(270)), (s(360), s(302))], fill=WHITE)
    return img


# 2) نافذة تنزلق بخطوط حركة
def concept_02() -> Image.Image:
    img, d = base()
    rr(d, (70, 170, 290, 360), 24, fill=WHITE)
    d.rectangle([s(70), s(170), s(290), s(220)], fill=BLUE_DARK)
    for x in (92, 124, 156):
        d.ellipse([s(x), s(184), s(x + 16), s(200)], fill=WHITE)
    for y, length in ((240, 96), (272, 132), (304, 96)):
        d.line([(s(322), s(y)), (s(322 + length), s(y))], fill=WHITE, width=s(16))
    return img


# 3) بطاقات متراكبة مع بطاقة مرفوعة
def concept_03() -> Image.Image:
    img, d = base()
    rr(d, (96, 210, 336, 400), 22, fill=PALE)
    rr(d, (120, 180, 360, 370), 22, fill=WHITE)
    lifted = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    ld = ImageDraw.Draw(lifted)
    rr(ld, (250, 120, 430, 260), 22, fill=WHITE)
    rr(ld, (250, 120, 430, 160), 22, fill=BLUE_DARK)
    lifted = lifted.rotate(-12, resample=Image.BICUBIC, center=(s(340), s(190)))
    img.alpha_composite(lifted)
    return img


# 4) شبكة أسطح مع خلية مميزة وسهم
def concept_04() -> Image.Image:
    img, d = base()
    cells = [(80, 120), (270, 120), (80, 310), (270, 310)]
    for i, (x, y) in enumerate(cells):
        fill = WHITE if i == 3 else PALE
        rr(d, (x, y, x + 162, y + 158), 20, fill=fill)
    d.line([(s(200), s(200)), (s(320), s(330))], fill=WHITE, width=s(16))
    d.polygon([(s(300), s(330)), (s(350), s(350)), (s(330), s(296))], fill=WHITE)
    return img


# 5) مصعد: عمود وكابينة وأسهم
def concept_05() -> Image.Image:
    img, d = base()
    rr(d, (170, 80, 342, 432), 30, outline=WHITE, width=18)
    rr(d, (196, 200, 316, 300), 18, fill=WHITE)
    d.polygon([(s(256), s(120)), (s(300), s(170)), (s(212), s(170))], fill=PALE)
    d.polygon([(s(256), s(392)), (s(300), s(342)), (s(212), s(342))], fill=PALE)
    return img


# 6) سهم يدخل إطارًا
def concept_06() -> Image.Image:
    img, d = base()
    rr(d, (90, 120, 422, 400), 34, outline=WHITE, width=20)
    d.line([(s(120), s(90)), (s(300), s(230))], fill=WHITE, width=s(20))
    d.polygon([(s(300), s(198)), (s(352), s(232)), (s(292), s(262))], fill=WHITE)
    return img


# 7) مربعان متزاحان + سهم
def concept_07() -> Image.Image:
    img, d = base()
    rr(d, (80, 220, 280, 400), 24, fill=PALE)
    rr(d, (150, 140, 350, 320), 24, fill=WHITE)
    d.line([(s(360), s(230)), (s(440), s(230))], fill=WHITE, width=s(16))
    d.polygon([(s(440), s(200)), (s(480), s(230)), (s(440), s(260))], fill=WHITE)
    return img


# 8) نافذة بمسار منحنٍ إلى إطار
def concept_08() -> Image.Image:
    img, d = base()
    rr(d, (70, 100, 230, 230), 20, fill=WHITE)
    # منحنى من النافذة إلى الإطار
    points = []
    for step in range(0, 61):
        t = step / 60
        x = (1 - t) ** 2 * 200 + 2 * (1 - t) * t * 310 + t * t * 360
        y = (1 - t) ** 2 * 200 + 2 * (1 - t) * t * 120 + t * t * 310
        points.append((x, y))
    d.line([(s(x), s(y)) for x, y in points], fill=WHITE, width=s(16), joint="curve")
    x0, y0 = points[-2]
    x1, y1 = points[-1]
    angle = math.atan2(y1 - y0, x1 - x0)
    head = 54
    d.polygon(
        [
            (s(x1), s(y1)),
            (s(x1 + head * math.cos(angle + 2.5)), s(y1 + head * math.sin(angle + 2.5))),
            (s(x1 + head * math.cos(angle - 2.5)), s(y1 + head * math.sin(angle - 2.5))),
        ],
        fill=WHITE,
    )
    rr(d, (266, 330, 442, 440), 18, outline=WHITE, width=16)
    return img


CONCEPTS = [
    concept_01,
    concept_02,
    concept_03,
    concept_04,
    concept_05,
    concept_06,
    concept_07,
    concept_08,
]


def main() -> None:
    here = os.path.dirname(os.path.abspath(__file__))
    out = os.path.join(here, "branding")
    concepts_dir = os.path.join(out, "concepts")
    glyph_dir = os.path.join(concepts_dir, "glyphs")
    os.makedirs(glyph_dir, exist_ok=True)

    finals = []
    for index, maker in enumerate(CONCEPTS, start=1):
        big = maker()
        small = big.resize((SIZE, SIZE), Image.LANCZOS)
        finals.append(small)
        small.save(os.path.join(concepts_dir, f"{index:02d}.png"))
        small.save(
            os.path.join(concepts_dir, f"{index:02d}.ico"),
            format="ICO",
            sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
        )

        # رمز فقط على خلفية شفافة: نستخرج البكسل الأزرق من الخلفية
        glyph = small.copy()
        pixels = glyph.load()
        for y in range(SIZE):
            for x in range(SIZE):
                r, g, b, a = pixels[x, y]
                if a and abs(r - BLUE[0]) < 26 and abs(g - BLUE[1]) < 26 and abs(b - BLUE[2]) < 26:
                    pixels[x, y] = (255, 255, 255, 255)
        glyph.save(os.path.join(glyph_dir, f"{index:02d}.png"))

    # ورقة مقارنة
    cols, rows = 4, 2
    cell = 300
    pad = 28
    sheet = Image.new(
        "RGBA",
        (cols * cell + pad * 2, rows * cell + pad * 2 + 30),
        (24, 24, 24, 255),
    )
    sd = ImageDraw.Draw(sheet)
    for i, item in enumerate(finals):
        x = pad + (i % cols) * cell
        y = pad + (i // cols) * cell
        thumb = item.resize((cell - 40, cell - 40), Image.LANCZOS)
        sheet.alpha_composite(thumb, (x + 20, y + 20))
        sd.text((x + 20, y + cell - 24), f"{i + 1}", fill=(255, 255, 255, 255))
    sheet.save(os.path.join(out, "contact-sheet.png"))
    print(f"written to {out}")


if __name__ == "__main__":
    main()
