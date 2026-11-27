"""exe 图标：与界面完全同源的扁平等轴测草方块 + 白色线条镐子。

配色直接取自 style.css：
  --bg0: #131417   背景
  草方块顶: #5fa84e  左: #9c6b3f  右: #7a5130
"""
import os
from PIL import Image, ImageDraw

OUT = r"C:\Users\祁棠夙安\Desktop\项目\mc-launcher\src-tauri\icons"
os.makedirs(OUT, exist_ok=True)

S = 1024
BG = (19, 20, 23, 255)        # --bg0
TOP = (95, 168, 78, 255)      # #5fa84e
LEFT = (156, 107, 63, 255)    # #9c6b3f
RIGHT = (122, 81, 48, 255)    # #7a5130
WHITE = (232, 234, 237, 255)  # --text

img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# 圆角底
d.rounded_rectangle([0, 0, S - 1, S - 1], radius=225, fill=BG)

# 等轴测方块（和界面 SVG 同比例：viewBox 32x34，方块占 2..30 / 2..32）
scale = S / 47.0
ox, oy = S * 0.5, S * 0.52

def P(x, y):
    """把 32x34 的 SVG 坐标映射到画布"""
    return ((x - 16) * scale + ox, (y - 17) * scale + oy)

# 三个面（坐标与界面 SVG 完全一致）
d.polygon([P(16, 2), P(30, 10), P(16, 18), P(2, 10)], fill=TOP)
d.polygon([P(2, 10), P(16, 18), P(16, 32), P(2, 24)], fill=LEFT)
d.polygon([P(30, 10), P(16, 18), P(16, 32), P(30, 24)], fill=RIGHT)

# 白色镐子：柄 + 拱形头（和界面图标描边同风格，粗线圆头）
def thick(p1, p2, w):
    d.line([p1, p2], fill=WHITE, width=int(w))
    r = w / 2.0
    for p in (p1, p2):
        d.ellipse([p[0] - r, p[1] - r, p[0] + r, p[1] + r], fill=WHITE)

u = S / 1024.0
# 柄：左下 → 右上
h_a = (S * 0.255, S * 0.845)
h_b = (S * 0.705, S * 0.330)
thick(h_a, h_b, 44 * u)

# 镐头：拱形
hc = (h_b[0] + 6 * u, h_b[1] - 10 * u)
hl = (hc[0] - 150 * u, hc[1] + 30 * u)
hm = (hc[0], hc[1] - 92 * u)
hr = (hc[0] + 150 * u, hc[1] + 30 * u)
thick(hl, hm, 50 * u)
thick(hm, hr, 50 * u)

img.save(os.path.join(OUT, "icon.png"))
for p in (32, 128, 256, 512):
    img.resize((p, p), Image.LANCZOS).save(os.path.join(OUT, f"{p}x{p}.png"))
img.resize((256, 256), Image.LANCZOS).save(os.path.join(OUT, "128x128@2x.png"))
img.resize((48, 48), Image.LANCZOS).save(os.path.join(OUT, "icon_48.png"))
img.resize((256, 256), Image.LANCZOS).save(
    os.path.join(OUT, "icon.ico"),
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print("done")
