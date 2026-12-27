"""A shared background and refracting UI surfaces. Arrays are in RGB order."""

from functools import lru_cache
import cv2
import numpy as np


def sat(a):
    return np.clip(a, 0.0, 1.0)


def rgb(hexcolor):
    return np.array(tuple(bytes.fromhex(hexcolor.lstrip("#"))), np.float32)


def mix(a, b, t):
    if isinstance(t, np.ndarray):
        t = t[..., None]
    return a + (b - a) * t


def byte(a):
    return np.clip(a + 0.5, 0, 255).astype(np.uint8)


def bell(x):
    return np.exp(-x * x)


def smooth(x):
    t = sat(x)
    return t * t * (3.0 - 2.0 * t)


def blur(src, radius):
    if radius < 0.35:
        return src
    if radius < 3:
        return cv2.GaussianBlur(src, (0, 0), radius)
    h, w = src.shape[:2]
    n = max(1, int(radius / 1.4))
    small = cv2.resize(src, (max(1, w // n), max(1, h // n)), interpolation=cv2.INTER_AREA)
    return cv2.resize(
        cv2.GaussianBlur(small, (0, 0), radius / n), (w, h), interpolation=cv2.INTER_LINEAR
    )


def rounded(x, y, w, h, r):
    a, b = np.abs(x - w / 2) - w / 2 + r, np.abs(y - h / 2) - h / 2 + r
    return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - r


def sky(x, y):
    """Continuous bands of light on both sides of the window silhouette."""
    sky = mix(rgb("b9d8ec"), rgb("ebf7fc"), sat(0.56 + 0.26 * np.cos(x / 176.0) - y / 980.0))
    a = y - 128 + 88 * np.sin((x - 220) / 164) + x * 0.051
    b = y - 258 + 129 * np.sin((x + 30) / 209)
    c = y - 458 - 120 * np.sin((x - 45) / 164) + 0.00059 * x * x
    d = y - 618 + 54 * np.sin((x + 90) / 195) + 0.31 * x
    for p, top, low, r in [
        (a, "87cdf2", "3679bf", 147),
        (b, "96d5f2", "2358a3", 144),
        (c, "6b96d4", "373888", 133),
        (d, "bdaef0", "5e8bd6", 162),
    ]:
        band = mix(rgb(top), rgb(low), smooth(p / r))
        band = mix(band, rgb("f2fcff"), 0.30 * bell(p / 11) + 0.14 * bell((p - 4) / 3.7))
        sky = mix(sky, band, smooth(p / 4 + 0.5) * 0.86)
        sky = mix(sky, rgb("e9fdff"), 0.16 * bell((p - 24) / 2))
    return byte(sky)


@lru_cache(maxsize=2)
def background(z, light, sheet=False):
    """The same wallpaper flows into the sidebar and peeks through the toolbar."""
    u = (np.arange(int(900 * z), dtype=np.float32) + 0.5) / z - 30
    v = (np.arange(int(640 * z), dtype=np.float32) + 0.5) / z - 30
    x, y = u[None, :], v[:, None]
    field = sky(x, y)
    d = rounded(x, y, 840, 580, 15)
    a = sat(0.5 - d * z)
    shade = bell((d - 4) / 21) * 0.28 + bell(d / 3.8) * 0.13
    outside = mix(field.astype(np.float32), rgb("0f2041"), shade)
    sidebar = 1 - smooth((x - 199) / 5) if not sheet else 0.48 * (1 - smooth((x - 65) / 260))
    if not sheet:
        transition = smooth((y + 30) / 83)
        sidebar = sidebar * transition + (1.0 - smooth((x - 156) / 193)) * (1.0 - transition)
    strip = smooth((52 - y) / 10)
    footer = smooth((y - 495) / 35) * smooth((x - 504) / 190)
    # Use one layer of colour under all controls, even when the pointer is still.
    amount = np.maximum(np.maximum(sidebar * (0.61 if light else 0.54), strip * 0.22), footer * 0.23)
    amount *= 1 - 0.62 * bell((y - 340) / 112)
    edge = sat(0.5 + (d + 0.9) * z) * a
    base = byte(outside * (1.0 - a[..., None]) + edge[..., None] * (9.0 if light else 21.0))

    def tint(radius, power):
        layer = blur(field, radius * z)
        if not light:
            layer = byte(layer.astype(np.float32) * 0.51)
        mul = np.repeat((a * (1.0 - power * amount))[..., None], 3, axis=2)
        return byte(mul * 255), byte(base + (a * amount * power)[..., None] * layer), layer

    return tint(1.4, 1.0), tint(28.0, 0.35)


def backdrop(im, z, light, frost, sheet):
    clear, mist = background(z, light, sheet)
    factor, surface = (cv2.addWeighted(c, 1 - frost, m, frost, 0) for c, m in zip(clear[:2], mist[:2]))
    return cv2.add(cv2.multiply(im, factor, scale=1 / 255), surface)


@lru_cache(maxsize=2)
def seam(z):
    """Keep just the narrow perimeter of the large pane, in window coordinates."""
    u = (np.arange(round(900 * z), dtype=np.float32) + 0.5) / z - 30
    v = (np.arange(round(640 * z), dtype=np.float32) + 0.5) / z - 30
    d = rounded(u[None, :] - 203, v[:, None] - 50, 625, 518, 12)
    i, j = np.where((d < 0) & (d > -4.0))
    ny, nx = (a[i, j] for a in np.gradient(d, 1 / z))
    depth = -d[i, j]
    shift = z * (depth + 1.25 + 8 * bell(depth / 1.58))
    sample = (np.rint(i + ny * shift).astype(int), np.rint(j + nx * shift).astype(int))
    return (i, j), sample, u[j], v[i], depth, nx, ny


def pane_edge(scene, z, pointer, glow, light):
    here, outside, x, y, depth, nx, ny = seam(z)
    rim = bell((depth - 0.52) / 0.58)
    face = scene[here].astype(np.float32)
    bent = scene[outside].astype(np.float32)
    # Pull the garden across the seam, without affecting the body or its text.
    glass = mix(face, bent, 0.60 * bell((depth - 1.6) / 1.3))
    sheen = (
        0.59 * np.abs(0.71 * nx + 0.71 * ny) ** 8
        + 0.38 * bell((x - 715) / 93) * sat(-ny)
        + 0.30 * bell((y - 506) / 64) * sat(-nx)
    )
    if pointer is not None and glow > 0.001:
        sheen += 1.1 * glow * bell((x - pointer[0]) / 44) * bell((y - pointer[1]) / 44)
    if light:
        glass = mix(glass, rgb("4382cc"), 0.35 * sat(sheen) * bell((depth - 1.8) / 0.71))
    scene[here] = byte(mix(glass, rgb("faffff"), sat(sheen * rim)))


@lru_cache(maxsize=2)
def veil(z, light):
    x = (np.arange(round(900 * z), dtype=np.float32)[None, :] + 0.5) / z - 30
    y = (np.arange(round(640 * z), dtype=np.float32)[:, None] + 0.5) / z - 30
    body = rounded(x - 203, y - 50, 625, 518, 12)
    shadow = rounded(x - 201, y - 193, 238, 374, 13)
    amount = sat(0.5 - body * z) * (0.18 if light else 0.34) + 0.17 * bell(
        np.maximum(0.0, shadow) / 13.0
    )
    return np.repeat(byte((1.0 - amount) * 255)[..., None], 3, axis=2)


def dim_document(src, z, light):
    return cv2.multiply(src, veil(z, light), scale=1 / 255)


class Lens:
    """A flat face with a narrow curved perimeter. Text is painted afterwards."""

    def __init__(self, kind, color, rect, z, light):
        x0, y0, w, h, r = rect
        self.x, self.y, self.w, self.h = x0, y0, w, h
        self.kind, self.z, self.light = kind, z, light
        big = kind == "menu"
        tiny = kind in ("thumb", "on", "off", "fill")
        accent = kind in ("primary", "on", "fill")
        wide = kind in ("nav", "choice", "dock", "menu")
        span = 5.2 if big else (1.65 if tiny else 2.95)
        reach = 11 if big else (3.4 if tiny else 7.5)
        self.left, self.top = round((x0 + 30) * z), round((y0 + 30) * z)
        self.right, self.bottom = round((x0 + 30 + w) * z), round((y0 + 30 + h) * z)
        x = (np.arange(self.right - self.left, dtype=np.float32)[None, :] + 0.5) / z
        y = (np.arange(self.bottom - self.top, dtype=np.float32)[:, None] + 0.5) / z
        # Refraction is strongest near the tangent of the rounded edge.
        dist = rounded(x, y, w, h, r)
        ny, nx = np.gradient(dist, z**-1)
        depth = np.maximum(-dist, 0)
        bend = 1.0 - np.sqrt(sat(1.0 - sat(1.0 - depth / span) ** 2))
        offset = reach * (bend + 0.16 * bell((depth - span * 0.52) / (span * 0.39)))
        self.u, self.v = x, y
        self.mask = sat(0.5 - dist * z)
        self.nx, self.ny = nx, ny
        self.mapx = (self.left + (x + nx * offset) * z - 0.5).astype(np.float32)
        self.mapy = (self.top + (y + ny * offset) * z - 0.5).astype(np.float32)
        self.rim = sat(0.5 + (dist + 0.8) * z)
        self.inside = bell((depth - 0.97) / 0.81)
        self.shoulder = bell(depth / span)
        self.color = rgb(color)
        self.tint = {
            "nav": 0.53,
            "choice": 0.43,
            "primary": 0.89,
            "on": 0.94,
            "off": 0.78,
            "thumb": 0.96,
            "button": 0.42,
            "stepper": 0.38,
            "tag": 0.48,
            "segment": 0.88,
            "dock": 0.52,
            "fill": 0.95,
            "menu": 0.49,
        }.get(kind, 0.48)
        self.key_light = (-0.54 * nx - 0.84 * ny).clip(0, 1) ** 3
        reflection = 0.14 + 0.28 * bell((x / w - 0.19) / 0.21) + 0.26 * bell((x / w - 0.90) / 0.17)
        arc = bell((x / w - 0.16) / 0.18) * sat(-ny) + bell((x / w - 0.84) / 0.17) * sat(ny)
        self.shine = self.rim * (
            0.04 + reflection * self.key_light + 0.71 * np.abs(0.68 * nx + 0.73 * ny) ** 7 + 0.72 * arc
        )
        self.glass = 1.0 if accent or wide else 0.66
        if kind == "primary":
            # One diagonal caustic. The centre stays flat for the label.
            f = x / w + 0.23 * y / h
            if color.lower() in ("#70c8ff", "#74ceff"):
                self.tint = 0.78 if light else 0.85
                blue = mix(rgb("53b7fe"), rgb("9deaff"), smooth((f - 0.56) * 1.62))
                self.color = mix(
                    blue,
                    rgb("f1ffff"),
                    0.58 * bell((f - 0.21) / 0.205) + 0.16 * bell((f - 0.34) / 0.033),
                )
            else:
                self.color = mix(self.color, rgb("f2ffff"), 0.17 * bell((f - 0.11) / 0.18))
        self.border = 0.34 if light else 0.20
        if big:
            # A blurred view of the same wallpaper passing behind the sidebar.
            self.film = [
                cv2.remap(sample[2], self.mapx, self.mapy, cv2.INTER_LINEAR)
                for sample in background(z, light)
            ]

    def draw(self, scene, source, pointer, glow=1.0, frost=0.55):
        z = self.z
        roi = scene[self.top : self.bottom, self.left : self.right]
        if self.kind == "menu":
            pad = round(15 * z)
            region = source[self.top - pad : self.bottom + pad, self.left - pad : self.right + pad]
            region = blur(region, (4.0 + 12 * frost) * z)
            bent = cv2.remap(
                region, self.mapx - self.left + pad, self.mapy - self.top + pad, cv2.INTER_LINEAR
            )
            field = cv2.addWeighted(self.film[0], 1 - frost, self.film[1], frost, 0)
            k = 0.79 - 0.4 * frost
            bent = cv2.addWeighted(bent, 1 - k, field, k, 0)
        else:
            bent = cv2.remap(
                source, self.mapx, self.mapy, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT
            )
        s = self.shoulder
        # A thin stripe of the original surface remains visible inside the rim.
        native = mix(bent.astype(np.float32), self.color, self.tint * (1.0 - 0.38 * s))
        rim_ink = rgb("294b73") if self.light else rgb("e0f1ff")
        glass = mix(
            native,
            rim_ink,
            (self.rim * self.border + 0.095 * self.inside) * (1.0 - 0.43 * self.key_light),
        )
        if self.kind == "primary":
            # Tinted bottom edge, with the opposite corner picking up cold light.
            glass = mix(glass, rgb("bff6ff"), 0.46 * self.inside * bell((self.u / self.w - 0.82) / 0.20))
        shine = self.shine * self.glass + 0.07 * self.inside * self.key_light
        if pointer is not None and glow > 0.001:
            dx = pointer[0] - self.x - self.u
            dy = pointer[1] - self.y - self.v
            hot = bell(dx / 33) * bell(dy / 29)
            hit = sat((dx * self.nx + dy * self.ny) / 25 + 0.60)
            shine = shine + hot * (self.rim * (0.63 + 0.23 * hit) + 0.22 * s + 0.038) * glow
            if self.light:
                glass = mix(glass, rgb("3f9de3"), hot * self.inside * 0.30 * glow)
        glass = mix(glass, rgb("f6feff"), sat(shine))
        roi[:] = byte(mix(roi.astype(np.float32), glass, self.mask))
