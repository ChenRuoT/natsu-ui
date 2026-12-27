"""Checks for the material study. Requires NumPy in addition to preview dependencies."""

from pathlib import Path
import subprocess
import tempfile

import numpy as np
from PIL import ImageColor

from study import HERE, STYLES, Renderer


def luminance(rgb):
    s = np.asarray(rgb) / 255.0
    return np.where(s <= 0.04045, s / 12.92, ((s + 0.055) / 1.055) ** 2.4) @ [0.2126, 0.7152, 0.0722]


def contrast(labels, image):
    pixels = np.asarray(image)
    for text, color, rect in labels:
        l, t, r, b = map(round, rect)
        ink = luminance(ImageColor.getrgb(color)) + 0.05
        surface = luminance(pixels[t:b, l:r]) + 0.05
        yield float(np.maximum(ink / surface, surface / ink).min()), text


def sample(exe, style, light):
    renderer = Renderer(exe, style, light, 1)
    try:
        labels = renderer.ui.labels
        worst = min(contrast(labels, renderer.material()))
        for _, _, (l, t, r, b) in labels:
            point = ((l + r) / 2 - 30, (t + b) / 2 - 30)
            for _ in range(4):
                frame = renderer.material(0.1, point)
            worst = min(worst, min(contrast(labels, frame)))
        return worst
    finally:
        renderer.close()


def motion(exe):
    # Identical garden time, only one copy has a pointer over the gap.
    baseline = Renderer(exe, scale=1)
    active = Renderer(exe, scale=1)

    def rgb(r, dt=0, pointer=(-1, -1)):
        return np.asarray(r.material(dt, pointer), dtype=np.int16)

    try:
        start = rgb(baseline)
        assert np.array_equal(start, rgb(active))
        for i in range(36):
            normal = rgb(baseline, 0.1)
            diff = np.abs(rgb(active, 0.1, (460, 232)) - normal)
            if i == 4:
                assert diff[255, 490].max() > 28 and diff[268, 490].max() > 28
                # The underlying field has a Gaussian tail. Allow one code value.
                assert diff[184:210, 280:350].max() <= 1
                assert np.array_equal(normal, rgb(baseline))
        assert diff[255:269, 470:510].max() < 6
        assert np.abs(start[490:575, 50:170] - normal[490:575, 50:170]).mean() > 1
    finally:
        baseline.close()
        active.close()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="natsu-check-") as tmp:
        exe = Path(tmp) / "render.exe"
        subprocess.run(["rustc", "--edition", "2024", "-O", HERE / "glass.rs", "-o", exe], check=True)
        results = []
        for style in STYLES:
            for light in (False, True):
                score, label = sample(exe, style, light)
                print(style, "light" if light else "dark", f"{score:.3f}", label, flush=True)
                results.append(score)
        motion(exe)
        print("Motion checks passed")
        assert min(results) >= 4.5
