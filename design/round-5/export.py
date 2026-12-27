"""Scripted review using the same drawing and event handling as the preview."""

import argparse
import subprocess
import zipfile
import numpy as np
from PIL import Image, ImageDraw
from ice import ButtonLens, draw_switch, slider, prev, HERE, Renderer, engine, palette, r3
from preview import Review


class Specimen(prev.Page):
    def __init__(self, z, light):
        self.scale, self.light = z, light
        self.labels = []
        self.ink = self.color("f4f7fc", "172537")
        self.dim = self.color("cad9e9", "405268")
        self.rule = self.color("374758", "d5e0ea")
        self.p = palette("T", light)
        self.art = Image.new("RGBA", (840 * prev.K, 284 * prev.K))
        self.d = ImageDraw.Draw(self.art)
        self.lenses = []
        self.text(4, 3, "冰川蓝", 17, bold=True)
        self.text(777, 3, "浅色" if light else "深色", 13, self.dim, False, "r")
        self.box(4, 28, 773, 0.8, 0, self.rule)
        self.text(4, 84, "主按钮", 13, bold=True)
        self.text(4, 147, "开关", 13, bold=True)
        self.text(4, 211, "磨砂强度", 13, bold=True)
        for i, (word, mode) in enumerate(
            [("默认", "rest"), ("指针经过", "hover"), ("按下", "pressed"), ("键盘焦点", "focus")]
        ):
            x = 129 + 169 * i
            self.text(x + 51.5, 51, word, 12, self.dim, False, "m")
            lens = ButtonLens(self.p.run, (x, 70, 103, 28, 6), z, light)
            lens.state = mode
            self.lenses.append(lens)
            self.text(x + 59.5, 84, "开始运行", 12.5, self.p.label, True, "m")
            self.d.polygon(
                [self.at(x + dx, 84 + dy) for dx, dy in [(15.5, -5), (23.5, 0), (15.5, 5)]],
                fill=self.p.glyph,
            )
            if mode == "focus":
                self.box(x - 3, 67, 109, 34, 8, self.p.accent, border=1.5)
        for y in [114, 178]:
            self.box(4, y, 773, 0.6, 0, self.rule)
        for i, word in enumerate(["关闭", "移动中", "开启"]):
            self.text(191 + i * 228, 147, word, 12, self.dim)
        self.text(129, 211, "静止", 12, self.dim)
        self.text(482, 211, "拖动", 12, self.dim)

    def render(self):
        z = self.scale
        im = Image.new("RGB", (840 * z, 284 * z), self.color("1c2531", "f5f9fd"))
        scene = np.array(im)
        for lens in self.lenses:
            pointer = (lens.x + 21, lens.y + 1) if lens.state == "hover" else None
            lens.draw(scene, scene, pointer, 1.0, 0.55)
        for i, t in enumerate([0.0, 0.5, 1.0]):
            draw_switch(scene, 143 + i * 228, 147, self.p, self.light, z, t)
        im = Image.fromarray(scene)
        fg = self.art.resize(im.size, Image.Resampling.LANCZOS)
        im.paste(fg, mask=fg)
        for i in [0, 1]:
            slider(im, 191 + 353 * i, 211, self.p, 0.55, i, z, self.light, self.dim)
        return im


def shots(exe):
    for light in (True, False):
        name = "light" if light else "dark"
        for scene, page, popup, frost in [
            ("T", "task", False, 0.55),
            ("menu", "task", True, 0.26),
            ("controls", "sheet", False, 0.55),
        ]:
            r = Renderer(exe, 2, code="T", light=light, page=page, popup=popup)
            try:
                out = HERE / f"{scene}-{name}.png"
                if popup:
                    r.motion.dragging = 221
                r.frame(frost=frost).save(out, compress_level=5)
            finally:
                r.close()
            yield out
    z = 2
    card = Image.new("RGB", (840 * z, 568 * z))
    for i, light in enumerate([True, False]):
        card.paste(Specimen(z, light).render(), (0, i * 284 * z))
    card.save(HERE / "states.png")
    yield HERE / "states.png"


def route(t):
    frames = [
        (0.66, 828, 558),
        (1.34, 795, 526),
        (1.99, 729, 522),
        (2.22, 732, 539),
        (2.55, 732, 539),
        (3.31, 775, 262),
        (3.65, 775, 262),
        (4.05, 758, 253),
        (4.52, 774, 260),
        (4.87, 774, 260),
        (5.47, 200, 455),
        (6.02, 91, 540),
        (6.65, 303, 531),
        (7.56, 235, 531),
        (8.4, 352, 531),
        (9.2, 258, 531),
        (9.5, 258, 531),
        (10.2, 393, 212),
        (10.9, 393, 212),
        (11.47, 557, 352),
        (12.3, 733, 521),
        (12.84, 794, 536),
        (13.31, 656, 533),
        (14.1, 520, 396),
        (14.9, 520, 396),
        (15.65, 759, 80),
        (16.45, 800, 61),
        (16.84, 841, 54),
    ]
    for (a, x, y), (b, u, v) in zip(frames, frames[1:]):
        if a <= t < b:
            f = (t - a) / (b - a)
            f = f * f * (3.0 - 2.0 * f)
            return x + (u - x) * f, y + (v - y) * f
    return -1, -1


def film(exe):
    demo = Review(exe, 1.5)
    path = HERE / "ice.mp4"
    fps = 30
    down = {round(t * fps) for t in [2.22, 3.65, 4.52, 6.02, 6.65, 10.2, 11.47, 13.31, 15.65]}
    up = {round(t * fps) for t in [2.55, 3.71, 4.61, 6.09, 9.5, 10.28, 11.55, 13.42, 15.77]}
    scroll = {round(t * fps) for t in [14.0, 14.32, 14.64]}
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        "1350x960",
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
        "14",
        "-preset",
        "fast",
        "-movflags",
        "+faststart",
        str(path),
    ]
    try:
        with subprocess.Popen(cmd, stdin=subprocess.PIPE, creationflags=r3.HIDDEN) as enc:
            for i in range(18 * fps):
                x, y = route(i / fps)
                demo.move(x, y)
                if i in down:
                    demo.click(x, y)
                if i in up:
                    demo.release(x, y)
                if i in scroll:
                    demo.wheel(4)
                im = demo.draw(1 / fps)
                if x >= 0:
                    arrow = [
                        ((x + 30 + a) * 1.5, (y + 30 + b) * 1.5)
                        for a, b in [
                            (0, 0),
                            (0, 17),
                            (4.5, 13),
                            (8, 20),
                            (11, 18.5),
                            (7.5, 11.6),
                            (13.8, 11.6),
                        ]
                    ]
                    ImageDraw.Draw(im).polygon(arrow, "#131a23", "#ffffff", width=2)
                enc.stdin.write(im.tobytes())
        assert enc.returncode == 0
        assert demo.page["page"] == "task" and not demo.page["light"] and demo.page["notify"]
        assert demo.page["offset"] == 12 and demo.page["code"] == "T" and demo.drag is None
    finally:
        demo.r.close()
    return path


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stills-only", action="store_true")
    args = parser.parse_args()
    with engine() as exe:
        files = list(shots(exe))
        if not args.stills_only:
            files.append(film(exe))
            with zipfile.ZipFile(HERE.parent / "round-5.zip", "w") as z:
                for path in files + sorted((HERE / "native").glob("native-*.png")):
                    z.write(path, path.relative_to(HERE))
