"""Interactive material review. Nothing in this program runs a real user task."""

from pathlib import Path
import sys
import time

import cv2
import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent / "round-3"))
import explore as r3
from explore import engine, K, SIZE, Palette
from optics import Lens, backdrop, dim_document, pane_edge

cv2.setNumThreads(2)
ICES = {
    "T": (
        "冰川蓝",
        "176da9 eaf8ff 70c8ff 055c99 062f50 ffffff",
        "85d3ff 254562 74ceff 014569 042843 123955",
    ),
    "U": (
        "深海蓝",
        "155ea8 e1efff 0556ad cffaff ffffff ffffff",
        "78b9ff 223957 164d94 97e4ff ffffff 0b2945",
    ),
}
THEMES = {**ICES, **r3.COLORS}


def palette(code, light):
    name, day, night = THEMES[code]
    return Palette(name, *["#" + s for s in (day if light else night).split()])


def swatch(page, x, y, p):
    # Three small facets cut from the same palette as the controls.
    page.box(x, y, 20, 20, 5, p.wash)

    def fill(points, c):
        page.d.polygon([page.at(x + dx, y + dy) for dx, dy in points], fill=c)

    fill([(0, 13), (7, 8), (12, 8), (19, 4), (19, 14), (15, 19), (4, 19), (1, 17)], p.accent)
    fill([(2, 16), (11, 13), (19, 8), (19, 16), (16, 19), (5, 19)], p.run)
    page.box(x, y, 20, 20, 5, page.color("697585", "abbccd"), border=0.45)


class Page(r3.Page):
    def __init__(
        self,
        scale=2,
        light=True,
        code="T",
        page="task",
        notify=True,
        retry=False,
        selected=1,
        amount=3,
        offset=0,
        popup=False,
    ):
        self.scale, self.light, self.code, self.page = scale, light, code, page
        self.art = Image.new("RGBA", tuple(n * K for n in SIZE))
        self.d = ImageDraw.Draw(self.art)
        self.rects, self.sliders, self.labels, self.lenses = [], [], [], []
        self.p = palette(code, light)
        self.selected = selected
        self.ink = self.color("f4f7fc", "172537")
        self.dim = self.color("d5dfe9", "354758")
        self.muted = self.color("cad6e6", "304158")
        self.accent = self.p.accent
        self.warn = self.color("ffc582", "96501a")
        self.rule = self.color("3b404a", "dee5eb")
        self.paper = self.color("161b22", "f7f9fb")
        self.group = self.color("20252c", "fefeff")
        self.popup = popup
        self.chrome()
        if page == "sheet":
            self.sheet(notify)
        else:
            self.sidebar()
            if page == "diff":
                self.diff(offset)
            else:
                self.task(notify, retry, amount)
        self.art = self.reduce()
        if popup:
            self.overlay = Menu(scale, light, code)

    def reduce(self):
        return self.art.resize(tuple(int(n * self.scale) for n in SIZE), Image.Resampling.LANCZOS)

    def surface(self, kind, color, x, y, w, h, r):
        if kind in ("group", "pane", "notice", "paper", "input", "track"):
            return super().surface(kind, color, x, y, w, h, r)
        self.lenses.append(Lens(kind, color, (x, y, w, h, r), self.scale, self.light))

    def switch(self, x, y, on, p):
        track = p.accent if on else self.color("58626e", "bbc5cf")
        if on and p.name == "冰川蓝":
            track = self.color("76c7fe", "248fdd")
        self.surface("on" if on else "off", track, x, y - 8, 30, 16, 6.5)
        self.surface(
            "thumb", p.thumb if on else "#ffffff", x + (15.5 if on else 2.5), y - 5.75, 12, 11.5, 4
        )

    def sidebar(self):
        super().sidebar()
        self.surface("dock", self.color("19314e", "e2f3ff"), 13, 522, 177, 40, 9)
        swatch(self, 26, 532, self.p)
        self.text(55, 542, self.p.name, 13, self.ink, True)
        self.line([(162, 540), (166, 536.5), (170, 540)], self.dim, 1.3)
        self.line([(162, 545), (166, 548.5), (170, 545)], self.dim, 1.3)

    def sheet(self, notify):
        for i, key in enumerate(THEMES):
            x, y = 18 + 409 * (i % 2), 50 + 173 * (i // 2)
            p = palette(key, self.light)
            self.surface("group", self.group, x, y, 395, 160, 10)
            swatch(self, x + 19, y + 15, p)
            self.text(x + 48, y + 25, p.name, 14, bold=True)
            self.text(x + 376, y + 25, key, 12, self.muted, False, "r", True)
            self.switch(x + 20, y + 73, notify, p)
            self.text(x + 60, y + 73, "完成后通知", 12, self.dim)
            self.sliders.append((x + 180, y + 73, p))
            self.box(x + 19, y + 97, 357, 0.6, 0, self.rule)
            self.actions(x + 376, y + 128, p)

    def draw_sliders(self, im, frost):
        super().draw_sliders(im, frost)
        z = self.scale
        for x, y, p in self.sliders:
            if p.name != "冰川蓝":
                continue
            left, cy = round((x + 30) * z), round((y + 30) * z)
            tip = left + round(149 * z * frost)
            if tip - left > 6 * z:
                rail = Image.new("RGB", (tip - left - round(4 * z), 1))
                low, high = (
                    ((15, 98, 166), (45, 158, 226)) if self.light else ((84, 172, 252), (160, 237, 255))
                )
                rail.putdata(
                    [
                        tuple(round(a + (b - a) * v) for a, b in zip(low, high))
                        for v in np.linspace(0, 1, rail.width)
                    ]
                )
                im.paste(rail.resize((rail.width, round(2 * z))), (left, cy - round(z)))
            d = ImageDraw.Draw(im)
            d.line((tip - z, cy - 5 * z, tip - z, cy - 1 * z), self.color("defbff", "6acaff"), width=1)

    def paint(self, scene, pointer, glow, frost, probe=None):
        for lens in self.lenses:
            lens.draw(scene, scene, pointer, glow, frost)
        if probe is not None:
            probe(self, scene)
        im = Image.fromarray(scene)
        im.paste(self.art, mask=self.art)
        self.draw_sliders(im, frost)
        return im


class Menu(Page):
    """One transient surface over the composited content. Never affects document density."""

    def __init__(self, scale, light, code):
        self.scale, self.light, self.code = scale, light, code
        self.page = "menu"
        self.art = Image.new("RGBA", tuple(n * K for n in SIZE))
        self.d = ImageDraw.Draw(self.art)
        self.lenses, self.sliders, self.labels = [], [], []
        self.ink = self.color("f9fcff", "132235")
        self.dim = self.color("e1edf9", "233850")
        self.group = self.color("243143", "f2f8ff")
        self.glass = Lens("menu", self.color("152435", "eef8ff"), (201, 188, 238, 374, 13), scale, light)
        self.text(221, 213, "外观", 14, self.ink, True)
        self.text(418, 213, "切到深色" if light else "切到浅色", 12, self.dim, False, "r")
        self.box(221, 234, 198, 0.7, 0, self.color("566475", "bdccda"))
        for i, key in enumerate(THEMES):
            p = palette(key, light)
            cy = 262 + 38 * i
            if code == key:
                self.surface("choice", self.color("495e79", "ffffff"), 211, cy - 16, 218, 32, 6)
                self.check(411, cy, self.ink)
            else:
                self.text(414, cy, key, 11.5, self.dim, False, "r", True)
            swatch(self, 222, cy - 10, p)
            self.text(253, cy, p.name, 12.5, self.ink, code == key)
        self.box(221, 480, 198, 0.7, 0, self.color("566475", "bdccda"))
        self.text(221, 502, "磨砂强度", 12, self.dim)
        self.sliders.append((221, 531, palette(code, light)))
        self.art = self.reduce()

    def paint(self, im, pointer, glow, frost, probe=None):
        src = np.asarray(im)
        # Dim only the document. The overlay still samples the undimmed scene.
        out = dim_document(src, self.scale, self.light)
        self.glass.draw(out, src, pointer, glow, frost)
        return super().paint(out, pointer, glow, frost, probe)


class Renderer(r3.Renderer):
    def __init__(self, *args, **kwargs):
        self.lamp = 0
        self.last = None
        self.idle = 0
        self.at = None
        super().__init__(*args, **kwargs)

    def configure(self, **options):
        self.ui = Page(scale=self.z, **options)
        self.proc.stdin.write(self.ui.layout())

    def frame(self, dt=0, pointer=(-1, -1), frost=0.55, busy=False, probe=None):
        im = self.material(dt, pointer, frost, busy)
        if dt:
            self.idle = self.idle + dt if pointer == self.last else 0
            self.last = pointer
            if not busy and self.idle < 0.7 and 0 <= pointer[0] < 840 and 0 <= pointer[1] < 580:
                self.lamp += (1 - self.lamp) * (1 - np.exp(-dt / 0.08))
                self.at = pointer
            else:
                self.lamp *= np.exp(-dt / 0.29)
        ui = self.ui
        scene = backdrop(np.asarray(im), self.z, ui.light, frost, ui.page == "sheet")
        glow = self.lamp * (0.46 if ui.page == "diff" else 1.0)
        if ui.page != "sheet":
            pane_edge(scene, self.z, self.at, glow, ui.light)
        im = ui.paint(scene, self.at, glow, frost, probe)
        if ui.popup:
            im = ui.overlay.paint(im, self.at, glow, frost, probe)
        return im


class Review(r3.Review):
    def __init__(self, exe, scale):
        self.page = dict(
            code="T",
            light=True,
            page="task",
            notify=True,
            retry=False,
            selected=1,
            amount=3,
            offset=0,
            popup=False,
        )
        self.r = Renderer(exe, scale, **self.page)
        self.pointer = (-1, -1)
        self.frost = 0.55
        self.drag = None
        self.paused = self.dirty = False
        self.busy = 0.0

    def change(self, key):
        self.drag = None
        current = self.page["page"]
        if key in THEMES:
            self.set(code=key, page="task" if current == "sheet" else current, popup=False)
        elif key in ("sheet", "task", "diff"):
            self.set(page=key, popup=False)
        elif key == "menu":
            self.set(popup=not self.page["popup"], page="task" if current == "sheet" else current)
        else:
            super().change(key)

    def wheel(self, lines):
        if not self.page["popup"]:
            super().wheel(lines)

    def click(self, x, y):
        self.drag = None
        self.move(x, y)
        if self.page["popup"]:
            if not (201 <= x <= 439 and 188 <= y <= 562):
                self.change("menu")
            elif x > 360 and abs(y - 213) < 16:
                self.change("theme")
            elif 211 <= x <= 429 and 243 <= y < 471:
                self.change(list(THEMES)[int((y - 243) // 38)])
            elif 212 <= x <= 378 and abs(y - 531) < 14:
                self.drag = 221
                self.move(x, y)
        elif self.page["page"] == "sheet":
            col, row = int((x - 18) // 409), int((y - 50) // 173)
            if col not in (0, 1) or row not in (0, 1, 2):
                return
            dx, dy = x - 18 - 409 * col, y - 50 - 173 * row
            if dx > 395 or dy > 160:
                return
            if abs(dy - 73) < 14 and 171 <= dx <= 338:
                self.drag = 198 + 409 * col
                self.move(x, y)
            elif abs(dy - 73) < 14 and 12 <= dx <= 136:
                self.set(notify=not self.page["notify"])
            else:
                dest = "diff" if abs(dy - 128) <= 14 and 179 <= dx <= 265 else "task"
                self.set(page=dest, code=list(THEMES)[2 * row + col])
        elif 13 <= x <= 190 and (522 <= y <= 562 or abs(y - 183) < 16):
            self.change("menu")
        else:
            super().click(x, y)


def preview(exe):
    import tkinter as tk
    from PIL import ImageTk

    root = tk.Tk()
    root.title(
        "Natsu    /    液态玻璃    ·    O 外观    ·    T U P Q R S 选色    ·    L 深浅    ·    空格暂停    ·    Esc 关闭"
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
    level = tk.IntVar(value=round(100 * demo.frost))
    last = time.monotonic()
    last_frost = None

    def style():
        for key, b in buttons.items():
            active = key == demo.page["page"] or (key == "menu" and demo.page["popup"])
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
            if demo.page["popup"]:
                choose("menu")
            else:
                root.destroy()
        elif k == "O":
            choose("menu")
        elif k in THEMES:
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

    tabs = [("sheet", "对照  1"), ("task", "任务  2"), ("diff", "差异  3"), ("menu", "外观  O")]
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
        b.pack(side="left", padx=(9 if key in ("menu", "theme") else 2, 2))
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
