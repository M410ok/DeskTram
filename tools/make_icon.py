"""يولّد أيقونة الأداة (desktopان + سهم) بصيغة .ico متعددة الأحجام."""
import sys
from PIL import Image, ImageDraw

SIZE = 256


def draw_icon() -> Image.Image:
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    # خلفية دائرية زرقاء (لون ويندوز)
    d.rounded_rectangle((8, 8, SIZE - 8, SIZE - 8), radius=52, fill=(0, 120, 215, 255))

    # سطحا مكتب: مستطيلان
    d.rounded_rectangle((40, 66, 130, 178), radius=12, fill=(255, 255, 255, 235))
    d.rounded_rectangle((126, 96, 216, 208), radius=12, fill=(255, 255, 255, 150))

    # سهم انتقال لليمين
    d.polygon(
        [(96, 190), (96, 214), (150, 214), (150, 190)],
        fill=(255, 255, 255, 0),
    )
    d.line([(92, 202), (158, 202)], fill=(255, 255, 255, 255), width=10)
    d.polygon([(150, 186), (176, 202), (150, 218)], fill=(255, 255, 255, 255))
    return img


def main() -> None:
    out = sys.argv[1]
    icon = draw_icon()
    icon.save(out, format="ICO", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print(f"icon written: {out}")


if __name__ == "__main__":
    main()
