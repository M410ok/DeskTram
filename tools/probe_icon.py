from PIL import Image, features
import PIL

print("Pillow", PIL.__version__)
print("raqm:", features.check("raqm"))

im = Image.open(r"C:\Users\M\Desktop\WinDesktop2-icon-set\png\icon-256.png").convert("RGBA")
print("size", im.size)
for name, xy in [
    ("bg_top", (128, 20)),
    ("bg_left", (20, 128)),
    ("title", (60, 95)),
    ("body", (90, 150)),
    ("line", (200, 132)),
]:
    print(name, im.getpixel(xy))
