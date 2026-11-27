"""把 qwen 生成的草方块图处理成 exe 图标。

步骤：
1. 抹掉右下角的「千问AI生成」水印（用圆角内底色填充）
2. 裁到圆角方块本体
3. 套透明圆角，输出各尺寸 png + ico
"""
import os
from PIL import Image, ImageDraw

SRC = r"C:\Users\祁棠夙安\Desktop\项目\mc-launcher\scripts\icon-source.png"
OUT = r"C:\Users\祁棠夙安\Desktop\项目\mc-launcher\src-tauri\icons"
os.makedirs(OUT, exist_ok=True)

im = Image.open(SRC).convert("RGB")
w, h = im.size
px = im.load()


def find_edge(start, end, step, axis, threshold=12):
    """沿某轴找第一次明显跳变的位置"""
    prev = px[0, h // 2] if axis == "x" else px[w // 2, 0]
    for i in range(start, end, step):
        cur = px[i, h // 2] if axis == "x" else px[w // 2, i]
        if abs(cur[0] - prev[0]) + abs(cur[1] - prev[1]) + abs(cur[2] - prev[2]) > threshold:
            return i
        prev = cur
    return None


left = find_edge(1, w // 2, 1, "x") or 88
right = find_edge(w - 2, w // 2, -1, "x") or (w - left)
top = find_edge(1, h // 2, 1, "y") or 68
bottom = find_edge(h - 2, h // 2, -1, "y") or (h - top)

# 四边各自找一次（用中间行/列）
print(f"bounds: left={left} right={right} top={top} bottom={bottom}")

# ── 1. 抹水印 ──
# 水印框往四周扩 4px，用框下方的方块底色填充
wx0, wy0, wx1, wy1 = 854 - 6, 965 - 6, 991 + 6, 991 + 6
# 取水印正上方一行的颜色作为填充色
fill = px[(wx0 + wx1) // 2, max(0, wy0 - 3)]
d = ImageDraw.Draw(im)
d.rectangle([wx0, wy0, wx1, wy1], fill=fill)

# ── 2. 裁到方块本体 ──
box = (left, top, right, bottom)
side = min(box[2] - box[0], box[3] - box[1])
# 以方块中心为基准取正方形
cx, cy = (box[0] + box[2]) // 2, (box[1] + box[3]) // 2
half = side // 2
box = (cx - half, cy - half, cx + half, cy + half)
crop = im.crop(box).resize((1024, 1024), Image.LANCZOS)

# ── 3. 套透明圆角（和 Windows 图标一致的圆角率）──
mask = Image.new("L", (1024, 1024), 0)
ImageDraw.Draw(mask).rounded_rectangle([0, 0, 1023, 1023], radius=225, fill=255)
out = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
out.paste(crop, (0, 0), mask)

out.save(os.path.join(OUT, "icon.png"))
for p in (32, 128, 256, 512):
    out.resize((p, p), Image.LANCZOS).save(os.path.join(OUT, f"{p}x{p}.png"))
out.resize((256, 256), Image.LANCZOS).save(os.path.join(OUT, "128x128@2x.png"))
out.resize((48, 48), Image.LANCZOS).save(os.path.join(OUT, "icon_48.png"))
out.resize((256, 256), Image.LANCZOS).save(
    os.path.join(OUT, "icon.ico"),
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print("done")
