"""第一轮风格样张：同一界面、同样内容，只换风格。用法：python render.py <logo.png>"""
import math, os, sys
from PIL import Image, ImageDraw, ImageFont

K = 4                      # 绘制倍率；输出缩小到 2 倍
W, H, SIDE = 720, 456, 184
OUT = os.path.dirname(os.path.abspath(__file__))
F = "C:/Windows/Fonts/"
LOGO = sys.argv[1] if len(sys.argv) > 1 else None
_fonts = {}

def font(kind, size):
    key = (kind, size)
    if key not in _fonts:
        _fonts[key] = ImageFont.truetype(F + kind, round(size * K))
    return _fonts[key]

def hx(s): return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))
def mix(a, b, t): return tuple(round(x + (y - x) * t) for x, y in zip(a, b))

class T:
    def __init__(s, light):
        s.light = light
        s.side, s.main = (hx("f3f3f5"), hx("ffffff")) if light else (hx("2c2c2e"), hx("1d1d1e"))
        s.ink = hx("2a2a2d") if light else hx("ebebeb")
        s.petals = [hx(c) for c in (("3f8fd3", "7a7be0", "b06cc6", "cf6594") if light else ("83c5fe", "b2b4ff", "dda6ee", "f3a1c2"))]
        s.accent = hx("2f86dc") if light else hx("4da3f5")
        s.warn = hx("a86508") if light else hx("f5b44c")
        s.sec, s.mut = (.72, .66) if light else (.72, .60)

class A:
    code, name, note = "A", "静墨", "对照组：现有风格整理后。中性墨色，只有开关、勾选和焦点用强调色"
    mono = False
    def __init__(s, light):
        s.t = T(light); s.setup()
        s.im = Image.new("RGB", (W * K, H * K), s.t.main)
    def setup(s): s.acc = s.t.accent; s.r = 6
    # ---- 基本绘制 ----
    def mask(s, w, h, r):
        m = Image.new("L", (max(1, round(w * K)), max(1, round(h * K))), 0)
        ImageDraw.Draw(m).rounded_rectangle((0, 0, m.width - 1, m.height - 1), round(min(r, w / 2, h / 2) * K), fill=255)
        return m
    def put(s, x, y, m, c, a=1.):
        if a < 1: m = m.point(lambda v: round(v * a))
        at = (round(x * K), round(y * K))
        if isinstance(c, Image.Image): s.im.paste(c.resize(m.size), at, m)
        else: s.im.paste(c, (*at, at[0] + m.width, at[1] + m.height), m)
    def box(s, x, y, w, h, r, c, a=1.): s.put(x, y, s.mask(w, h, r), c, a)
    def edge(s, x, y, w, h, r, c, a=.12, t=1):
        m = s.mask(w, h, r); q = s.mask(w - 2 * t, h - 2 * t, max(0, r - t))
        m.paste(0, (round(t * K), round(t * K)), q); s.put(x, y, m, c, a)
    def grad(s, vertical=False, cs=None):
        cs = cs or s.t.petals; g = Image.new("RGB", (256, 1))
        for i in range(256):
            p = i / 255 * (len(cs) - 1); b = min(int(p), len(cs) - 2)
            g.putpixel((i, 0), mix(cs[b], cs[b + 1], p - b))
        return g.transpose(Image.Transpose.ROTATE_270) if vertical else g
    def petal(s, p):
        p = max(0, min(1, p)) * 3; b = min(int(p), 2)
        return mix(s.t.petals[b], s.t.petals[b + 1], p - b)
    def line(s, pts, c, a=1., w=1.4):
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]; x0, y0 = min(xs) - 2, min(ys) - 2
        m = Image.new("L", (round((max(xs) - x0 + 2) * K), round((max(ys) - y0 + 2) * K)), 0)
        ImageDraw.Draw(m).line([((x - x0) * K, (y - y0) * K) for x, y in pts], fill=255, width=round(w * K), joint="curve")
        s.put(x0, y0, m, c, a)
    def runs(s, txt, size, bold, mono):
        out = []
        for ch in txt:
            cjk = ord(ch) > 0x2e7f
            k = ("msyhbd.ttc" if bold else "msyh.ttc") if cjk else (("consolab.ttf" if bold else "consola.ttf") if mono else ("seguisb.ttf" if bold else "segoeui.ttf"))
            if out and out[-1][0] == k: out[-1][1] += ch
            else: out.append([k, ch])
        return [(font(k, size), v) for k, v in out]
    def tw(s, txt, size, bold=False, mono=None):
        return sum(f.getlength(v) for f, v in s.runs(txt, size, bold, s.mono if mono is None else mono)) / K
    def text(s, x, cy, txt, size=12, a=1., c=None, bold=False, mono=None):
        base = (cy + size * .36) * K; x *= K
        for f, v in s.runs(txt, size, bold, s.mono if mono is None else mono):
            n = math.ceil(f.getlength(v)) + 2 * K; m = Image.new("L", (n, round(size * 2 * K)), 0)
            ImageDraw.Draw(m).text((K, size * 1.4 * K), v, font=f, fill=255, anchor="ls")
            s.put(x / K - 1, base / K - size * 1.4, m, c or s.t.ink, a); x += f.getlength(v)
        return x / K
    def cells(s, x, y, cols, rows, sz, gap, fn, r=.8):
        for j in range(rows):
            for i in range(cols):
                c, a = fn(i, j)
                if a: s.box(x + i * (sz + gap), y + j * (sz + gap), sz, sz, r, c, a)
    def check(s, x, y, c, w=1.6): s.line([(x + 3.6, y + 7.8), (x + 6.4, y + 10.4), (x + 11.4, y + 4.8)], c, 1, w)
    def icon(s, kind, x, y, a, c=None):
        c = c or s.t.ink
        if kind == 0:
            s.edge(x + 1, y + 2, 14, 10, 3, c, a, 1.3); s.line([(x + 5, y + 11.5), (x + 5, y + 14.5), (x + 8, y + 11.7)], c, a, 1.3)
        elif kind == 1:
            s.line([(x + 2, y + 5), (x + 8, y + 5)], c, a); s.line([(x + 5, y + 2), (x + 5, y + 8)], c, a); s.line([(x + 8, y + 12.5), (x + 14, y + 12.5)], c, a)
        elif kind == 2:
            s.edge(x + 1, y + 2, 14, 12, 3, c, a, 1.3); s.line([(x + 4.5, y + 6), (x + 6.7, y + 8), (x + 4.5, y + 10)], c, a, 1.3); s.line([(x + 8.5, y + 10.4), (x + 11.5, y + 10.4)], c, a, 1.3)
        else:
            for yy, kx in ((4.5, 10), (11.5, 5)):
                s.line([(x + 1, y + yy), (x + 15, y + yy)], c, a, 1.3); s.box(x + kx - 2, y + yy - 2, 4, 4, 2, c, a)
    # ---- 可替换的部件 ----
    def bg(s): s.box(0, 0, SIDE, H, 0, s.t.side); s.box(SIDE - 1, 0, 1, H, 0, s.t.ink, .10)
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, s.r, s.t.ink, .10)
    def nav_ink(s): return s.t.ink
    def nav_x(s): return 0
    def nav_hover(s, x, y, w, h): s.box(x, y, w, h, s.r, s.t.ink, .05)
    def group(s, x, y, w, h): s.box(x, y, w, h, 9, s.t.ink, .03); s.edge(x, y, w, h, 9, s.t.ink, .10)
    def rule(s, x, y, w): s.box(x, y, w, 1, 0, s.t.ink, .06)
    def seg_bg(s, x, y, w, h): s.box(x, y, w, h, s.r, s.t.ink, .07)
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, max(2, s.r - 1), s.t.ink, .14)
    def seg_ink(s): return s.t.ink
    def switch(s, x, y, on):
        s.box(x, y, 30, 18, 9, s.acc if on else s.t.ink, 1 if on else .20); s.box(x + (14 if on else 2), y + 2, 14, 14, 7, (255, 255, 255))
    def checkbox(s, x, y, on):
        if on: s.box(x, y, 15, 15, 3, s.acc); s.check(x, y, (255, 255, 255))
        else: s.edge(x, y, 15, 15, 3, s.t.ink, .40)
    def progress(s, x, y, w, p): s.box(x, y - 2, w, 4, 2, s.t.ink, .12); s.box(x, y - 2, w * p, 4, 2, s.acc)
    def field(s, x, y, w, h): s.box(x, y, w, h, s.r, s.t.ink, .05); s.edge(x - 1, y - 1, w + 2, h + 2, s.r + 1, s.acc, 1, 1.5)
    def caret(s, x, y): s.box(x + 1, y - 7, 1.2, 14, 0, s.t.ink)
    def stepper(s, x, y, w, h):
        s.edge(x, y, w, h, s.r, s.t.ink, .14)
        s.line([(x + 9, y + h / 2), (x + 17, y + h / 2)], s.t.ink, s.t.sec); s.text(x + w / 2 - s.tw("3", 12) / 2, y + h / 2, "3")
        s.line([(x + w - 17, y + h / 2), (x + w - 9, y + h / 2)], s.t.ink, s.t.sec); s.line([(x + w - 13, y + h / 2 - 4), (x + w - 13, y + h / 2 + 4)], s.t.ink, s.t.sec)
    def primary(s, x, y, w, h, txt): s.box(x, y, w, h, s.r, s.t.ink); s.text(x + 12, y + h / 2, txt, 12, 1, s.t.main, True)
    def secondary(s, x, y, w, h, txt): s.edge(x, y, w, h, s.r, s.t.ink, .16); s.text(x + 12, y + h / 2, txt, 12, .85)
    def primary_extra(s): return 0
    def status(s, x, y, st, i):
        if st == 0:
            s.edge(x + 1, y + 1, 12, 12, 6, s.t.ink, .2, 1.6); m = Image.new("L", (14 * K, 14 * K), 0)
            ImageDraw.Draw(m).arc((K, K, 13 * K, 13 * K), -90, 20, fill=255, width=round(1.6 * K)); s.put(x, y, m, s.acc)
        elif st == 1: s.edge(x + 2, y + 2, 10, 10, 5, s.t.warn, 1, 1.6)
        else: s.check(x - .5, y - .5, s.t.ink, 1.5)
    def notice(s, x, y, w, h): s.box(x, y, w, h, s.r, s.t.warn, .10); s.edge(x, y, w, h, s.r, s.t.warn, .30)
    def title(s, x, cy, txt): s.text(x, cy, txt, 21, bold=True)
    def extra(s): pass
    # ---- 场景 ----
    def scene(s):
        t = s.t; s.bg()
        if LOGO: 
            g = Image.open(LOGO).convert("RGBA").resize((24 * K, 24 * K), Image.LANCZOS); s.im.paste(g, (14 * K, 13 * K), g)
        s.text(46, 25, "Natsu", 13, bold=True)
        for i, n in enumerate(("会话", "差异", "终端", "设置")):
            y = 50 + i * 32; dx = s.nav_x() if i == 0 else 0
            if i == 0: s.nav_sel(8, y, SIDE - 17, 29)
            if i == 1: s.nav_hover(8, y, SIDE - 17, 29)
            c = s.nav_ink() if i == 0 else t.ink; a = 1 if i < 2 else t.sec
            s.icon(i, 16 + dx, y + 6.5, a, c); s.text(40 + dx, y + 14.5, n, 13, a, c, i == 0)
        s.text(16, 200, "并行任务", 11, t.mut)
        for i, (n, d) in enumerate((("登录页重构", "Claude · 运行中"), ("补充测试", "Codex · 等待确认"), ("更新文档", "Gemini · 已完成"))):
            y = 214 + i * 42; s.status(17, y + 6, i, i); s.text(40, y + 12, n, 12); s.text(40, y + 28, d, 11, t.mut)
        x, w = SIDE + 22, W - SIDE - 44; R = x + w - 12
        s.title(x, 30, "登录页重构"); s.text(x, 54, "设置这项任务怎样运行，以及完成后怎样合并。", 12, t.sec)
        gy = 72; s.group(x, gy, w, 41 * 6)
        for i, n in enumerate(("任务名称", "合并方式", "完成后通知", "失败时自动重试", "同时运行", "任务进度")):
            y = gy + i * 41; cy = y + 20.5
            if i: s.rule(x + 1, y, w - 2)
            s.text(x + 12, cy, n, 13)
            if i == 0: s.field(R - 190, cy - 13, 190, 26); e = s.text(R - 181, cy, "登录页重构", 12); s.caret(e, cy)
            if i == 1:
                ws = [52, 52, 64]; sx = R - 172; s.seg_bg(sx, cy - 13, 172, 26); px = sx + 2
                for j, (q, lab) in enumerate(zip(ws, ("手动", "自动", "每次询问"))):
                    if j == 1: s.seg_sel(px, cy - 11, q, 22)
                    s.text(px + q / 2 - s.tw(lab, 12, j == 1) / 2, cy, lab, 12, 1 if j == 1 else t.sec, s.seg_ink() if j == 1 else None, j == 1); px += q
            if i == 2: s.switch(R - 30, cy - 9, True)
            if i == 3: s.switch(R - 30, cy - 9, False)
            if i == 4: s.stepper(R - 86, cy - 12, 86, 24)
            if i == 5: s.progress(R - 190, cy, 152, .62); s.text(R - s.tw("62%", 12), cy, "62%", 12, t.sec)
        s.checkbox(x + 2, 328, True); s.text(x + 24, 335.5, "使用独立工作树", 12); s.checkbox(x + 142, 328, False); s.text(x + 164, 335.5, "完成后删除分支", 12)
        s.notice(x, 354, w, 32); s.line([(x + 12, 376), (x + 18, 364), (x + 24, 376), (x + 12, 376)], t.warn, 1, 1.3); s.text(x + 33, 370, "2 个文件有冲突，合并前需要处理", 12)
        s.box(SIDE, 405, W - SIDE, 1, 0, t.ink, .08)
        s.text(x + 2, 430, "跳过", 12, t.sec); pw = s.tw("开始运行", 12, True) + 24 + s.primary_extra(); s.primary(x + w - pw, 416, pw, 28, "开始运行")
        s.secondary(x + w - pw - 8 - 72, 416, 72, 28, "预览差异"); s.extra(); return s.im

class B(A):
    code, name, note = "B", "花脉", "平时全是墨色；只有选中、焦点和进度处出现一道从冰川蓝到柔雾粉的细线"
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 6, s.t.ink, .06); s.box(x, y + 6, 2.5, h - 12, 1.2, s.grad(True))
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 5, s.t.ink, .10); s.box(x + 10, y + h - 2, w - 20, 2, 1, s.grad())
    def switch(s, x, y, on):
        if on: s.box(x, y, 30, 18, 9, s.grad()); s.box(x + 14, y + 2, 14, 14, 7, (255, 255, 255))
        else: A.switch(s, x, y, on)
    def checkbox(s, x, y, on):
        if on: s.box(x, y, 15, 15, 3, s.grad()); s.check(x, y, (255, 255, 255) if s.t.light else hx("1d1d1e"))
        else: A.checkbox(s, x, y, on)
    def progress(s, x, y, w, p):
        s.box(x, y - 1.5, w, 3, 1.5, s.t.ink, .12); s.box(x, y - 1.5, w * p, 3, 1.5, s.grad())
    def field(s, x, y, w, h): s.box(x, y, w, h, 6, s.t.ink, .05); s.edge(x - 1, y - 1, w + 2, h + 2, 7, s.grad(), 1, 1.5)
    def status(s, x, y, st, i):
        if st == 0: s.edge(x + 1, y + 1, 12, 12, 6, s.grad(), 1, 2)
        else: A.status(s, x, y, st, i)

class C(A):
    code, name, note = "C", "四瓣", "绣球小花由四片萼片组成：2×2 小格成为选中、勾选、加载和进度的统一记号"
    def flo(s, x, y, z=4, al=(1, 1, 1, 1), g=1):
        for q, (i, j) in enumerate(((0, 0), (1, 0), (1, 1), (0, 1))):
            if al[q]: s.box(x + i * (z + g), y + j * (z + g), z, z, z * .28, s.t.petals[q] if al[q] > .3 else s.t.ink, al[q])
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 6, s.t.ink, .08); s.flo(x + w - 18, y + h / 2 - 4.5)
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 5, s.t.ink, .13); s.flo(x + 4, y + h / 2 - 3.2, 2.8, g=.8)
    def switch(s, x, y, on):
        s.box(x, y, 30, 18, 5, s.t.ink, .16 if on else .10); s.edge(x, y, 30, 18, 5, s.t.ink, .22)
        if on: s.flo(x + 15.5, y + 3.5, 5)
        else: s.flo(x + 3.5, y + 3.5, 5, (.28,) * 4)
    def checkbox(s, x, y, on):
        s.edge(x, y, 15, 15, 3.5, s.t.ink, .5 if on else .38)
        if on: s.flo(x + 3, y + 3, 4)
    def progress(s, x, y, w, p):
        n = 13; q = w / n
        for i in range(n):
            f = p * n - i; s.flo(x + i * q, y - 4, 3.6, tuple(1 if f > k / 4 + .1 else .16 for k in range(4)), .8)
    def status(s, x, y, st, i): s.flo(x + 1, y + 1, 5.4, {0: (1, 1, .55, .16), 1: (.16, .16, .16, 1), 2: (1, 1, 1, 1)}[st], 1.2)
    def field(s, x, y, w, h): s.box(x, y, w, h, 6, s.t.ink, .05); s.edge(x - 1, y - 1, w + 2, h + 2, 7, s.t.petals[1], 1, 1.5)

class D(A):
    code, name, note = "D", "点阵", "控件直接由发光方格拼成，小圆角、单一强调色；像一块小型像素屏"
    def setup(s): s.r = 3; s.acc = s.t.petals[0]
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 3, s.t.ink, .07); s.cells(x + w - 17, y + 7, 3, 4, 3, 1, lambda i, j: (s.acc, (.3, .6, 1)[i]))
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 2, s.acc, .20); s.edge(x, y, w, h, 2, s.acc, .75)
    def switch(s, x, y, on):
        s.cells(x - 5, y + 1.5, 7, 3, 4, 1, lambda i, j: ((s.acc, 1) if on and i > 3 else (s.acc, .28) if on else (s.t.ink, .75 if i < 3 else .16)))
    def checkbox(s, x, y, on): s.cells(x, y, 3, 3, 4.3, 1, lambda i, j: (s.acc, 1) if on and (i, j) not in ((0, 0), (1, 0), (0, 2)) else (s.t.ink, .20))
    def progress(s, x, y, w, p):
        n = 30; s.cells(x, y - 5, n, 2, 4, 1.07, lambda i, j: (s.acc, 1 if i + j * .5 < p * n - 2 else .55) if i + j * .5 < p * n else (s.t.ink, .13))
    def stepper(s, x, y, w, h):
        A.stepper(s, x - 40, y, w, h); s.cells(x + 54, y + 5, 5, 2, 5.4, 1.2, lambda i, j: (s.acc, 1) if j or 0 or True and i < 3 else (s.t.ink, .15)) if 0 else s.cells(x + 54, y + 9, 5, 1, 5.6, 1, lambda i, j: (s.acc, 1) if i < 3 else (s.t.ink, .16))
    def status(s, x, y, st, i):
        ring = {(0, 0): 0, (1, 0): 1, (2, 0): 2, (2, 1): 3, (2, 2): 4, (1, 2): 5, (0, 2): 6, (0, 1): 7}
        if st == 0: s.cells(x, y, 3, 3, 4, 1, lambda i, j: (s.acc, (.15 + .85 * (ring[(i, j)] / 7) ** 1.6)) if (i, j) in ring else (s.acc, 0))
        elif st == 1: s.cells(x, y, 3, 3, 4, 1, lambda i, j: (s.t.warn, 1) if i == 1 and j != 1 or (i, j) == (1, 1) else (s.t.ink, .14))
        else: s.cells(x, y, 3, 3, 4, 1, lambda i, j: (s.t.ink, .62))

class E(A):
    code, name, note = "E", "土壤", "花色随土壤变化：每个工作树有自己的花色，淡淡染到整个界面；左侧任务各带本色"
    def setup(s):
        s.r = 6; t = s.t; s.acc = t.petals[1]; q = (.09, .035) if t.light else (.13, .06)
        t.side = mix(t.side, s.acc, q[0]); t.main = mix(t.main, s.acc, q[1])
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 6, s.acc, .22)
    def group(s, x, y, w, h): s.box(x, y, w, h, 9, s.acc, .06); s.edge(x, y, w, h, 9, s.acc, .22)
    def rule(s, x, y, w): s.box(x, y, w, 1, 0, s.acc, .13)
    def seg_bg(s, x, y, w, h): s.box(x, y, w, h, 6, s.acc, .12)
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 5, s.acc, .32)
    def primary(s, x, y, w, h, txt): s.box(x, y, w, h, 6, s.acc if not s.t.light else mix(s.acc, (0, 0, 0), .22)); s.text(x + 12, y + 14, txt, 12, 1, hx("1b1a2c") if not s.t.light else (255, 255, 255), True)
    def switch(s, x, y, on):
        A.switch(s, x, y, on)
    def status(s, x, y, st, i):
        c = (s.t.petals[1], s.t.petals[3], s.t.petals[0])[i]; s.box(x - 9, y - 3, 3, 34, 1.5, c); k, s.acc = s.acc, c; A.status(s, x, y, st, i); s.acc = k

class Fx(A):
    code, name, note = "F", "夜光", "光从控件底部透上来：选中项像被点亮的花瓣，未选中的安静不发光"
    def setup(s): s.r = 7; s.acc = s.t.petals[1]
    def lit(s, x, y, w, h, r, c, top=.03, bot=.42):
        m = s.mask(w, h, r); g = Image.linear_gradient("L").resize(m.size).point(lambda v: round(255 * (top + (bot - top) * (v / 255) ** 1.7)))
        from PIL import ImageChops
        s.put(x, y, ImageChops.multiply(m, g), c)
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 7, s.t.ink, .05); s.lit(x, y, w, h, 7, s.grad()); s.box(x + 7, y + h - 1.2, w - 14, 1.2, .6, s.grad())
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 5, s.t.ink, .06); s.lit(x, y, w, h, 5, s.acc, .05, .55); s.box(x + 5, y + h - 1.2, w - 10, 1.2, .6, s.acc)
    def switch(s, x, y, on):
        if not on: return A.switch(s, x, y, on)
        s.box(x, y, 30, 18, 9, s.t.ink, .10); s.lit(x, y, 30, 18, 9, s.grad(), .35, 1); s.box(x + 14, y + 2, 14, 14, 7, (255, 255, 255))
    def progress(s, x, y, w, p):
        s.box(x, y - 3, w, 6, 3, s.t.ink, .10); s.box(x, y - 3, w * p, 6, 3, s.grad(cs=s.t.petals[:3]), .85); s.box(x + w * p - 5, y - 3, 6, 6, 3, (255, 255, 255), .9)
    def primary(s, x, y, w, h, txt):
        cs = [hx("d3e9ff"), hx("e4e0ff"), hx("f7ddf0")] if not s.t.light else [hx("2f6fae"), hx("5d5ec6"), hx("9150ab")]
        s.box(x, y, w, h, 7, s.grad(cs=cs)); s.text(x + 12, y + 14, txt, 12, 1, hx("22213a") if not s.t.light else (255, 255, 255), True)
    def status(s, x, y, st, i):
        if st == 0: s.box(x, y, 14, 14, 7, s.acc, .18); s.box(x + 2, y + 2, 10, 10, 5, s.acc, .3); s.box(x + 4, y + 4, 6, 6, 3, s.acc)
        else: A.status(s, x, y, st, i)

class G(A):
    code, name, note = "G", "提示符", "图标中心的 >_ 成为界面语法：尖括号指示当前项，粉色光标表示焦点，字符式控件"
    mono = True
    def setup(s): s.r = 3; s.acc = s.t.petals[3]
    def nav_sel(s, x, y, w, h): s.text(x + 6, y + h / 2 - .5, ">", 14, 1, s.acc, True)
    def nav_x(s): return 10
    def nav_hover(s, x, y, w, h): s.box(x, y, w, h, 3, s.t.ink, .05)
    def group(s, x, y, w, h): s.box(x, y, w, 1, 0, s.t.ink, .14); s.box(x, y + h, w, 1, 0, s.t.ink, .14)
    def seg_bg(s, x, y, w, h): pass
    def seg_sel(s, x, y, w, h): s.text(x + 3, y + h / 2 - .5, "[", 14, 1, s.acc, True); s.text(x + w - 11, y + h / 2 - .5, "]", 14, 1, s.acc, True)
    def switch(s, x, y, on):
        q = "[on]" if on else "[off]"; s.text(x + 30 - s.tw(q, 13, on), y + 9, q, 13, 1 if on else s.t.mut, s.acc if on else None, on)
    def checkbox(s, x, y, on): s.text(x - 3, y + 7, "[x]" if on else "[ ]", 12.5, 1 if on else s.t.mut, s.acc if on else None, on)
    def progress(s, x, y, w, p):
        n = 19; s.cells(x, y - 5, n, 1, 7, 1.05, lambda i, j: (s.t.ink, .85) if i < int(p * n) else ((s.acc, 1) if i == int(p * n) else (s.t.ink, .12)), 0)
        for i in range(n): 
            pass
    def field(s, x, y, w, h): s.box(x, y, w, h, 3, s.t.ink, .05); s.box(x, y + h - 1.5, w, 1.5, 0, s.acc)
    def caret(s, x, y): s.box(x + 2, y + 4, 8, 2.2, 0, s.acc)
    def title(s, x, cy, txt): e = s.text(x, cy, txt, 21, bold=True); s.box(e + 5, cy + 7, 12, 3, 0, s.acc)
    def primary_extra(s): return 20
    def primary(s, x, y, w, h, txt): s.box(x, y, w, h, 3, s.t.ink); s.text(x + 10, y + 13.5, ">_", 12, 1, hx("c04a7c") if not s.t.light else hx("ff99c0"), True); s.text(x + 32, y + 14, txt, 12, 1, s.t.main, True)
    def status(s, x, y, st, i):
        q, c = ((">_", s.acc), ("? ", s.t.warn), ("ok", s.t.ink))[st]; s.text(x, y + 7, q, 12, 1 if st < 2 else s.t.mut, c, st < 2)

class Hx(A):
    code, name, note = "H", "花瓣纸", "没有描边，靠带一点长春花色的表面明度分层；圆角更大，更柔和亲切"
    def setup(s):
        s.r = 9; t = s.t; s.acc = t.petals[1]
        t.side, t.main = (hx("e9e9f6"), hx("f7f7fc")) if t.light else (hx("262632"), hx("1d1d27"))
    def bg(s): s.box(0, 0, SIDE, H, 0, s.t.side)
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 10, s.acc, .28 if not s.t.light else .24)
    def group(s, x, y, w, h): s.box(x, y, w, h, 14, (255, 255, 255) if s.t.light else s.acc, 1 if s.t.light else .07)
    def rule(s, x, y, w): pass
    def seg_bg(s, x, y, w, h): s.box(x, y, w, h, 13, s.acc, .13)
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 11, (255, 255, 255) if s.t.light else s.acc, 1 if s.t.light else .38)
    def stepper(s, x, y, w, h): s.box(x, y, w, h, 12, s.acc, .13); k = s.edge; s.edge = lambda *a: None; A.stepper(s, x, y, w, h); s.edge = k
    def field(s, x, y, w, h): s.box(x - 2, y - 2, w + 4, h + 4, 11, s.acc, .35); s.box(x, y, w, h, 9, s.t.main)
    def progress(s, x, y, w, p): s.box(x, y - 4, w, 8, 4, s.acc, .16); s.box(x, y - 4, w * p, 8, 4, s.acc)
    def primary(s, x, y, w, h, txt): s.box(x, y, w, h, 14, s.t.ink); s.text(x + 12, y + 14, txt, 12, 1, s.t.main, True)
    def secondary(s, x, y, w, h, txt): s.box(x, y, w, h, 14, s.acc, .18); s.text(x + 12, y + 14, txt, 12, .95)
    def notice(s, x, y, w, h): s.box(x, y, w, h, 10, s.t.warn, .15)

class I(A):
    code, name, note = "I", "花边", "控件保持墨色，窗口边缘长出一小片静止的像素花园；特色来自固定的留白处"
    def setup(s): s.r = 6; s.acc = s.t.petals[1]
    def garden(s, x0, y0, cols, rows, fn, pit=9):
        def cell(i, j):
            e, hue = fn(i, j); n = math.sin(i * 12.99 + j * 78.23) * 43758.5; n -= math.floor(n); e = e * (.62 + .6 * n)
            return (mix(s.petal(hue), (255, 255, 255), max(0, e - .75) * (1.6 if not s.t.light else .5)), min(1, e)) if e > .05 else (s.t.ink, .035)
        s.cells(x0, y0, cols, rows, pit - 2, 2, cell, 1)
    def bg(s):
        A.bg(s); s.garden(1, H - 9 * 9 + 1, 20, 9, lambda i, j: (max(0, 1.05 - math.hypot((i - 4) / 7.5, (j - 9) / 6.2)) + max(0, .85 - math.hypot((i - 17) / 5, (j - 9.5) / 5)), i / 19))
        s.garden(W - 9 * 17 + 1, 1, 17, 7, lambda i, j: (max(0, 1.0 - math.hypot((i - 14) / 9, (j + 1) / 6)), .35 + i / 26))

class J(A):
    code, name, note = "J", "花心", "取图标中心的靛紫做品牌主色：主按钮、选中和开关都是它，焦点用粉色"
    def setup(s): s.r = 6; s.acc = hx("6b5bb5") if s.t.light else hx("7d6cd0")
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 6, s.acc, .18 if s.t.light else .42)
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 5, s.acc)
    def seg_ink(s): return (255, 255, 255)
    def progress(s, x, y, w, p): s.box(x, y - 2.5, w, 5, 2.5, s.t.ink, .12); s.box(x, y - 2.5, w * p, 5, 2.5, s.acc); s.box(x + w * p - 5, y - 2.5, 5, 5, 2.5, s.t.petals[3])
    def field(s, x, y, w, h): k, s.acc = s.acc, s.t.petals[3]; A.field(s, x, y, w, h); s.acc = k
    def caret(s, x, y): s.box(x + 1, y - 7, 1.6, 14, 0, s.t.petals[3])
    def primary(s, x, y, w, h, txt): s.box(x, y, w, h, 6, hx("6b5bb5")); s.text(x + 12, y + 14, txt, 12, 1, (255, 255, 255), True)
    def status(s, x, y, st, i): k, s.acc = s.acc, s.t.petals[3]; A.status(s, x, y, st, i); s.acc = k

BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
class Kx(A):
    code, name, note = "K", "网点", "用抖动网点代替透明度：选中、进度和禁用靠点的疏密区分，单色，像早期像素界面"
    def setup(s): s.r = 3; s.acc = s.t.ink
    def dith(s, x, y, w, h, fn, c=None, a=1., z=1.5):
        for j in range(int(h / z)):
            for i in range(int(w / z)):
                if fn(i * z / w, j * z / h) * 16 > BAYER[j % 4][i % 4] + .5: s.box(x + i * z, y + j * z, z, z, 0, c or s.t.ink, a)
    def nav_sel(s, x, y, w, h): s.dith(x + w * .42, y, w * .58, h, lambda u, v: u * .8, a=.62); s.box(x, y, 2, h, 0, s.t.ink)
    def seg_bg(s, x, y, w, h): s.edge(x, y, w, h, 3, s.t.ink, .25)
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 2, s.t.ink)
    def seg_ink(s): return s.t.main
    def switch(s, x, y, on):
        s.edge(x, y, 30, 18, 3, s.t.ink, .9 if on else .4)
        if on: s.dith(x + 3, y + 3, 12, 12, lambda u, v: .3 + u * .5); s.box(x + 15, y + 3, 12, 12, 1, s.t.ink)
        else: s.box(x + 3, y + 3, 12, 12, 1, s.t.ink, .45)
    def checkbox(s, x, y, on):
        if on: s.box(x, y, 15, 15, 2, s.t.ink); s.check(x, y, s.t.main)
        else: s.edge(x, y, 15, 15, 2, s.t.ink, .4)
    def progress(s, x, y, w, p): s.dith(x, y - 4.5, w, 9, lambda u, v: 1 if u < p - .1 else (max(.12, 1 - (u - p + .1) * 6)), a=.9)
    def field(s, x, y, w, h): s.edge(x, y, w, h, 3, s.t.ink, .95, 1.5)
    def notice(s, x, y, w, h): s.edge(x, y, w, h, 3, s.t.warn, .6); s.dith(x + w * .6, y + 1, w * .4 - 1, h - 2, lambda u, v: u * .45, s.t.warn, .7)
    def status(s, x, y, st, i): s.edge(x + 1, y + 1, 12, 12, 2, s.t.warn if st == 1 else s.t.ink, .8); s.dith(x + 2.5, y + 2.5, 9, 9, lambda u, v: (.5, 0, 1)[st])

class L(A):
    code, name, note = "L", "切角", "按钮、选中项和面板的角用像素台阶收边；轮廓有辨识度，内部仍然干净"
    def setup(s): s.r = 6; s.acc = s.t.petals[0]
    def mask(s, w, h, r):
        m = Image.new("L", (max(1, round(w * K)), max(1, round(h * K))), 255); d = ImageDraw.Draw(m)
        q = 0 if r < 1.5 else (1.5 if r < 5 or min(w, h) < 14 else 2)
        if q:
            for a, b in ((2 * q, q), (q, 2 * q)) if min(w, h) >= 14 else ((q, q),):
                a, b = round(a * K), round(b * K); X, Y = m.width, m.height
                for bx in ((0, 0, a - 1, b - 1), (X - a, 0, X, b - 1), (0, Y - b, a - 1, Y), (X - a, Y - b, X, Y)): d.rectangle(bx, fill=0)
        return m
    def edge(s, x, y, w, h, r, c, a=.12, t=1):
        from PIL import ImageChops
        m = s.mask(w, h, r); e = m
        for dx, dy in ((t, 0), (-t, 0), (0, t), (0, -t), (t, t), (-t, -t), (t, -t), (-t, t)):
            z = Image.new("L", m.size, 0); z.paste(m, (round(dx * K), round(dy * K))); e = ImageChops.darker(e, z)
        s.put(x, y, ImageChops.subtract(m, e), c, a)
    def nav_sel(s, x, y, w, h): s.box(x, y, w, h, 6, s.acc, .20)
    def group(s, x, y, w, h): s.box(x, y, w, h, 9, s.t.ink, .03); s.edge(x, y, w, h, 9, s.t.ink, .20)
    def seg_sel(s, x, y, w, h): s.box(x, y, w, h, 4, s.t.ink, .18)
    def switch(s, x, y, on): s.box(x, y, 30, 18, 6, s.acc if on else s.t.ink, 1 if on else .2); s.box(x + (14 if on else 3), y + 3, 13, 12, 3, (255, 255, 255))
    def checkbox(s, x, y, on):
        if on: s.box(x, y, 15, 15, 3, s.acc); s.check(x, y, hx("16202c") if not s.t.light else (255, 255, 255))
        else: s.edge(x, y, 15, 15, 3, s.t.ink, .45)
    def progress(s, x, y, w, p): s.box(x, y - 3, w, 6, 2, s.t.ink, .13); s.box(x, y - 3, w * p, 6, 2, s.acc)

def head(d, cls, x, y, z, ink, sub):
    f = lambda n, q: ImageFont.truetype(F + n, round(q * z))
    d.text((x, y), f"{cls.code}  {cls.name}", font=f("msyhbd.ttc", 17), fill=ink); d.text((x, y + 27 * z), cls.note, font=f("msyh.ttc", 12), fill=sub)

def main():
    ALL = [A, B, C, D, E, Fx, G, Hx, I, J, Kx, L]; res = {}
    for c in ALL:
        ims = [c(l).scene().resize((W * 2, H * 2), Image.LANCZOS) for l in (False, True)]; res[c.code] = ims
        g, top = 24 * 2, 68 * 2; sheet = Image.new("RGB", (W * 4 + g * 3, H * 2 + top + g), hx("111113")); d = ImageDraw.Draw(sheet)
        head(d, c, g, 28, 2, hx("f0f0f0"), hx("aaaaaf"))
        for i, im in enumerate(ims): sheet.paste(im, (g + i * (W * 2 + g), top))
        sheet.save(f"{OUT}/{c.code}.png")
    for m, nm in enumerate(("dark", "light")):
        for part, grp in enumerate((ALL[:6], ALL[6:])):
            g, top = 28, 66; sheet = Image.new("RGB", (W * 2 + g * 3, (H + top) * 3 + g), hx("111113") if not m else hx("dcdce2")); d = ImageDraw.Draw(sheet)
            for i, c in enumerate(grp):
                x, y = g + i % 2 * (W + g), (H + top) * (i // 2); head(d, c, x, y + 14, 1, hx("f0f0f0") if not m else hx("222226"), hx("aaaaaf") if not m else hx("55555c"))
                sheet.paste(res[c.code][m].resize((W, H), Image.LANCZOS), (x, y + top))
            sheet.save(f"{OUT}/overview-{nm}-{part + 1}.png")
main()
