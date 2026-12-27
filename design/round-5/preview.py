"""Interactive material study. All operations are local simulations."""

import time
import tkinter as tk
from PIL import ImageDraw, ImageTk
from ice import prev, Renderer, THEMES, engine, SIZE


class Review(prev.Review):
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
        self.m = self.r.motion
        self.frost = 0.55
        self.pointer = (-1, -1)
        self.drag = None
        self.paused = self.dirty = self.armed = False
        self.busy = 0.0
        self.focus = None

    def targets(self):
        if self.page["popup"]:
            return (
                [(359, 199, 65, 28)]
                + [(211, 246 + 38 * i, 218, 32) for i in range(6)]
                + [(217, 518, 159, 26)]
            )
        if self.page["page"] == "sheet":
            return [(32 + 409 * (i % 2), 61 + 173 * (i // 2), 140, 28) for i in range(6)]
        if self.page["page"] == "diff":
            return [(727, 66, 80, 26), (13, 522, 177, 40)]
        return [
            (594, 190, 196, 26),
            (754, 247, 42, 27),
            (754, 292, 42, 27),
            (700, 338, 27, 25),
            (761, 338, 27, 25),
            (611, 520, 86, 28),
            (705, 520, 103, 28),
            (13, 522, 177, 40),
        ]

    def key(self, key, shift=False):
        if key in ("TAB", "ISO_LEFT_TAB"):
            n = len(self.targets())
            self.focus = (
                (n - 1 if shift else 0)
                if self.focus is None
                else (self.focus + (-1 if shift else 1)) % n
            )
        elif key in ("RETURN", "SPACE") and self.focus is not None:
            x, y, w, h = self.targets()[self.focus]
            if self.page["popup"] and self.focus == 7:
                return
            previous = self.focus
            before = (self.page["page"], self.page["popup"])
            self.click(x + w / 2, y + h / 2)
            self.release(x + w / 2, y + h / 2)
            if before == (self.page["page"], self.page["popup"]):
                self.focus = previous
        elif key in ("LEFT", "RIGHT"):
            delta = 1 if key == "RIGHT" else -1
            if self.page["popup"] and self.focus == 7:
                self.frost = min(1.0, max(0.0, self.frost + delta * 0.05))
            elif self.focus == 0 and not self.page["popup"] and self.page["page"] == "task":
                self.set(selected=(self.page["selected"] + delta) % 3)
        elif key in ("UP", "DOWN") and self.page["popup"]:
            self.focus = ((self.focus or 1) - 1 + (1 if key == "DOWN" else -1)) % 6 + 1
        elif key in ("UP", "DOWN"):
            self.wheel(3 if key == "DOWN" else -3)
        elif key in THEMES:
            self.change(key)
        elif key in ("1", "2", "3", "L", "O", "M", "SPACE"):
            self.change(
                {
                    "1": "sheet",
                    "2": "task",
                    "3": "diff",
                    "L": "theme",
                    "O": "menu",
                    "M": "motion",
                    "SPACE": "pause",
                }[key]
            )
        self.dirty = True

    def change(self, key):
        self.focus = None
        self.drag = None
        self.armed = self.m.pressed = False
        if key == "motion":
            self.m.reduced = not self.m.reduced
        else:
            closing = self.page["popup"]
            super().change(key)
            if self.page["popup"]:
                self.focus = list(THEMES).index(self.page["code"]) + 1
            elif closing and self.page["page"] != "sheet":
                self.focus = len(self.targets()) - 1
        self.dirty = True

    def on_action(self, x, y):
        return (
            not self.page["popup"]
            and self.page["page"] == "task"
            and 705 <= x <= 808
            and 520 <= y <= 548
        )

    def click(self, x, y):
        self.focus = None
        if self.on_action(x, y):
            self.armed = self.m.pressed = not self.m.pending
            self.move(x, y)
        else:
            super().click(x, y)
        self.focus = None
        self.dirty = True

    def move(self, x, y):
        super().move(x, y)
        if self.armed:
            self.m.pressed = self.on_action(x, y)
        if self.armed or self.drag is not None:
            self.dirty = True

    def release(self, x, y):
        self.move(x, y)
        if self.armed and self.m.pressed:
            self.m.pending = 1.25
        self.drag = None
        self.m.pressed = self.armed = False
        self.dirty = True

    def draw(self, dt):
        self.m.dragging = self.drag
        if self.dirty:
            self.r.configure(**self.page)
            self.dirty = False
        if self.paused:
            for t in (self.m.retry, self.m.notify):
                t.advance(0.0, True)
        dt = min(0.1, dt) if not self.paused else 0.0
        self.busy = max(0, self.busy - dt)
        im = self.r.frame(dt, self.pointer, self.frost, self.busy > 0)
        if self.focus is not None:
            z = self.r.z
            x, y, w, h = self.targets()[self.focus]
            c = self.r.ui.p.accent
            ImageDraw.Draw(im).rounded_rectangle(
                ((x + 28) * z, (y + 28) * z, (x + w + 32) * z, (y + h + 32) * z),
                7 * z,
                outline=c,
                width=max(1, round(1.5 * z)),
            )
        return im


def preview(exe):
    root = tk.Tk()
    root.title(
        "Natsu UI     /     冰川蓝     ·     T U P Q R S 选色     ·     Tab 聚焦     ·     Esc 关闭"
    )
    root.resizable(False, False)
    z = 1.5 if root.winfo_screenheight() >= 1130 and root.winfo_screenwidth() >= 1450 else 1
    demo = Review(exe, z)
    base = "#1c2129"
    view = tk.Label(root, background=base, bd=0, highlightthickness=0)
    view.pack()
    bar = tk.Frame(root, bg=base, padx=6, pady=7)
    bar.pack(fill="x")
    controls = {}
    last = time.monotonic()

    def update():
        nonlocal last
        now = time.monotonic()
        m = demo.m
        if root.winfo_viewable() and (
            demo.dirty or (not demo.paused and (not m.reduced or m.pending > 0))
        ):
            im = demo.draw(now - last)
            if hasattr(view, "photo"):
                view.photo.paste(im)
            else:
                view.photo = ImageTk.PhotoImage(im)
                view.configure(image=view.photo)
            for name, b in controls.items():
                selected = (
                    name == demo.page["page"]
                    or name == "menu"
                    and demo.page["popup"]
                    or name == "motion"
                    and m.reduced
                    or name == "pause"
                    and demo.paused
                )
                b.configure(bg="#355777" if selected else "#2a313c")
            controls["theme"].configure(text="深色 L" if demo.page["light"] else "浅色 L")
            controls["pause"].configure(text="继续" if demo.paused else "暂停")
        last = now
        root.after(max(4, round(1000 * (1 / 30 - (time.monotonic() - now)))), update)

    for key, word in [
        ("sheet", "主题 1"),
        ("task", "任务 2"),
        ("diff", "差异 3"),
        ("menu", "外观 O"),
        ("theme", "深色 L"),
        ("motion", "减少动效 M"),
        ("pause", "暂停"),
    ]:
        b = tk.Button(
            bar,
            text=word,
            command=lambda k=key: demo.change(k),
            font=("Microsoft YaHei UI", 10),
            bg=base,
            fg="#f5f8ff",
            relief="flat",
            bd=0,
            padx=9,
            pady=4,
            takefocus=False,
            cursor="hand2",
        )
        b.pack(side="left", padx=3)
        controls[key] = b

    def keydown(e):
        key = e.keysym.upper()
        if key == "ESCAPE":
            if demo.page["popup"]:
                demo.change("menu")
            else:
                root.destroy()
        else:
            demo.key(key, bool(e.state & 1))
        return "break"

    for event, fn in [
        ("<Motion>", demo.move),
        ("<ButtonPress-1>", demo.click),
        ("<ButtonRelease-1>", demo.release),
    ]:
        view.bind(event, lambda e, func=fn: func(e.x / z - 30, e.y / z - 30))
    view.bind("<Leave>", lambda e: demo.move(-1, -1) if demo.drag is None else None)
    view.bind("<MouseWheel>", lambda e: demo.wheel(-3 if e.delta > 0 else 3))
    root.bind("<KeyPress>", keydown)
    view.configure(width=round(SIZE[0] * z), height=round(SIZE[1] * z))
    demo.dirty = True
    root.after(10, update)
    try:
        root.mainloop()
    finally:
        demo.r.close()


if __name__ == "__main__":
    with engine() as exe:
        preview(exe)
