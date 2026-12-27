"""Check composition, contrast and garden behaviour using the real preview engine."""

import numpy as np
from PIL import ImageColor
from explore import COLORS, Renderer, Review, engine


def lum(rgb):
    s = np.array(rgb, dtype=float) / 255
    return (
        np.where(s <= 0.04045, s / 12.92, ((s + 0.055) / 1.055) ** 2.4) @ [0.2126, 0.7152, 0.0722] + 0.05
    )


def contrast(bg, ui):
    pixels = np.asarray(bg)
    front = np.asarray(ui.art)
    labels = list(ui.labels)
    labels.extend(("100%", ui.dim, (x + 195, y + 24, x + 226, y + 36)) for x, y, _ in ui.sliders)
    for text, color, rect in labels:
        l, t, r, b = map(round, rect)
        assert 30 <= l < r <= 870 and 30 <= t < b <= 610, (text, rect)
        bgpatch = pixels[t:b, l:r]
        # Code lines have a solid addition/removal tint in the type layer.
        if ui.page == "diff" and l >= 250 and t >= 172:
            for row, patch in enumerate(front[t:b, 255:264]):
                if patch[0, 3] == 255:
                    bgpatch = bgpatch.copy()
                    bgpatch[row] = patch[0, :3]
        ink, surface = lum(ImageColor.getrgb(color)), lum(bgpatch)
        yield float(np.maximum(ink / surface, surface / ink).min()), text


def inspect(exe, light):
    worst = (100, "")
    for page, code in [("sheet", "P"), ("diff", "Q")] + [("task", c) for c in COLORS]:
        r = Renderer(exe, 1, light=light, page=page, code=code)
        try:
            for frost in (0, 0.6, 1):
                worst = min(worst, min(contrast(r.material(frost=frost), r.ui)))
            for _, _, (l, t, rt, b) in r.ui.labels:
                p = ((l + rt) / 2 - 30, (t + b) / 2 - 30)
                for _ in range(3):
                    img = r.material(0.1, p, frost=0)
                worst = min(worst, min(contrast(img, r.ui)))
        finally:
            r.close()
    print("day" if light else "night", worst, flush=True)
    return worst[0]


def garden(exe):
    # Sample the same uncluttered sidebar region from three fresh identical gardens.
    def sample(page, frost, busy=False):
        r = Renderer(exe, 1, page=page)
        try:
            im = r.material(frost=frost)
            if busy:
                for _ in range(5):
                    im = r.material(0.1, frost=frost, busy=True)
            return np.asarray(im, dtype=float)
        finally:
            r.close()

    def signal(im):
        patch = im[500:592, 45:194]
        return np.mean(patch[:, :, 2] - patch[:, :, 0])

    task = sample("task", 0.6)
    diff = sample("diff", 0.6)
    busy = sample("diff", 0.6, True)
    print("sidebar blue minus red", *[round(signal(img), 2) for img in [task, diff, busy]])
    assert 0 < signal(busy) < signal(diff) * 0.82 < signal(task) * 0.55
    for img in [sample("task", 0), sample("task", 1)]:
        print("sharpness", np.diff(img[85:169, 721:831], axis=1).std())
    assert (
        np.diff(sample("task", 0)[85:169, 721:831], axis=1).std()
        > np.diff(sample("task", 1)[85:169, 721:831], axis=1).std()
    )
    demo = Review(exe, 1)
    try:
        demo.click(200, 210)
        assert demo.frost < 0.05
        demo.move(346, 210)
        assert demo.frost == 1
        demo.drag = None
        demo.click(45, 76)
        assert demo.page["page"] == "task"
        demo.frost = 0.6
        assert np.array_equal(np.asarray(demo.draw(0)), np.asarray(demo.draw(0)))
        demo.click(645, 534)
        for _ in range(9):
            demo.draw(0.1)
        dense = signal(np.asarray(demo.draw(0.05), dtype=float))
        demo.wheel(8)
        assert demo.page["offset"] == 8
        for _ in range(4):
            demo.draw(0.1)
        demo.click(760, 80)
        for _ in range(34):
            demo.draw(0.1)
        restored = signal(np.asarray(demo.draw(0.05), dtype=float))
        print("scene change", dense, restored)
        assert restored > dense * 1.35
    finally:
        demo.r.close()


def hover(exe):
    normal = Renderer(exe, 1, light=False)
    active = Renderer(exe, 1, light=False)
    try:
        start = np.asarray(normal.frame(), dtype=float)
        for i in range(38):
            idle = np.asarray(normal.frame(0.1), dtype=float)
            delta = np.abs(idle - np.asarray(active.frame(0.1, (462, 232))))
            if i == 4:
                assert delta[255, 492].max() > 25 and delta[268, 492].max() > 25
                assert delta[182:211, 285:342].max() <= 1
        assert delta[255:269, 472:512].max() < 6
        assert np.abs(start[500:600, 45:194] - idle[500:600, 45:194]).mean() > 1
    finally:
        normal.close()
        active.close()


if __name__ == "__main__":
    with engine() as exe:
        garden(exe)
        hover(exe)
        assert min(inspect(exe, True), inspect(exe, False)) >= 4.5
        print("PASS")
