"""Natsu study 3. The two previous studies stay reproducible."""

from contextlib import contextmanager
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent / "round-2"))
from study import TaskPage, K, SIZE, HIDDEN


@dataclass(frozen=True)
class Palette:
    name: str
    accent: str
    wash: str
    run: str
    glyph: str
    label: str
    thumb: str


# P to S use identical geometry. P uses a single hue, Q an independent cue,
# R a translucent tinted action, and S separates the rail from its thumb.
COLORS = {
    "P": (
        "青瓷",
        "007c75 ddf2ee 005c58 87f5d9 f5fffc ffffff",
        "5cd5be 223e3f 86e6cf 005a50 0f312e 123631",
    ),
    "Q": (
        "朱墨",
        "c24426 fceae3 302b2b ff8261 fffbf8 ffffff",
        "ff8b67 492e2a f9eee7 b83615 302221 391f18",
    ),
    "R": (
        "鸢尾",
        "5247d1 eceaff e6e4ff 6252ec 352698 ffffff",
        "b1a6ff 373357 423b72 c4bdff f1eeff 272445",
    ),
    "S": (
        "青柠",
        "2a3d39 ebf1d7 dbf785 44600b 233411 ddf88c",
        "dbf783 37412c dcf78a 44600b 233411 27312a",
    ),
}


def palette(code, light):
    name, day, night = COLORS[code]
    return Palette(name, *["#" + c for c in (day if light else night).split()])


@lru_cache(None)
def face(size, weight, mono):
    f = ImageFont.truetype(
        "C:/Windows/Fonts/" + ("CascadiaMono.ttf" if mono else "NotoSansSC-VF.ttf"), round(size * K)
    )
    if not mono:
        f.set_variation_by_axes([weight])
    return f


DIFF = """ import { useState } from "react";
 import { useNavigate } from "react-router";
-import { authenticate } from "../api";
+import { signIn, type Credentials } from "../auth/session";
+import { handleCredentials } from "../auth/forms";
+import { Field } from "../ui/Field";

 export function Login() {
   const navigate = useNavigate();
-  const [username, setUsername] = useState("");
-  const [password, setPassword] = useState("");
+  const [pending, setPending] = useState(false);
+  const [error, setError] = useState<string>();

-  async function submit() {
-    await authenticate(username, password);
-    navigate("/");
+  async function submit(credentials: Credentials) {
+    if (pending) return;
+    setPending(true);
+    setError(undefined);
+    try {
+      await signIn(credentials);
+      navigate("/", { replace: true });
+    } catch {
+      setError("Check your email and password.");
+    } finally {
+      setPending(false);
+    }
   }

   return (
-    <form onSubmit={submit}>
-      <input type="text" value={username} />
-      <input type="password" value={password} />
-      <button>Continue</button>
+    <form onSubmit={handleCredentials(submit)}>
+      <Field name="email" autoComplete="username" />
+      <Field name="password" type="password" />
+      {error && <p role="alert">{error}</p>}
+      <button disabled={pending}>Continue</button>
     </form>
   );
 }""".splitlines()
DIFF = [row or " " for row in DIFF]
VISIBLE = 21


class Page(TaskPage):
    def __init__(
        self,
        scale=2,
        light=True,
        code="P",
        page="task",
        notify=True,
        retry=False,
        amount=3,
        offset=0,
        selected=1,
    ):
        self.scale, self.light, self.code, self.page = scale, light, code, page
        self.art = Image.new("RGBA", tuple(i * K for i in SIZE))
        self.d = ImageDraw.Draw(self.art)
        self.labels, self.rects, self.sliders = [], [], []
        self.p = palette(code, light)
        self.selected = selected
        self.ink = self.color("eef0f4", "20262c")
        self.dim = self.color("c8cbd3", "454f5b")
        self.muted = self.color("bfc3cd", "535d68")
        self.accent = self.p.accent
        self.warn = self.color("f6c07c", "98520a")
        self.rule = self.color("42444b", "e2e6e9")
        self.paper = self.color("1d1f25", "f8f9fa")
        self.group = self.color("26292e", "fefefe")
        self.chrome()
        if page == "sheet":
            self.samples(notify)
        else:
            self.sidebar()
            if page == "diff":
                self.diff(offset)
            else:
                self.task(notify, retry, amount)
        self.art = self.art.resize(tuple(int(i * scale) for i in SIZE), Image.Resampling.LANCZOS)

    def text(self, x, y, string, size=13, color=None, bold=False, anchor="l", mono=False):
        weight = 620 if bold else (425 if self.light else 400)
        font = face(size, weight, mono)
        origin = self.at(x, y + size * (0.355 if mono else 0.365))
        bounds = self.d.textbbox(origin, string, font, anchor=anchor + "s")
        self.labels.append((string, color or self.ink, tuple(p / K for p in bounds)))
        self.d.text(origin, string, color or self.ink, font, anchor=anchor + "s")
        return x + font.getlength(string) / K

    def surface(self, kind, color, x, y, w, h, r):
        self.rects.append(f"{kind} {color[1:]} {x} {y} {w} {h} {r}")

    def layout(self):
        guards = [f"text 000000 {l-30} {t-30} {r-l} {b-t} 2" for _, _, (l, t, r, b) in self.labels]
        guards += [f"text 000000 {x+165} {y-6} 31 12 2" for x, y, _ in self.sliders]
        header = "layout " + ("light" if self.light else "dark")
        return ("\n".join([header, *self.rects, *guards]) + "\n\n").encode()

    def sidebar(self):
        active = 1 if self.page == "diff" else 0
        for i, name in enumerate(("会话", "差异", "终端", "设置")):
            y = 72 + i * 37
            if i == active:
                self.surface("nav", self.p.wash, 13, y - 16, 177, 32, 6.5)
                self.box(14, y - 7, 2, 14, 1, self.accent)
            c = self.ink if i == active else self.dim
            x = 33
            if i == 0:
                self.box(x - 7, y - 6, 14, 11.5, 3, c, border=1.25)
                for xx in (x - 3, x, x + 3):
                    self.dot(xx, y - 0.25, 0.7, c)
            elif i == 1:
                self.plus(x - 3, y - 3, c, 3.4)
                self.line([(x - 0.5, y + 4), (x + 6, y + 4)], c, 1.25)
            elif i == 2:
                self.box(x - 7.5, y - 6, 15, 12.5, 2.6, c, border=1.25)
                self.line([(x - 4, y - 2), (x - 1.5, y), (x - 4, y + 2)], c, 1.25)
                self.line([(x + 0.6, y + 2), (x + 3.8, y + 2)], c, 1.25)
            else:
                for dy, dx in ((-3.5, 3), (3.5, -3)):
                    self.line([(x - 7, y + dy), (x + 7, y + dy)], c, 1.2)
                    self.dot(x + dx, y + dy, 2.2, c)
            self.text(53, y, name, 13, c, i == active)
        self.box(24, 215, 154, 0.6, 0, self.color("54565d", "cfd4da"))
        self.text(24, 239, "并行任务", 11.5, self.muted, True)
        self.plus(171, 239, self.muted, 4)
        tasks = (
            ("登录页重构", "Claude   ·   运行中"),
            ("补充测试", "Codex   ·   等待确认"),
            ("更新文档", "Gemini   ·   已完成"),
        )
        for i, (title, status) in enumerate(tasks):
            x, y = 33, 270 + i * 51
            if i == 0:
                self.box(x - 5.4, y - 5.4, 10.8, 10.8, 5.4, self.accent, border=1.35)
                self.dot(x, y, 2.2, self.accent)
            elif i == 1:
                self.box(x - 5.4, y - 5.4, 10.8, 10.8, 5.4, self.warn, border=1.35)
            else:
                self.check(x, y, self.dim)
            self.text(53, y, title)
            self.text(53, y + 18, status, 11.5, self.muted)

    def switch(self, x, y, on, p):
        # Preserve a 32x26 hit area, with a smaller optical footprint.
        self.box(x, y - 8, 30, 16, 6.5, p.accent if on else self.color("5c6068", "c6ccd2"))
        self.box(
            x + (15.5 if on else 2.5),
            y - 5.75,
            12,
            11.5,
            4,
            p.thumb if on else self.color("f6f8fa", "ffffff"),
        )

    def actions(self, right, y, p):
        x = right - 103
        self.surface("button", self.color("2e3036", "fcfdfe"), x - 94, y - 14, 86, 28, 6)
        self.text(x - 51, y, "预览差异", 12.5, self.ink, False, "m")
        self.surface("primary", p.run, x, y - 14, 103, 28, 6)
        self.d.polygon(
            [self.at(x + 15.5, y - 5), self.at(x + 23.5, y), self.at(x + 15.5, y + 5)], fill=p.glyph
        )
        self.text(x + 59.5, y, "开始运行", 12.5, p.label, True, "m")

    def task(self, notify, retry, amount):
        self.surface("pane", self.paper, 203, 50, 625, 518, 12)
        self.text(227, 83, "登录页重构", 21, bold=True)
        self.text(228, 110, "设置这项任务怎样运行，以及完成后怎样合并。", 12, self.dim)
        self.surface("tag", self.color("2f3037", "fafafb"), 693, 75, 112, 25, 6)
        self.text(720, 87.5, "feat/login", 12, self.ink, mono=True)
        for x, y in ((706, 83), (706, 92), (714, 84)):
            self.box(x - 1.65, y - 1.65, 3.3, 3.3, 1.65, self.dim, border=1.15)
        self.line([(706, 84.6), (706, 90.5)], self.dim, 1.2)
        self.line([(707.3, 90.9), (711, 89.8), (713.3, 87.6), (714, 85.5)], self.dim, 1.2)
        self.surface("group", self.group, 223, 134, 585, 92, 9)
        self.surface("group", self.group, 223, 238, 585, 180, 9)
        for label, y in zip(
            ("任务名称", "合并方式", "完成后通知", "失败时自动重试", "同时运行", "任务进度"),
            (157, 203, 260.5, 305.5, 350.5, 395.5),
        ):
            self.text(241, y, label)
        for y in (180, 283, 328, 373):
            self.box(241, y, 549, 0.6, 0, self.rule)
        self.surface("input", self.color("202126", "ffffff"), 577, 144, 213, 26, 5)
        self.box(576.5, 143.5, 214, 27, 5.5, self.accent, border=1.1)
        end = self.text(588, 157, "登录页重构", 12.5)
        self.box(end + 2, 150, 1.1, 14, 0, self.accent)
        self.segment(594, 203)
        self.switch(760, 260.5, notify, self.p)
        self.switch(760, 305.5, retry, self.p)
        self.surface("stepper", self.color("292c32", "fcfdfd"), 698, 338.5, 92, 24, 5)
        self.line([(709, 350.5), (717, 350.5)], self.ink, 1.15)
        self.text(744, 350.5, str(amount), 12.5, self.ink, False, "m", True)
        self.plus(775, 350.5, self.ink, 3.7)
        self.box(577, 394, 170, 3, 1.5, self.color("454953", "e3e7eb"))
        self.box(577, 394, 105.5, 3, 1.5, self.accent)
        self.text(790, 395.5, "62%", 12.5, self.dim, False, "r", True)
        self.box(227, 434, 14, 14, 3, self.accent)
        self.check(234, 441, self.p.thumb)
        self.text(249, 441, "使用独立工作树", 12.5)
        self.box(382, 434, 14, 14, 3, self.color("969ca5", "88919c"), border=1.15)
        self.text(404, 441, "完成后删除分支", 12.5)
        self.surface("notice", self.color("342d25", "fff6e9"), 223, 465, 585, 36, 7)
        self.line([(240, 489), (247, 476.5), (254, 489), (240, 489)], self.warn, 1.3)
        self.line([(247, 481.3), (247, 484.4)], self.warn, 1.25)
        self.dot(247, 486.6, 0.74, self.warn)
        self.text(264, 483, "2 个文件有冲突，合并前需要处理", 12.5)
        self.text(229, 534, "跳过", 12.5, self.dim)
        self.actions(808, 534, self.p)

    def segment(self, x, y):
        self.surface("track", self.color("1c1e23", "eff1f4"), x, y - 13, 196, 26, 6)
        start, width = [(2, 58), (61, 56), (118, 76)][self.selected]
        self.surface("segment", self.color("41444d", "ffffff"), x + start, y - 11, width, 22, 4.5)
        for i, (dx, word) in enumerate(((31, "手动"), (89, "自动"), (155, "每次询问"))):
            self.text(
                x + dx,
                y,
                word,
                12,
                self.ink if i == self.selected else self.dim,
                i == self.selected,
                "m",
            )

    def samples(self, notify):
        for i, code in enumerate(COLORS):
            p = palette(code, self.light)
            x, y = 17 + (i % 2) * 410, 50 + (i // 2) * 262
            self.surface("group", self.group, x, y, 396, 248, 10)
            self.text(x + 21, y + 28, code, 15, p.accent, True, mono=True)
            self.text(x + 44, y + 28, p.name, 15, self.ink, True)
            for j, color in enumerate((p.accent, p.wash, p.run)):
                self.box(x + 318 + j * 20, y + 21, 16, 14, 2.5, color)
            self.box(x + 21, y + 53, 354, 0.75, 0, self.rule)
            for cy, label in ((78, "合并方式"), (119, "完成后通知"), (160, "磨砂强度")):
                self.text(x + 21, y + cy, label)
            self.segment(x + 179, y + 78)
            self.switch(x + 345, y + 119, notify, p)
            self.sliders.append((x + 179, y + 160, p))
            self.box(x + 21, y + 185, 354, 0.75, 0, self.rule)
            self.actions(x + 375, y + 216, p)

    def diff(self, offset):
        self.surface("pane", self.paper, 203, 50, 625, 518, 12)
        self.text(226, 79, "登录页重构", 16, bold=True)
        self.text(330, 79, "/", 14, self.muted)
        self.text(350, 79, "预览差异", 13, self.dim)
        self.surface("button", self.group, 727, 66, 80, 26, 5.5)
        self.text(767, 79, "返回任务", 12, self.ink, False, "m")
        self.surface("paper", self.group, 219, 106, 593, 443, 8)
        self.line([(236, 122), (240, 126), (244, 122)], self.dim, 1.3)
        self.text(257, 124, "src/views/Login.tsx", 12.5, self.ink, mono=True)
        plus, minus = self.color("80dcb4", "126a53"), self.color("f2a597", "993c35")
        self.text(715, 124, "+" + str(sum(l[0] == "+" for l in DIFF)), 12, plus, mono=True)
        self.text(760, 124, "−" + str(sum(l[0] == "-" for l in DIFF)), 12, minus, mono=True)
        self.box(220, 141, 591, 0.75, 0, self.rule)
        old = new = 1
        for i, line in enumerate(DIFF[: offset + VISIBLE]):
            sign, code = line[0], line[1:]
            if i >= offset:
                y = 156 + (i - offset) * 18.6
                if sign != " ":
                    bg = (
                        self.color("1e3630", "e4f6eb") if sign == "+" else self.color("3f292f", "ffefed")
                    )
                    self.box(220, y - 9.3, 591, 18.6, 0, bg)
                    self.text(293, y, sign, 12, plus if sign == "+" else minus, mono=True)
                if sign != "+":
                    self.text(248, y, str(old), 11, self.muted, False, "r", True)
                if sign != "-":
                    self.text(279, y, str(new), 11, self.muted, False, "r", True)
                if code:
                    indent = len(code) - len(code.lstrip())
                    self.text(312 + indent * 7.2, y, code.strip(), 12, self.ink, mono=True)
            old += int(sign != "+")
            new += int(sign != "-")
        self.box(
            804,
            149 + offset * 386 / len(DIFF),
            3,
            386 * VISIBLE / len(DIFF),
            1.5,
            self.color("737883", "bac1c8"),
        )

    def draw_sliders(self, im, frost):
        z = self.scale
        d = ImageDraw.Draw(im)
        for x, y, p in self.sliders:
            left, cy = round((x + 30) * z), round((y + 30) * z)
            tip = left + round(149 * z * frost)
            for width, color in ((149 * z, self.color("444953", "dfe4e9")), (tip - left, p.accent)):
                if width > 0:
                    d.rounded_rectangle((left, cy - z, left + width, cy + z), radius=z, fill=color)
            d.rounded_rectangle(
                (tip - 2.5 * z, cy - 7 * z, tip + 2.5 * z, cy + 7 * z),
                radius=1.8 * z,
                fill=p.accent,
                outline=self.group,
                width=max(1, round(0.7 * z)),
            )
            f = ImageFont.truetype("C:/Windows/Fonts/CascadiaMono.ttf", round(12 * z))
            d.text((left + 196 * z, cy + 4 * z), f"{round(100*frost)}%", self.dim, font=f, anchor="rs")


class Renderer:
    def __init__(self, exe, scale=2, **options):
        self.z = scale
        self.proc = subprocess.Popen(
            [exe, str(scale)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, creationflags=HIDDEN
        )
        self.configure(**options)

    def configure(self, **options):
        self.ui = Page(scale=self.z, **options)
        self.proc.stdin.write(self.ui.layout())

    def material(self, dt=0, pointer=(-1, -1), frost=0.60, busy=False):
        x, y = pointer
        self.proc.stdin.write(f"{dt} {x} {y} {frost} {int(busy)}\n".encode())
        self.proc.stdin.flush()
        w, h = self.ui.art.size
        return Image.frombytes("RGB", (w, h), self.proc.stdout.read(w * h * 3))

    def frame(self, dt=0, pointer=(-1, -1), frost=0.60, busy=False):
        im = self.material(dt, pointer, frost, busy)
        im.paste(self.ui.art, mask=self.ui.art)
        self.ui.draw_sliders(im, frost)
        return im

    def close(self):
        self.proc.stdin.close()
        self.proc.stdout.close()
        if self.proc.wait():
            raise RuntimeError("Material preview failed")


@contextmanager
def engine():
    with tempfile.TemporaryDirectory(prefix="natsu-frost-") as temp:
        exe = Path(temp) / "light.exe"
        subprocess.run(
            ["rustc", "--edition", "2024", "-O", HERE / "light.rs", "-o", exe],
            check=True,
            creationflags=HIDDEN,
        )
        yield exe


class Review:
    """All interactions are local to the design preview."""

    def __init__(self, exe, scale):
        self.page = dict(
            code="P", light=True, page="sheet", notify=True, retry=False, selected=1, amount=3, offset=0
        )
        self.r = Renderer(exe, scale, **self.page)
        self.frost = 0.60
        self.pointer = (-1, -1)
        self.drag = None
        self.paused = False
        self.dirty = False
        self.busy = 0.0

    def set(self, **opts):
        if any(self.page[k] != v for k, v in opts.items()):
            self.page.update(opts)
            self.dirty = True

    def change(self, key):
        if key in COLORS:
            self.set(code=key, page="task" if self.page["page"] == "sheet" else self.page["page"])
        elif key in ("sheet", "task", "diff"):
            self.set(page=key)
        elif key == "theme":
            self.set(light=not self.page["light"])
        elif key == "pause":
            self.paused = not self.paused

    def wheel(self, lines):
        if self.page["page"] == "diff":
            self.busy = 0.58
            self.set(offset=max(0, min(len(DIFF) - VISIBLE, self.page["offset"] + lines)))

    def move(self, x, y):
        self.pointer = (x, y)
        if self.drag is not None:
            self.frost = min(1, max(0, (x - self.drag) / 149))

    def click(self, x, y):
        self.move(x, y)
        page = self.page["page"]
        if page == "sheet":
            col, row = int((x - 17) // 410), int((y - 50) // 262)
            if col not in (0, 1) or row not in (0, 1):
                return
            dx, dy = x - 17 - col * 410, y - 50 - row * 262
            if dx > 396 or dy > 248:
                return
            code = list(COLORS)[2 * row + col]
            if abs(dy - 160) <= 13 and 170 < dx < 338:
                self.drag = 196 + col * 410
                self.move(x, y)
            elif abs(dy - 119) <= 14 and 336 < dx < 384:
                self.set(notify=not self.page["notify"])
            elif abs(dy - 78) <= 13 and 179 <= dx <= 375:
                self.set(selected=int(dx > 239) + int(dx > 296))
            else:
                dest = "diff" if abs(dy - 216) <= 14 and 178 < dx < 265 else "task"
                self.set(page=dest, code=code)
        elif 13 <= x <= 190:
            for cy, dest in [(72, "task"), (109, "diff"), (183, "sheet")]:
                if abs(y - cy) <= 16:
                    self.change(dest)
        elif page == "diff":
            if 727 <= x <= 807 and abs(y - 79) <= 14:
                self.change("task")
        elif abs(y - 534) <= 15 and 610 <= x <= 704:
            self.change("diff")
        elif abs(y - 203) <= 13 and 594 <= x <= 790:
            self.set(selected=int(x > 654) + int(x > 711))
        elif 754 <= x <= 796 and abs(y - 260.5) < 14:
            self.set(notify=not self.page["notify"])
        elif 754 <= x <= 796 and abs(y - 305.5) < 14:
            self.set(retry=not self.page["retry"])
        elif abs(y - 350.5) < 13 and 698 <= x <= 790:
            delta = int(x >= 760) - int(x <= 728)
            self.set(amount=max(1, min(9, self.page["amount"] + delta)))

    def draw(self, dt):
        if self.dirty:
            self.r.configure(**self.page)
            self.dirty = False
        dt = 0 if self.paused else min(0.1, dt)
        self.busy = max(0, self.busy - dt)
        return self.r.frame(dt, self.pointer, self.frost, self.busy > 0)


def preview(exe):
    import tkinter as tk
    from PIL import ImageTk

    root = tk.Tk()
    root.title(
        "Natsu    /    配色与磨砂    ·    P Q R S 选色    ·    L 深浅    ·    空格暂停    ·    Esc 退出"
    )
    root.resizable(False, False)
    z = 1.5 if root.winfo_screenheight() >= 1130 and root.winfo_screenwidth() >= 1450 else 1
    demo = Review(exe, z)
    bg = "#1e2126"
    canvas = tk.Label(root, bd=0, highlightthickness=0, bg=bg)
    canvas.pack()
    tools = tk.Frame(root, bg=bg, padx=8, pady=9)
    tools.pack(fill="x")
    buttons = {}
    level = tk.IntVar(value=60)
    last = time.monotonic()
    last_frost = None

    def style():
        for key, b in buttons.items():
            active = key == demo.page["page"] or (
                demo.page["page"] != "sheet" and key == demo.page["code"]
            )
            b.configure(bg="#4c5667" if active else "#2c3038")
        buttons["theme"].configure(text="深色" if demo.page["light"] else "浅色")
        buttons["pause"].configure(text="继续" if demo.paused else "暂停")

    def tick():
        nonlocal last, last_frost
        now = time.monotonic()
        if root.winfo_viewable() and (demo.dirty or not demo.paused or last_frost != demo.frost):
            im = demo.draw(now - last)
            if hasattr(canvas, "photo"):
                canvas.photo.paste(im)
            else:
                canvas.photo = ImageTk.PhotoImage(im)
                canvas.configure(image=canvas.photo)
            last_frost = demo.frost
        last = now
        root.after(max(2, round(1000 * (1 / 30 - (time.monotonic() - now)))), tick)

    def choose(key):
        demo.change(key)
        style()

    def shortcut(e):
        k = e.keysym.upper()
        if k == "ESCAPE":
            root.destroy()
        elif k in COLORS:
            choose(k)
        elif k in ("1", "2", "3", "L", "SPACE"):
            choose({"1": "sheet", "2": "task", "3": "diff", "L": "theme", "SPACE": "pause"}[k])
        elif k in ("DOWN", "UP"):
            demo.wheel(3 if k == "DOWN" else -3)

    def motion(e):
        demo.move(e.x / z - 30, e.y / z - 30)
        if demo.drag is not None:
            level.set(round(100 * demo.frost))

    def press(e):
        demo.click(e.x / z - 30, e.y / z - 30)
        motion(e)
        style()

    tabs = [("sheet", "对照"), ("task", "任务"), ("diff", "差异")] + [
        (k, k + " " + v[0]) for k, v in COLORS.items()
    ]
    for key, word in tabs + [("theme", "深色"), ("pause", "暂停")]:
        b = tk.Button(
            tools,
            text=word,
            command=lambda k=key: choose(k),
            font=("Microsoft YaHei UI", 10),
            fg="#f5f6f8",
            bg=bg,
            activeforeground="white",
            activebackground="#485469",
            padx=9,
            pady=4,
            relief="flat",
            bd=0,
            takefocus=False,
            cursor="hand2",
        )
        b.pack(side="left", padx=(9 if key in ("P", "theme") else 2, 2))
        buttons[key] = b
    tk.Label(tools, text="磨砂", fg="#dde0e2", bg=bg, font=("Microsoft YaHei UI", 10)).pack(
        side="left", padx=(10, 2)
    )
    tk.Scale(
        tools,
        from_=0,
        to=100,
        variable=level,
        showvalue=False,
        orient="horizontal",
        bg=bg,
        troughcolor="#424a56",
        activebackground="#dfe3e6",
        width=12,
        sliderlength=12,
        length=100,
        bd=0,
        highlightthickness=0,
        command=lambda v: setattr(demo, "frost", int(v) / 100),
    ).pack(side="left", fill="x", expand=True, padx=6)
    canvas.bind("<Motion>", motion)
    canvas.bind("<Leave>", lambda e: demo.move(-1, -1) if demo.drag is None else None)
    canvas.bind("<ButtonPress-1>", press)
    canvas.bind("<ButtonRelease-1>", lambda e: setattr(demo, "drag", None))
    canvas.bind("<MouseWheel>", lambda e: demo.wheel(-3 if e.delta > 0 else 3))
    root.bind("<KeyPress>", shortcut)
    style()
    canvas.configure(width=round(SIZE[0] * z), height=round(SIZE[1] * z))
    canvas.photo = ImageTk.PhotoImage(demo.draw(0))
    canvas.configure(image=canvas.photo)
    root.after(32, tick)
    try:
        root.mainloop()
    finally:
        demo.r.close()


if __name__ == "__main__":
    with engine() as exe:
        preview(exe)
