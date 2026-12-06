from PIL import Image, ImageDraw

def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))

def make_icon(size):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    s = size
    radius = int(s * 0.22)
    top = (29, 78, 216)
    bot = (59, 130, 246)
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
    cx, cy = s * 0.50, s * 0.50
    r_out = s * 0.30
    r_in = s * 0.215
    d.ellipse([cx-r_out, cy-r_out, cx+r_out, cy+r_out], fill=white)
    mid = lerp(top, bot, 0.5)
    d.ellipse([cx-r_in, cy-r_in, cx+r_in, cy+r_in], fill=mid + (255,))
    hx0, hy0 = cx - s*0.10, cy - s*0.10
    hx1, hy1 = cx + s*0.02, cy + s*0.02
    d.line([(hx0, hy0), (hx1, hy1)], fill=white, width=max(2, int(s*0.035)))
    bx, by = hx1, hy1
    w = s * 0.11
    d.polygon([
        (bx - w*0.28, by - w*0.35),
        (bx + w*0.28, by - w*0.35),
        (bx + w*0.55, by + w*0.75),
        (bx - w*0.55, by + w*0.75),
    ], fill=white)
    dotc = (191, 219, 254, 255)
    for dx, dy, dr in [(0.78, 0.78, 0.05), (0.86, 0.66, 0.04), (0.70, 0.86, 0.035)]:
        ccx, ccy, rr = s*dx, s*dy, s*dr
        d.ellipse([ccx-rr, ccy-rr, ccx+rr, ccy+rr], fill=dotc)
    return img

# 64x64 raw RGBA (32bpp) for title bar icon
img = make_icon(64).convert("RGBA")
raw = img.tobytes()
with open(r"C:\Users\BY\OpencodeProjects\清理电脑垃圾\app-icon.rgba", "wb") as f:
    f.write(raw)
print("RGBA_OK", len(raw), "bytes (expect 64*64*4=16384)")