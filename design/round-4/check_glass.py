"""Run against the same renderer and input handlers as the local preview."""

import numpy as np
from glacier import THEMES, Review, Renderer, engine
from verify import contrast


def legibility(exe, day):
    worst = {}

    def sample(ui, bg):
        ratio, word = min(contrast(bg, ui))
        worst[ui.page] = min(worst.get(ui.page, (100,)), (round(ratio, 3), word, ui.code))

    layouts = [("sheet", "T", False), ("diff", "T", True)] + [("task", key, True) for key in THEMES]
    for page, code, popup in layouts:
        r = Renderer(exe, 1, code=code, light=day, page=page, popup=popup)
        try:
            for frost in (0.0, 0.55, 1.0):
                r.frame(frost=frost, probe=sample)
            for pt in [(130, 388), (765, 534), (290, 266), (396, 530), (148, 275), (380, 336)]:
                r.frame(0.1, pt, 0)
                r.frame(0.1, pt, 0, probe=sample)
        finally:
            r.close()
    print("day" if day else "night", worst, flush=True)
    assert min(x[0] for x in worst.values()) >= 4.5


def inspect_motion(exe):
    active = Renderer(exe, 1, light=False)
    idle = Renderer(exe, 1, light=False)
    try:
        first = np.asarray(idle.frame(), float)
        for i in range(37):
            ref = np.asarray(idle.frame(0.1), float)
            glint = np.abs(np.asarray(active.frame(0.1, (778, 520)), float) - ref)
            if i == 3:
                edge = glint[550:553, 790:828].max()
                remote = glint[170:205, 280:346].max()
                print("button edge, remote text", edge, remote, flush=True)
                assert edge > 25 and remote <= 1
        assert glint[550:553, 790:828].max() < 6
        assert np.abs(first[465:547, 46:202] - ref[465:547, 46:202]).mean() > 1
    finally:
        active.close()
        idle.close()


def interact(exe):
    a = Review(exe, 1)
    try:
        a.click(57, 542)
        assert a.page["popup"]
        a.click(230, 531)
        assert a.frost < 0.07
        clear = np.asarray(a.draw(0), float)
        a.move(376, 531)
        a.drag = None
        assert a.frost == 1
        mist = np.asarray(a.draw(0), float)
        delta = np.abs(mist - clear)
        assert delta[465:540, 46:194].mean() > 5 and delta[346:505, 245:460].mean() > 5
        a.click(393, 213)
        assert not a.page["light"]
        a.click(264, 302)
        assert a.page["code"] == "U" and not a.page["popup"]
        a.change("sheet")
        a.click(42, 123)
        assert not a.page["notify"]
        a.click(690, 123)
        a.drag = None
        assert 0.54 < a.frost < 0.57
        a.click(125, 236)
        assert a.page["code"] == "P" and a.page["page"] == "task"
        a.change("T")
        a.change("pause")
        assert np.array_equal(np.asarray(a.draw(0.1)), np.asarray(a.draw(0.1)))
        a.change("pause")

        def garden(frames):
            for _ in range(frames):
                img = np.asarray(a.draw(0.1), float)
            px = img[475:547, 50:198]
            return (px[:, :, 2] - px[:, :, 0]).mean()

        a.click(650, 534)
        dense = garden(12)
        a.change("menu")
        a.wheel(8)
        assert a.page["offset"] == 0
        a.click(650, 360)
        a.wheel(8)
        assert a.page["offset"] == 8
        busy = garden(5)
        a.click(764, 79)
        restored = garden(34)
        print("garden chroma, diff / scrolling / task", dense, busy, restored, flush=True)
        assert 0 < busy < dense < restored
    finally:
        a.r.close()


if __name__ == "__main__":
    with engine() as exe:
        interact(exe)
        inspect_motion(exe)
        legibility(exe, True)
        legibility(exe, False)
        print("PASS")
