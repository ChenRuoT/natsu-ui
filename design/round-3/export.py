"""Recreate review images and the pointer demo from the same interactive scene."""

import argparse
import subprocess
import zipfile

from PIL import ImageDraw

from explore import COLORS, HERE, HIDDEN, Renderer, Review, engine


def shots(exe):
    paths = []
    for light in (True, False):
        theme = "light" if light else "dark"
        for name, page, code in [("controls", "sheet", "P"), ("diff", "diff", "P")] + [
            (k, "task", k) for k in COLORS
        ]:
            r = Renderer(exe, light=light, code=code, page=page)
            try:
                path = HERE / f"{name}-{theme}.png"
                r.frame().save(path, compress_level=4)
                paths.append(path)
            finally:
                r.close()
    return paths


def route(t):
    # Touch the slider, select P, skim the joint between panels and review the code.
    frames = [
        (1.0, 294, 210),
        (1.6, 285, 210),
        (2.7, 201, 210),
        (3.9, 340, 210),
        (4.6, 285, 210),
        (5.35, 295, 266),
        (5.9, 280, 233),
        (7.2, 683, 232),
        (7.8, 772, 259),
        (8.7, 656, 534),
        (9.6, 471, 374),
        (11.05, 471, 374),
        (12.15, 760, 79),
        (13.0, 817, 112),
        (13.45, 844, 118),
    ]
    for (a, x, y), (b, u, v) in zip(frames, frames[1:]):
        if a <= t < b:
            f = (t - a) / (b - a)
            f = f * f * (3 - 2 * f)
            return x + (u - x) * f, y + (v - y) * f
    return -1, -1


def film(exe):
    demo = Review(exe, 1.5)
    path = HERE / "adaptive.mp4"
    fps = 30
    actions = {
        round(t * fps): fn
        for t, fn in [
            (1.6, lambda: demo.click(285, 210)),
            (4.6, lambda: setattr(demo, "drag", None)),
            (5.35, lambda: demo.click(295, 266)),
            (8.7, lambda: demo.click(656, 534)),
            (9.8, lambda: demo.wheel(4)),
            (10.1, lambda: demo.wheel(4)),
            (10.4, lambda: demo.wheel(4)),
            (10.7, lambda: demo.wheel(4)),
            (12.15, lambda: demo.click(760, 79)),
        ]
    }
    cmd = [
        "ffmpeg",
        "-loglevel",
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
        with subprocess.Popen(cmd, stdin=subprocess.PIPE, creationflags=HIDDEN) as enc:
            for i in range(15 * fps):
                x, y = route(i / fps)
                demo.move(x, y)
                if i in actions:
                    actions[i]()
                im = demo.draw(1 / fps)
                if x >= 0:
                    arrow = [
                        ((x + 30 + dx) * demo.r.z, (y + 30 + dy) * demo.r.z)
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
                    ImageDraw.Draw(im).polygon(arrow, "#14161b", "#ffffff", width=2)
                enc.stdin.write(im.tobytes())
        if enc.returncode:
            raise RuntimeError("Video encoder failed")
        assert demo.page["page"] == "task" and demo.page["offset"] == 16
    finally:
        demo.r.close()
    return path


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stills-only", action="store_true")
    args = parser.parse_args()
    with engine() as exe:
        files = shots(exe)
        if not args.stills_only:
            files.append(film(exe))
            with zipfile.ZipFile(HERE.parent / "round-3.zip", "w") as z:
                for item in files:
                    z.write(item, item.name)
