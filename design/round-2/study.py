"""Natsu control and material study. Run without flags for the mouse preview."""

import argparse
from functools import lru_cache
from pathlib import Path
import subprocess
import tempfile
import time

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[2] / "natsu/crates/natsu-gpui/assets"
STYLES = {"M": "嵌入", "N": "透光", "O": "清透"}
SIZE = (900, 640)
K = 4
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)


@lru_cache(None)
def font(size, bold=False, mono=False):
    name = (
        ("consolab.ttf" if bold else "consola.ttf") if mono else ("msyhbd.ttc" if bold else "msyh.ttc")
    )
    return ImageFont.truetype("C:/Windows/Fonts/" + name, round(size * K))


class TaskPage:
    """One layout shared by all three studies. The type layer never distorts."""

    def __init__(self, light, scale):
        self.art = Image.new("RGBA", tuple(i * K for i in SIZE))
        self.d = ImageDraw.Draw(self.art)
        self.rects = []
        self.labels = []
        self.light = light
        self.ink = self.color("f3f4f6", "22232a")
        self.dim = self.color("ced0d7", "494b58")
        self.muted = self.color("bfc2ca", "525566")
        self.accent = self.color("b4caff", "4963bf")
        self.warn = self.color("ffc576", "935216")
        self.linecolor = self.color("44454a", "dfe0e5")
        self.chrome()
        self.sidebar()
        self.form()
        self.art = self.art.resize(tuple(int(i * scale) for i in SIZE), Image.Resampling.LANCZOS)

    def color(self, dark, light):
        return "#" + (light if self.light else dark)

    @staticmethod
    def at(x, y):
        return round((x + 30) * K), round((y + 30) * K)

    def glass(self, kind, x, y, w, h, radius):
        self.rects.append(f"{kind} {x} {y} {w} {h} {radius}")

    def text(self, x, y, string, size=13, color=None, bold=False, anchor="l", mono=False):
        f = font(size, bold, mono)
        origin = self.at(x, y + size * 0.36)
        bounds = self.d.textbbox(origin, string, f, anchor=anchor + "s")
        self.labels.append((string, color or self.ink, tuple(p / K for p in bounds)))
        self.d.text(origin, string, color or self.ink, f, anchor=anchor + "s")
        return x + f.getlength(string) / K

    def box(self, x, y, w, h, r, color, *, border=0):
        x0, y0 = self.at(x, y)
        x1, y1 = self.at(x + w, y + h)
        self.d.rounded_rectangle(
            (x0, y0, x1 - 1, y1 - 1),
            round(r * K),
            outline=color if border else None,
            width=round(border * K),
            fill=None if border else color,
        )

    def dot(self, x, y, r, color):
        self.box(x - r, y - r, r * 2, r * 2, r, color)

    def line(self, points, color=None, width=1.4):
        c = color or self.ink
        self.d.line([self.at(*p) for p in points], c, round(width * K), joint="curve")
        for x, y in (points[0], points[-1]):
            self.dot(x, y, width / 2, c)

    def check(self, x, y, color):
        self.line([(x - 4, y), (x - 1.1, y + 2.8), (x + 4.4, y - 3.1)], color, 1.65)

    def plus(self, x, y, color, size=4.5):
        self.line([(x - size, y), (x + size, y)], color)
        self.line([(x, y - size), (x, y + size)], color)

    def chrome(self):
        c = self.dim
        for i, color in enumerate(("ff6059", "ffbd44", "28c840")):
            x = 23 + i * 20
            self.dot(x, 25, 6.2, "#" + color)
            self.line([(x - 1.6, 20.7), (x + 1.5, 20.7)], "#ffffff70", 0.65)
        for x, dx in [(103, -2), (778, 2)]:
            self.box(x - 8, 18.5, 16, 13, 3, c, border=1.4)
            self.line([(x + dx, 19.5), (x + dx, 30.5)], c, 1.25)
        for x, s in [(141, 1), (171, -1)]:
            self.line(
                [(x + 2 * s, 19.8), (x - 3 * s, 25), (x + 2 * s, 30.2)],
                c if s == 1 else self.muted,
                1.6,
            )
        logo = (
            Image.open(ASSETS / "natsu.png")
            .convert("RGBA")
            .resize((25 * K, 25 * K), Image.Resampling.LANCZOS)
        )
        self.art.alpha_composite(logo, self.at(375, 12.5))
        self.text(405, 24.5, "Natsu", 14, bold=True)
        self.line([(454, 24), (457, 27), (460, 24)], c)
        self.plus(739, 25, c, 6)
        for x in (808, 813, 818):
            self.dot(x, 25, 1.42, c)

    def sidebar(self):
        self.glass("nav", 12, 55, 177, 34, 10)
        for i, name in enumerate(("会话", "差异", "终端", "设置")):
            y = 72 + i * 38
            c = self.ink if i == 0 else self.dim
            x = 33
            if i == 0:
                self.line(
                    [
                        (x - 4, y + 5),
                        (x - 4, y + 8),
                        (x, y + 5),
                        (x + 4.5, y + 5),
                        (x + 7, y + 3),
                        (x + 7, y - 3.5),
                        (x + 5, y - 6),
                        (x - 5, y - 6),
                        (x - 7, y - 3.5),
                        (x - 7, y + 3),
                        (x - 4, y + 5),
                    ],
                    c,
                    1.35,
                )
                for xx in (x - 3, x, x + 3):
                    self.dot(xx, y - 0.3, 0.73, c)
            elif i == 1:
                self.plus(x - 3, y - 3, c, 3.6)
                self.line([(x - 0.5, y + 4), (x + 6, y + 4)], c)
            elif i == 2:
                self.box(x - 7.5, y - 6.5, 15, 13, 3, c, border=1.3)
                self.line([(x - 4, y - 2.3), (x - 1.5, y), (x - 4, y + 2.3)], c, 1.3)
                self.line([(x + 0.6, y + 2.1), (x + 3.8, y + 2.1)], c, 1.3)
            else:
                for dy, dx in ((-3.5, 3), (3.5, -3)):
                    self.line([(x - 7, y + dy), (x + 7, y + dy)], c, 1.25)
                    self.dot(x + dx, y + dy, 2.4, c)
            self.text(53, y, name, 13, c, i == 0)
        self.box(24, 218, 154, 0.6, 0, self.color("595b63", "c7c9d4"))
        self.text(24, 242, "并行任务", 11.5, self.muted, True)
        self.plus(171, 242, self.muted, 4.25)
        for i, (task, state) in enumerate(
            (
                ("登录页重构", "Claude  ·  运行中"),
                ("补充测试", "Codex  ·  等待确认"),
                ("更新文档", "Gemini  ·  已完成"),
            )
        ):
            x, y = 33, 273 + i * 51
            if i == 0:
                self.dot(x, y, 6.6, self.color("565f7b", "cdd9fa"))
                self.dot(x, y, 3.65, self.accent)
            elif i == 1:
                self.box(x - 5.5, y - 5.5, 11, 11, 5.5, self.warn, border=1.6)
            else:
                self.check(x, y, self.dim)
            self.text(53, y, task, 13)
            self.text(53, y + 18, state, 11.5, self.muted)

    def form(self):
        self.glass("pane", 203, 50, 625, 518, 17)
        self.text(227, 83, "登录页重构", 21, bold=True)
        self.text(228, 110, "设置这项任务怎样运行，以及完成后怎样合并。", 12, self.dim)
        self.glass("tag", 691, 73, 113, 29, 14.5)
        self.text(721, 87.5, "feat/login", 12, self.ink, mono=True)
        for x, y in ((705, 83), (705, 92), (713, 84)):
            self.box(x - 1.65, y - 1.65, 3.3, 3.3, 1.65, self.ink, border=1.15)
        self.line([(705, 84.6), (705, 90.5)], self.ink, 1.2)
        self.line([(706.3, 90.9), (710, 89.8), (712.3, 87.6), (713, 85.5)], self.ink, 1.2)
        self.glass("group", 223, 134, 585, 92, 12)
        self.glass("group", 223, 238, 585, 180, 12)
        rows = [157, 203, 260.5, 305.5, 350.5, 395.5]
        for label, cy in zip(
            ("任务名称", "合并方式", "完成后通知", "失败时自动重试", "同时运行", "任务进度"), rows
        ):
            self.text(241, cy, label, 13)
        for y in (180, 283, 328, 373):
            self.box(241, y, 549, 0.6, 0, self.linecolor)

        self.glass("input", 577, 143, 213, 28, 8)
        self.box(576, 142, 215, 30, 9, self.accent, border=1.55)
        end = self.text(588, 157, "登录页重构", 12.5)
        self.box(end + 2, 150, 1.3, 14, 0.5, self.accent)
        self.glass("track", 594, 188, 196, 30, 10)
        self.glass("segment", 655, 190, 56, 26, 8)
        for i, (x, word) in enumerate(((625, "手动"), (683, "自动"), (749, "每次询问"))):
            self.text(x, 203, word, 12, self.ink if i == 1 else self.dim, i == 1, "m")
        for y, on in [(260.5, True), (305.5, False)]:
            self.glass("on" if on else "off", 756, y - 10, 34, 20, 10)
            self.glass("thumb", 772 if on else 758, y - 8, 16, 16, 8)
        self.glass("stepper", 698, 337.5, 92, 26, 8)
        self.line([(709, 350.5), (717, 350.5)], self.ink)
        self.text(744, 350.5, "3", 13, self.ink, False, "m", True)
        self.plus(775, 350.5, self.ink, 4)
        self.box(577, 393, 170, 5, 2.5, self.color("46484f", "dcdfe8"))
        for j in range(103):
            l, h = (
                ((109, 180, 240), (192, 161, 235))
                if not self.light
                else ((65, 128, 207), (136, 103, 191))
            )
            tone = tuple(round(a + (b - a) * j / 102) for a, b in zip(l, h))
            self.box(577 + j, 393, 5, 5, 2.5, tone)
        self.dot(681.5, 395.5, 2.25, self.color("eff6ff", "554295"))
        self.text(790, 395.5, "62%", 13, self.dim, False, "r", True)
        self.box(227, 433.5, 15, 15, 4, self.accent)
        self.check(234.5, 441, self.color("26283b", "ffffff"))
        self.text(250, 441, "使用独立工作树", 12.5)
        self.box(382, 433.5, 15, 15, 4, self.color("8c8f97", "858897"), border=1.25)
        self.text(405, 441, "完成后删除分支", 12.5)
        self.glass("notice", 223, 465, 585, 36, 10)
        self.line([(240, 489), (247, 476.5), (254, 489), (240, 489)], self.warn, 1.35)
        self.line([(247, 481.3), (247, 484.4)], self.warn, 1.28)
        self.dot(247, 486.6, 0.74, self.warn)
        self.text(264, 483, "2 个文件有冲突，合并前需要处理", 12.5, self.ink)
        self.text(229, 534, "跳过", 12.5, self.dim)
        self.glass("button", 617, 518, 87, 32, 10)
        self.text(660.5, 534, "预览差异", 12.5, self.ink, False, "m")
        self.glass("primary", 714, 518, 94, 32, 10)
        self.text(761, 534, "开始运行", 12.5, self.color("1a2033", "ffffff"), True, "m")


class Renderer:
    def __init__(self, exe, style="N", light=False, scale=2):
        self.ui = TaskPage(light, scale)
        self.proc = subprocess.Popen(
            [exe, str(scale), "light" if light else "dark", str(list(STYLES).index(style))],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            creationflags=HIDDEN,
        )
        self.proc.stdin.write(("\n".join(self.ui.rects) + "\n\n").encode())
        self.scale = scale

    def material(self, dt=0, pointer=(-1, -1)):
        x, y = pointer
        self.proc.stdin.write(f"{dt} {x} {y}\n".encode())
        self.proc.stdin.flush()
        w, h = self.ui.art.size
        pixels = self.proc.stdout.read(w * h * 3)
        return Image.frombytes("RGB", (w, h), pixels)

    def frame(self, dt=0, pointer=(-1, -1)):
        background = self.material(dt, pointer)
        background.paste(self.ui.art, mask=self.ui.art)
        return background

    def close(self):
        self.proc.stdin.close()
        self.proc.stdout.close()
        if self.proc.wait():
            raise RuntimeError("Renderer exited unexpectedly")


def stills(exe, styles):
    overview = Image.new("RGB", (1800, 3 * 701), "#16171b")
    pen = ImageDraw.Draw(overview)
    notes = [
        "像素留在侧栏和选中项，正文保持深磨砂。",
        "同一片花园照亮面板缝隙，圆角接住附近的颜色。",
        "降低磨砂强度，保留玻璃下的方格和边缘折射。",
    ]
    for style in styles:
        i = list(STYLES).index(style)
        y = i * 701
        pen.text(
            (31, y + 30), f"{style}   {STYLES[style]}", font=font(5, True), fill="#f6f6f9", anchor="lm"
        )
        pen.text((146, y + 31), notes[i], font=font(3.75), fill="#c6c8d1", anchor="lm")
        for light in (False, True):
            r = Renderer(exe, style, light)
            im = r.frame()
            im.save(HERE / f"{style}-{'light' if light else 'dark'}.png", compress_level=4)
            overview.paste(im.resize(SIZE, Image.Resampling.LANCZOS), (900 * light, y + 61))
            r.close()
    if set(styles) == set(STYLES):
        overview.save(HERE / "overview.png")


def trajectory(t):
    # Move across the exposed garden, through the seam and over the small lenses.
    points = [
        (1.5, -1, 503),
        (2.45, 93, 499),
        (3.4, 203, 479),
        (4.6, 219, 259),
        (4.95, 249, 232),
        (6.8, 672, 232),
        (7.45, 695, 210),
        (8.35, 775, 259),
        (9.25, 801, 176),
        (10.2, 770, 84),
        (11.1, 842, 58),
    ]
    for (a, x0, y0), (b, x1, y1) in zip(points, points[1:]):
        if a <= t < b:
            u = (t - a) / (b - a)
            s = u * u * (3 - 2 * u)
            return x0 + s * (x1 - x0), y0 + s * (y1 - y0)
    return -1, -1


def clip(exe):
    fps = 30
    r = Renderer(exe, scale=1.5)
    w, h = r.ui.art.size
    command = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        f"{w}x{h}",
        "-r",
        str(fps),
        "-i",
        "-",
        "-an",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-crf",
        "15",
        "-preset",
        "fast",
        "-movflags",
        "+faststart",
        str(HERE / "N-motion.mp4"),
    ]
    with subprocess.Popen(command, stdin=subprocess.PIPE, creationflags=HIDDEN) as enc:
        for i in range(fps * 13):
            x, y = trajectory(i / fps)
            im = r.frame(1 / fps, (x, y))
            if x >= 0:
                points = [
                    ((x + 30 + dx) * r.scale, (y + 30 + dy) * r.scale)
                    for dx, dy in (
                        (0, 0),
                        (0, 17),
                        (4.5, 13),
                        (8, 20),
                        (11, 18.5),
                        (7.5, 11.6),
                        (13.8, 11.6),
                    )
                ]
                ImageDraw.Draw(im).polygon(points, "#11131a", "#ffffff", width=2)
            enc.stdin.write(im.tobytes())
    r.close()
    if enc.returncode:
        raise RuntimeError("ffmpeg failed")


def preview(exe):
    import tkinter as tk
    from PIL import ImageTk

    root = tk.Tk()
    root.title("Natsu   /   玻璃与像素花园")
    root.resizable(False, False)
    scale = 1.5 if root.winfo_screenheight() >= 1100 and root.winfo_screenwidth() >= 1450 else 1
    canvas = tk.Label(root, bd=0, highlightthickness=0, bg="#17181b")
    canvas.pack()
    strip = tk.Frame(root, bg="#17181b", padx=14, pady=10)
    strip.pack(fill="x")
    state = {"mode": "N", "light": False, "paused": False, "pointer": (-1, -1)}
    renderer = None
    buttons = {}
    last = time.monotonic()

    def display(img):
        if not hasattr(canvas, "photo"):
            canvas.photo = ImageTk.PhotoImage(img)
            canvas.configure(image=canvas.photo)
        else:
            canvas.photo.paste(img)

    def change(key):
        nonlocal renderer, last
        if key in STYLES:
            state["mode"] = key
        else:
            state[key] = not state[key]
        if key != "paused":
            if renderer:
                renderer.close()
            renderer = Renderer(exe, state["mode"], state["light"], scale)
            display(renderer.frame())
        last = time.monotonic()
        for name in STYLES:
            buttons[name].configure(bg="#434960" if name == state["mode"] else "#27282e")
        buttons["light"].configure(text="切到深色" if state["light"] else "切到浅色")
        buttons["paused"].configure(text="继续" if state["paused"] else "暂停")

    def tick():
        nonlocal last
        now = time.monotonic()
        if not state["paused"] and root.winfo_viewable():
            display(renderer.frame(min(0.1, now - last), state["pointer"]))
        last = now
        root.after(max(1, round(1000 * (1 / 30 - (time.monotonic() - now)))), tick)

    def motion(e):
        state["pointer"] = e.x / scale - 30, e.y / scale - 30

    def shortcut(e):
        key = e.keysym.upper()
        if key in STYLES:
            change(key)
        elif key == "L":
            change("light")
        elif key == "SPACE":
            change("paused")
        elif key == "ESCAPE":
            root.destroy()
        return "break"

    for key, title in [*((k, f"{k}   {v}") for k, v in STYLES.items()), ("light", ""), ("paused", "")]:
        b = tk.Button(
            strip,
            text=title,
            command=lambda k=key: change(k),
            font=("Microsoft YaHei UI", 10),
            foreground="#efeff3",
            background="#27282e",
            relief="flat",
            activebackground="#535b75",
            activeforeground="white",
            padx=13,
            pady=4,
            bd=0,
            takefocus=False,
            cursor="hand2",
        )
        b.pack(side="left", padx=4)
        buttons[key] = b
    tk.Label(
        strip,
        text="移动鼠标试光   ·   L 深浅色   ·   空格暂停   ·   Esc 退出",
        foreground="#b8baca",
        background="#17181b",
        font=("Microsoft YaHei UI", 9),
    ).pack(side="right")
    canvas.bind("<Motion>", motion)
    canvas.bind("<Leave>", lambda _: state.update(pointer=(-1, -1)))
    root.bind("<KeyPress>", shortcut)
    change("N")
    root.after(35, tick)
    try:
        root.mainloop()
    finally:
        renderer.close()


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--stills", nargs="+", choices=STYLES)
    cli.add_argument("--clip", action="store_true")
    args = cli.parse_args()
    with tempfile.TemporaryDirectory(prefix="natsu-glass-") as tmp:
        exe = Path(tmp) / "study.exe"
        subprocess.run(
            ["rustc", "--edition", "2024", "-O", HERE / "glass.rs", "-o", exe],
            check=True,
            creationflags=HIDDEN,
        )
        if args.stills:
            stills(exe, args.stills)
        if args.clip:
            clip(exe)
        if not (args.stills or args.clip):
            preview(exe)


if __name__ == "__main__":
    main()
