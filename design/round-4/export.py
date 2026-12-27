"""Recreate review images and the pointer demo from the same interactive scene."""

import argparse
import subprocess
import zipfile

from PIL import ImageDraw

from glacier import HERE, ICES, Renderer, Review, engine
from explore import HIDDEN


def shots(exe):
    for light in (True, False):
        suffix = "light" if light else "dark"
        for key, page, code, popup, frost in [
            ("controls", "sheet", "T", False, 0.55),
            ("menu", "task", "T", True, 0.20),
            ("diff", "diff", "T", False, 0.55),
            *[(k, "task", k, False, 0.55) for k in ICES],
        ]:
            r = Renderer(exe, 2, code=code, page=page, light=light, popup=popup)
            try:
                out = HERE / f"{key}-{suffix}.png"
                r.frame(frost=frost).save(out, compress_level=5)
                yield out
            finally:
                r.close()


# Path in logical coordinates, independent of the export scale.
def route(t):
    frames = [
        (0.95, 826, 518),
        (1.52, 798, 521),
        (2.39, 719, 543),
        (2.85, 707, 549),
        (3.6, 196, 482),
        (4.22, 106, 542),
        (4.93, 303, 531),
        (5.98, 237, 531),
        (6.34, 237, 531),
        (7.25, 337, 531),
        (7.95, 274, 531),
        (8.2, 274, 531),
        (8.87, 396, 212),
        (9.42, 396, 212),
        (10.15, 287, 300),
        (11.14, 743, 536),
        (11.99, 800, 526),
        (12.51, 657, 534),
        (13.46, 461, 343),
        (14.36, 461, 343),
        (15.21, 768, 78),
        (16.05, 779, 259),
        (16.68, 841, 264),
    ]
    for (a, x, y), (b, u, v) in zip(frames, frames[1:]):
        if a <= t < b:
            f = (t - a) / (b - a)
            f = f * f * (3 - 2 * f)
            return x + (u - x) * f, y + (v - y) * f
    return -1, -1


def film(exe):
    demo = Review(exe, 1.5)
    path = HERE / "glass.mp4"
    fps = 30
    actions = {
        round(t * fps): fn
        for t, fn in [
            (4.22, lambda: demo.click(106, 542)),
            (4.93, lambda: demo.click(303, 531)),
            (8.2, lambda: setattr(demo, "drag", None)),
            (8.87, lambda: demo.click(396, 212)),
            (10.15, lambda: demo.click(287, 300)),
            (12.51, lambda: demo.click(657, 534)),
            (13.33, lambda: demo.wheel(4)),
            (13.6, lambda: demo.wheel(4)),
            (13.87, lambda: demo.wheel(4)),
            (14.13, lambda: demo.wheel(4)),
            (15.21, lambda: demo.click(768, 78)),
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
            for i in range(18 * fps):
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
        assert demo.page["code"] == "U" and not demo.page["light"]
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
            with zipfile.ZipFile(HERE.parent / "round-4.zip", "w") as z:
                for item in files:
                    z.write(item, item.name)
