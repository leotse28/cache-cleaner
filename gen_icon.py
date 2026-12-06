
from PIL import Image, ImageDraw
import math

def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))

def make_icon(size):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    s = size
    # 圆角方形底，品牌蓝渐变（与 UI 主色一致）
    radius = int(s * 0.22)
    top = (29, 78, 216)   # #1D4ED8
    bot = (59, 130, 246)  # #3B82F6
    mask = Image.new("L", (s, s), 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle([0, 0, s, s], radius=radius, fill=255)
    grad = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grad)
    for y in range(s):
        t = y / max(1, s - 1)
        c = lerp(top, bot, t)
        gd.line([(0, y), (s, y)], fill=c + (255,))
    img = Image.composite(grad, img, mask)
    d = ImageDraw.Draw(img)
    white = (255, 255, 255, 255)

    # 磁盘圆环（存储空间）—— 外环，开口朝右下（清理出口）
    cx, cy = s * 0.50, s * 0.50
    r_out = s * 0.30
    r_in = s * 0.215
    ring_w = max(2, int(s * 0.045))
    # 画圆环（用两圆相减：外圆白色，内圆挖空回底色）
    d.ellipse([cx-r_out, cy-r_out, cx+r_out, cy+r_out], fill=white)
    # 内圆挖空（恢复渐变近似——用中间色）
    mid = lerp(top, bot, 0.5)
    d.ellipse([cx-r_in, cy-r_in, cx+r_in, cy+r_in], fill=mid + (255,))

    # 圆环内：几何扫帚（柄 + 刷头），斜向
    # 柄：从左上到右下
    hx0, hy0 = cx - s*0.10, cy - s*0.10
    hx1, hy1 = cx + s*0.02, cy + s*0.02
    d.line([(hx0, hy0), (hx1, hy1)], fill=white, width=max(2, int(s*0.035)))
    # 刷头：梯形（几何，无卡通分叉）
    bx, by = hx1, hy1
    w = s * 0.11
    d.polygon([
        (bx - w*0.28, by - w*0.35),
        (bx + w*0.28, by - w*0.35),
        (bx + w*0.55, by + w*0.75),
        (bx - w*0.55, by + w*0.75),
    ], fill=white)

    # 被扫出的"垃圾点"（圆环右下开口外，浅蓝小圆）
    dotc = (191, 219, 254, 255)
    dots = [(0.78, 0.78, 0.05), (0.86, 0.66, 0.04), (0.70, 0.86, 0.035)]
    for dx, dy, dr in dots:
        ccx, ccy, rr = s*dx, s*dy, s*dr
        d.ellipse([ccx-rr, ccy-rr, ccx+rr, ccy+rr], fill=dotc)

    return img

sizes = [16, 24, 32, 48, 64, 128, 256]
imgs = [make_icon(s) for s in sizes]
imgs[-1].save("C:\\Users\\BY\\OpencodeProjects\\清理电脑垃圾\\app.ico", format="ICO", sizes=[(s, s) for s in sizes])
imgs[-1].save("C:\\Users\\BY\\OpencodeProjects\\清理电脑垃圾\\app-icon-256.png")
print("OK")
