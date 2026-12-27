"""Checks for flat button centers and actual composited controls."""

import numpy as np
from preview import Review
from ice import Renderer, engine, THEMES, ButtonLens, palette, rgb
from verify import contrast


def faces():
    rng = np.random.default_rng(31)
    for day in [True, False]:
        color = palette("T", day).run
        for z in [1, 1.5, 2]:
            lens = ButtonLens(color, (15, 25, 103, 28, 6), z, day)
            source = rng.integers(0, 255, (round(135 * z), round(170 * z), 3), dtype=np.uint8)

            def sample(pt):
                target = source.copy()
                lens.draw(target, source, pt, 1.0, 0.0)
                return target[lens.top : lens.bottom, lens.left : lens.right]

            still = sample(None)
            hover = sample((90, 26))
            guard = round(z * 4)
            for pix in (still, hover):
                assert np.all(pix[guard:-guard, guard:-guard] == rgb(color))
            assert np.max(np.abs(still.astype(float) - hover)) > 22


def labels(exe, day):
    worst = (100.0, "")

    def measure(page, pixels):
        nonlocal worst
        worst = min(worst, min(contrast(pixels, page)))

    for page, key in [("sheet", "T"), ("diff", "T")] + [("task", k) for k in THEMES]:
        r = Renderer(exe, 1, light=day, code=key, page=page, popup=page != "sheet")
        try:
            for frost in [0.0, 0.55, 1.0]:
                r.frame(frost=frost, probe=measure)
            for pt in [(752, 532), (335, 524), (103, 395)]:
                r.frame(0.1, pt, 0, probe=measure)
            if key == "T":
                r.motion.pressed = True
                r.frame(0.05, (750, 534), 0, probe=measure)
        finally:
            r.close()
    print("day" if day else "night", worst, flush=True)
    assert worst[0] >= 4.5


def flow(exe):
    a = Review(exe, 1)
    try:
        a.click(760, 533)
        assert a.m.pressed
        a.release(410, 407)
        assert not a.m.pending
        a.click(741, 535)
        a.release(741, 535)
        assert a.m.pending > 0
        a.click(769, 261)
        a.draw(0.08)
        assert abs(a.m.notify.value - 0.5) < 0.01
        a.click(769, 261)
        a.draw(0.04)
        assert 0.5 < a.m.notify.value < 1.0
        a.draw(0.1)
        a.draw(0.1)
        assert a.m.notify.value == 1.0
        a.key("O")
        for _ in range(6):
            a.key("TAB")
        assert a.focus == 7
        a.key("LEFT")
        assert abs(a.frost - 0.5) < 0.001
        a.click(244, 531)
        lens = a.draw(0.05)
        a.release(244, 531)
        rest = a.draw(0)
        assert not np.array_equal(np.asarray(lens)[554:568, 265:285], np.asarray(rest)[554:568, 265:285])
        a.change("menu")
        assert a.focus == 7 and not a.page["popup"]
        a.change("motion")
        a.click(774, 304)
        for _ in range(15):
            a.draw(0.1)
        assert a.m.retry.value == 1 and not a.m.pending
        ref = a.draw(0.1)
        a.move(702, 530)
        assert np.array_equal(np.asarray(ref), np.asarray(a.draw(0.1)))
        a.change("motion")

        def chroma(n):
            for _ in range(n):
                image = a.draw(0.1)
            roi = np.asarray(image, dtype=float)[475:547, 50:198]
            return (roi[:, :, 2] - roi[:, :, 0]).mean()

        a.click(650, 534)
        dense = chroma(12)
        a.wheel(8)
        busy = chroma(5)
        a.click(764, 79)
        restored = chroma(34)
        assert 0 < busy < dense < restored
        assert a.page["offset"] == 8
        print("adaptive garden", round(busy, 2), round(dense, 2), round(restored, 2), flush=True)
    finally:
        a.r.close()


if __name__ == "__main__":
    faces()
    with engine() as exe:
        flow(exe)
        for day in [True, False]:
            labels(exe, day)
    print("PASS")
