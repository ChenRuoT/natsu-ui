"""Round 5. A flat tint over a narrow refracting perimeter."""

from pathlib import Path
import sys
from dataclasses import dataclass, field
from functools import lru_cache

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent / "round-4"))
import glacier as prev
from glacier import THEMES, engine, palette, SIZE, r3
from optics import Lens, rgb, mix, byte, sat, bell, dim_document


class ButtonLens(Lens):
    """The face uses a single color. The rim sees the scene before this control."""

    def __init__(self, color, rect, z, light):
        super().__init__("tint", color, rect, z, light)
        self.edge = sat((self.shoulder - 0.45) / 0.55)
        self.light = light
        self.state = "rest"

    def draw(self, scene, source, pointer, glow, frost):
        dst = scene[self.top : self.bottom, self.left : self.right]
        bent = cv2.remap(source, self.mapx, self.mapy, cv2.INTER_LINEAR)
        face = self.color
        if self.state == "pressed":
            face = mix(face, rgb("086691"), 0.16)
        elif self.state == "disabled":
            face = rgb("d9e3ef" if self.light else "394758")
            pointer = None
        # No position-dependent lighting term inside the face.
        base = mix(face, bent.astype(np.float32), self.edge * (0.25 - 0.09 * frost))
        rim = mix(
            base, rgb("184574" if self.light else "badeff"), self.rim * (0.36 if self.light else 0.23)
        )
        shine = self.rim * (0.45 * self.key_light + 0.20 * np.abs(0.65 * self.nx + 0.76 * self.ny) ** 8)
        if pointer is not None:
            dx, dy = pointer[0] - self.x - self.u, pointer[1] - self.y - self.v
            near = bell(dx / 32) * bell(dy / 24)
            shine += glow * near * (0.66 * self.rim + 0.24 * self.inside) * self.edge
        if self.state == "pressed":
            shine *= 0.32
        rim = mix(rim, rgb("e9faff"), sat(shine))
        dst[:] = byte(mix(dst.astype(np.float32), rim, self.mask))


def tone(a, b, t):
    return "#" + bytes(byte(mix(rgb(a), rgb(b), t))).hex()


@dataclass
class Travel:
    start: float
    target: float
    time: float = 0.16

    @property
    def value(self):
        u = min(1.0, self.time / 0.16)
        return self.start + (self.target - self.start) * u * u * (3.0 - 2.0 * u)

    def set(self, value):
        if self.target != value:
            self.start, self.target, self.time = self.value, float(value), 0.0

    def advance(self, dt, still):
        self.time = 0.16 if still else min(0.16, self.time + dt)


@dataclass
class Motion:
    notify: Travel = field(default_factory=lambda: Travel(1.0, 1.0))
    retry: Travel = field(default_factory=lambda: Travel(0.0, 0.0))
    pressed: bool = False
    reduced: bool = False
    dragging: float | None = None
    pending: float = 0


def draw_switch(scene, x, y, p, light, z, t):
    # The knob briefly reveals the track it crosses. No overshoot or shadow.
    lens = 4 * t * (1.0 - t)
    ink = p.accent if p.name != "冰川蓝" else ("#248fdd" if light else "#76c7fe")
    track = tone("bbc5cf" if light else "58626e", ink, t)
    rail = Lens("on", track, (x, y - 8, 30, 16, 6.5), z, light)
    rail.draw(scene, scene, None)
    width = 12 + 2 * lens
    cx = x + 8.5 + 13 * t
    handle = Lens(
        "thumb", tone("ffffff", p.thumb, t), (cx - width / 2, y - 5.75, width, 11.5, 4), z, light
    )
    handle.tint = 0.97 - 0.46 * lens
    handle.draw(scene, scene, None)


@lru_cache(maxsize=4)
def mono(z):
    return ImageFont.truetype("C:/Windows/Fonts/CascadiaMono.ttf", round(12 * z))


def slider(im, x, y, p, frost, drag, z, light, dim):
    """The value is tied to the lens center. Magnification only affects the rail."""
    x0, cy = round((x + 30) * z), round((y + 30) * z)
    end = x0 + round(149 * z)
    tip = x0 + round(149 * z * frost)
    d = ImageDraw.Draw(im)
    h = max(2, round(2.25 * z))
    top = cy - h // 2
    d.rounded_rectangle((x0, top, end, top + h - 1), h // 2, "#b9cbdc" if light else "#506178")
    if tip > x0:
        d.rounded_rectangle((x0, top, tip, top + h - 1), h // 2, p.accent)
    d.text((x0 + 196 * z, cy + 4 * z), f"{round(frost*100)}%", dim, font=mono(z), anchor="rs")
    if not drag:
        d.rounded_rectangle(
            (tip - 3 * z, cy - 7 * z, tip + 3 * z, cy + 7 * z),
            radius=2 * z,
            fill=p.accent,
            outline="#effaff" if light else "#172534",
            width=max(1, round(0.8 * z)),
        )
        return
    # Keep the source in a small immutable tile to prevent sampling the lens itself.
    pad = round(z * 16)
    tile = np.array(im.crop((tip - pad, cy - pad, tip + pad, cy + pad)))
    axis = (np.arange(pad * 2, dtype=np.float32) + 0.5 - pad) / z
    u, v = axis[None, :], axis[:, None]
    dist = np.hypot(u / 10.0, v / 8.0)
    lens = sat((1 - dist) * 8 * z + 0.5)
    zoom = 0.54 + 0.60 * dist**3
    bent = cv2.remap(
        tile,
        pad - 0.5 + u * z * zoom,
        pad - 0.5 + v * z * zoom,
        cv2.INTER_LINEAR,
        borderMode=cv2.BORDER_REPLICATE,
    )
    glass = mix(bent.astype(np.float32), rgb("d4f3ff" if light else "5cb8e4"), 0.22)
    glass = mix(glass, rgb("275779" if light else "bbe9ff"), 0.62 * bell((dist - 0.94) / 0.085))
    glass = mix(glass, rgb("ffffff"), 0.75 * bell((dist - 0.83) / 0.085) * sat(-v / 6))
    im.paste(Image.fromarray(byte(mix(tile.astype(np.float32), glass, lens))), (tip - pad, cy - pad))


class Sliders:
    def draw_sliders(self, im, frost):
        for x, y, p in self.sliders:
            slider(im, x, y, p, frost, self.motion.dragging == x, self.scale, self.light, self.dim)


class Menu(Sliders, prev.Menu):
    def paint(self, im, pointer, glow, frost, probe=None):
        src = np.asarray(im)
        out = dim_document(src, self.scale, self.light)
        self.glass.draw(out, src, pointer, glow, frost)
        if pointer is not None:
            x, y = pointer
            if 211 <= x <= 429 and 243 <= y < 471:
                i = int((y - 243) // 38)
                if list(THEMES)[i] != self.code:
                    lens = Lens(
                        "choice",
                        self.color("536a80", "ffffff"),
                        (211, 246 + i * 38, 218, 32, 6),
                        self.scale,
                        self.light,
                    )
                    lens.tint = 0.26
                    lens.draw(out, out, pointer, glow, frost)
        return prev.Page.paint(self, out, pointer, glow, frost, probe)


class Page(Sliders, prev.Page):
    def __init__(self, *args, motion, popup=False, **opts):
        self.motion = motion
        self.toggles = []
        super().__init__(*args, popup=False, **opts)
        self.popup = popup
        if popup:
            self.overlay = Menu(self.scale, self.light, self.code)
            self.overlay.motion = motion

    def surface(self, kind, color, x, y, w, h, r):
        if kind == "primary":
            self.lenses.append(ButtonLens(color, (x, y, w, h, r), self.scale, self.light))
        else:
            super().surface(kind, color, x, y, w, h, r)

    def switch(self, x, y, on, p):
        value = self.motion.retry if self.page == "task" and self.toggles else self.motion.notify
        self.toggles.append((x, y, p, value))

    def paint(self, scene, pointer, glow, frost, probe=None):
        for x, y, p, value in self.toggles:
            draw_switch(scene, x, y, p, self.light, self.scale, value.value)
        for lens in self.lenses:
            if isinstance(lens, ButtonLens) and self.page == "task":
                lens.state = "pressed" if self.motion.pressed else "rest"
        im = super().paint(scene, pointer, glow, frost, probe)
        if self.page == "task" and self.motion.pending > 0:
            # Replace only the glyph, preserving width, label and hit target.
            z = self.scale
            d = ImageDraw.Draw(im)
            x, y = (705 + 19.5 + 30) * z, (534 + 30) * z
            d.rectangle((x - 6 * z, y - 6 * z, x + 6 * z, y + 6 * z), self.p.run)
            start = 0 if self.motion.reduced else round(-self.motion.pending * 390)
            d.arc(
                (x - 4.5 * z, y - 4.5 * z, x + 4.5 * z, y + 4.5 * z),
                start,
                start + 255,
                self.p.label,
                width=round(1.6 * z),
            )
        return im


class Renderer(prev.Renderer):
    def __init__(self, exe, scale=2, **options):
        self.motion = Motion()
        self.options = None
        super().__init__(exe, scale, **options)

    def configure(self, **options):
        m = self.motion
        for key in ("notify", "retry"):
            value = float(options.get(key, key == "notify"))
            travel = getattr(m, key)
            if self.options is None:
                travel.start = travel.target = value
            travel.set(value)
        layout = {k: v for k, v in options.items() if k not in ("notify", "retry")}
        if self.options == layout:
            return
        self.options = layout
        self.ui = Page(scale=self.z, motion=m, **options)
        self.proc.stdin.write(self.ui.layout())

    def frame(self, dt=0, pointer=(-1, -1), frost=0.55, busy=False, probe=None):
        m = self.motion
        for t in (m.notify, m.retry):
            t.advance(dt, m.reduced)
        m.pending = max(0.0, m.pending - dt)
        if m.reduced:
            self.lamp = 0.0
            self.at = pointer
            pointer = (-1, -1)
            dt = 0.0
        return super().frame(dt, pointer, frost, busy, probe)
