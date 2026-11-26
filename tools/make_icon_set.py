"""يولّد طقم أيقونات التطبيق (المفهوم رقم 2) بكل الأحجام المطلوبة.

المخرجات:
    icon.ico                 أيقونة ويندوز متعددة الأحجام (16→256)
    png/icon-<size>.png      نسخ PNG بكل المقاسات
    png/icon-1024.png        النسخة الرئيسية
    glyph/glyph-white-1024.png   الرمز أبيض بخلفية شفافة (للوضع الداكن)
    glyph/glyph-blue-1024.png    الرمز أزرق بخلفية شفافة (للوضع الفاتح)
    README.txt               دليل الاستخدام
"""

from __future__ import annotations

import os

from PIL import Image, ImageDraw

MASTER = 1024
SS = 4  # supersampling
W = MASTER * SS

BLUE = (0, 120, 215, 255)
BLUE_DARK = (0, 90, 170, 255)
WHITE = (255, 255, 255, 255)
TRANSPARENT = (0, 0, 0, 0)

PNG_SIZES = [1024, 512, 256, 128, 96, 64, 48, 40, 32, 24, 20, 16]
ICO_SIZES = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (96, 96), (128, 128), (256, 256)]


def s(value: float) -> int:
    return int(round(value * SS))


def draw_mark(d: ImageDraw.ImageDraw, body: tuple[int, int, int, int], bar: tuple[int, int, int, int], dots: tuple[int, int, int, int], lines: tuple[int, int, int, int], with_background: bool) -> None:
    if with_background:
        d.rounded_rectangle([0, 0, W - 1, W - 1], radius=s(224), fill=BLUE)

    # نافذة: جسم + شريط عنوان + ثلاث نقاط
    d.rounded_rectangle([s(140), s(340), s(580), s(720)], radius=s(48), fill=body)
    d.rectangle([s(140), s(340), s(580), s(440)], fill=bar)
    d.rounded_rectangle([s(140), s(340), s(580), s(440)], radius=s(48), fill=bar)
    d.rectangle([s(140), s(392), s(580), s(440)], fill=bar)
    for x in (184, 248, 312):
        d.ellipse([s(x), s(368), s(x + 32), s(400)], fill=dots)

    # خطوط الحركة
    for y, length in ((480, 192), (544, 264), (608, 192)):
        d.line([(s(644), s(y)), (s(644 + length), s(y))], fill=lines, width=s(32))


def render(with_background: bool, body, bar, dots, lines) -> Image.Image:
    img = Image.new("RGBA", (W, W), TRANSPARENT)
    d = ImageDraw.Draw(img)
    draw_mark(d, body, bar, dots, lines, with_background)
    return img.resize((MASTER, MASTER), Image.LANCZOS)


def main() -> None:
    here = os.path.dirname(os.path.abspath(__file__))
    out = os.path.join(here, "icon-set")
    png_dir = os.path.join(out, "png")
    glyph_dir = os.path.join(out, "glyph")
    os.makedirs(png_dir, exist_ok=True)
    os.makedirs(glyph_dir, exist_ok=True)

    master = render(True, WHITE, BLUE_DARK, WHITE, WHITE)
    master.save(os.path.join(png_dir, "icon-1024.png"))
    for size in PNG_SIZES:
        if size == MASTER:
            continue
        master.resize((size, size), Image.LANCZOS).save(os.path.join(png_dir, f"icon-{size}.png"))

    master.save(os.path.join(out, "icon.ico"), format="ICO", sizes=ICO_SIZES)

    glyph_white = render(False, WHITE, WHITE, BLUE, WHITE)
    glyph_white.save(os.path.join(glyph_dir, "glyph-white-1024.png"))
    glyph_white.resize((512, 512), Image.LANCZOS).save(os.path.join(glyph_dir, "glyph-white-512.png"))

    glyph_blue = render(False, BLUE, BLUE_DARK, WHITE, BLUE)
    glyph_blue.save(os.path.join(glyph_dir, "glyph-blue-1024.png"))
    glyph_blue.resize((512, 512), Image.LANCZOS).save(os.path.join(glyph_dir, "glyph-blue-512.png"))

    readme = """WinDesktop2 - طقم الأيقونة (المفهوم 2)
==========================================

الملفات
-------
icon.ico                     أيقونة ويندوز متعددة الأحجام: 16, 20, 24, 32, 40, 48, 64, 96, 128, 256
png\\icon-1024.png            النسخة الرئيسية عالية الدقة (للمتاجر والعروض)
png\\icon-512.png             للمتاجر والصور الترويجية
png\\icon-256.png             لقائمة ابدأ/المستكشف عالي الدقة
png\\icon-128.png             لشريط المهام عالي الدقة
png\\icon-96.png              لشاشات 200%
png\\icon-64.png              لقوائم النظام
png\\icon-48.png              للأيقونات الكبيرة في المستكشف
png\\icon-40.png              لشاشات 125%
png\\icon-32.png              لشريط المهام (شائع)
png\\icon-24.png              لقوائم السياق
png\\icon-20.png              لشاشات 125% الصغيرة
png\\icon-16.png              لمنطقة الإشعارات (التراي)
glyph\\glyph-white-1024.png   الرمز أبيض بخلفية شفافة (للخلفيات الداكنة)
glyph\\glyph-white-512.png
glyph\\glyph-blue-1024.png    الرمز أزرق بخلفية شفافة (للخلفيات الفاتحة)
glyph\\glyph-blue-512.png

الاستخدام
---------
- exe / النافذة / التراي: icon.ico (يختار ويندوز الحجم المناسب تلقائيًا).
- التراي: 16 أو 20 (حسب DPI).
- شريط المهام: 32 (أو 40 عند 125%، 48 عند 150%).
- المتجر/الصور الترويجية: 512 أو 1024.
- الرمز الشفاف: للخلفيات المخصصة والصور الاجتماعية.
"""
    with open(os.path.join(out, "README.txt"), "w", encoding="utf-8-sig") as handle:
        handle.write(readme)
    print(out)


if __name__ == "__main__":
    main()
