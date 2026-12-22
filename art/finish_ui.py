#!/usr/bin/env python3
"""Turns the pictures of the photo studio into the symbols in assets/ui.

usage: finish_ui.py <folder with .pam pictures> [target folder]
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

SIZE = 112
ROOM = 4
APP_ICON = Path(__file__).parent.parent / "packaging/res/drawable/nililane.png"
SCENES = {"island": (240, 117), "adventure": (560, 222)}


def load(path):
    data = path.read_bytes()
    head, body = data.split(b"ENDHDR\n", 1)
    fields = dict(line.split(b" ", 1) for line in head.splitlines() if b" " in line)
    size = int(fields[b"HEIGHT"]), int(fields[b"WIDTH"]), 4
    return np.frombuffer(body, np.uint8).reshape(size).astype(np.float32) / 255.0


def shrink(rgba, size):
    """Scales with premultiplied colours, so no dark rim appears."""
    flat = rgba.copy()
    flat[..., :3] *= flat[..., 3:]
    layers = [
        Image.fromarray(flat[..., i]).resize(size, Image.LANCZOS) for i in range(4)
    ]
    small = np.clip(np.stack([np.asarray(layer) for layer in layers], -1), 0, 1)
    small[..., :3] /= np.maximum(small[..., 3:], 1e-3)
    return np.clip(small, 0, 1)


def brighten(rgba, lift, colour):
    """Lifts the shadows and strengthens the colours for small sizes."""
    rgb = rgba[..., :3] ** lift
    grey = rgb.mean(-1, keepdims=True)
    rgba[..., :3] = np.clip(grey + (rgb - grey) * colour, 0, 1)
    return rgba


def picture(rgba):
    return Image.fromarray((rgba * 255 + 0.5).astype(np.uint8))


def save(image, path):
    colours = image.quantize(200, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.FLOYDSTEINBERG)
    colours.save(path, optimize=True)


def symbol(rgba):
    ys, xs = np.nonzero(rgba[..., 3] > 0.03)
    top, bottom, left, right = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    cut = rgba[top:bottom, left:right]
    height, width = cut.shape[:2]
    room = SIZE - 2 * ROOM
    scale = room / max(height, width)
    size = max(1, round(width * scale)), max(1, round(height * scale))
    small = brighten(shrink(cut, size), 0.80, 1.10)
    canvas = np.zeros((SIZE, SIZE, 4), np.float32)
    x, y = (SIZE - size[0]) // 2, (SIZE - size[1]) // 2
    canvas[y : y + size[1], x : x + size[0]] = small
    image = picture(canvas)
    # A soft dark halo keeps every symbol readable on light and dark panels.
    alpha = image.getchannel("A")
    halo = Image.new("RGBA", image.size, (16, 34, 44, 0))
    halo.putalpha(alpha.filter(ImageFilter.GaussianBlur(2.2)).point(lambda a: a * 0.55))
    return Image.alpha_composite(halo, image)


def portrait(rgba, name, size=SIZE):
    """Puts a head in front of a round, softly shaded medallion."""
    side = rgba.shape[0]
    y, x = np.mgrid[0:side, 0:side] / (side - 1) * 2 - 1
    far = np.hypot(x, y)
    if name.startswith("patron_"):
        colours = SEATS[int(name.split("_")[2])]
    else:
        colours = BACKDROPS.get(name, BACKDROPS[None])
    top, low = np.array(colours, np.float32) / 255
    blend = ((y + 1) / 2)[..., None]
    ground = top * (1 - blend) + low * blend
    ring = np.clip((far - 0.90) * side / 2, 0, 1)[..., None]
    ground = ground * (1 - ring) + np.array([1.0, 0.90, 0.68]) * ring
    head = brighten(rgba.copy(), 0.80, 1.10)
    alpha = head[..., 3:] * (1 - ring)
    full = np.concatenate(
        [head[..., :3] * alpha + ground * (1 - alpha), np.clip((0.99 - far) * side / 2, 0, 1)[..., None]], -1
    ).astype(np.float32)
    return picture(shrink(full, (size, size)))


BACKDROPS = {
    None: [(126, 200, 204), (58, 138, 152)],
    "nili": [(250, 214, 140), (236, 158, 104)],
    "nili_freude": [(250, 214, 140), (236, 158, 104)],
    "age_child": [(250, 220, 150), (240, 170, 100)],
    "age_senior": [(206, 186, 224), (136, 110, 164)],
}
# One colour for each kind of quest: build, improve, sell, errands, guests, trade.
SEATS = [
    [(246, 196, 128), (214, 122, 76)],
    [(160, 214, 190), (74, 146, 126)],
    [(250, 220, 140), (232, 168, 78)],
    [(160, 212, 236), (78, 146, 188)],
    [(244, 186, 190), (206, 112, 128)],
    [(196, 180, 226), (122, 100, 166)],
]
PORTRAITS = {"nili", "nili_freude", "cat", "dog", "adventure_labor", "age_child", "age_adult", "age_senior"}


def main():
    source = Path(sys.argv[1])
    target = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).parent.parent / "assets/ui"
    for path in sorted(source.glob("*.pam")):
        rgba = load(path)
        scene = path.stem.startswith(("island_", "adventure_cover_"))
        if scene:
            size = SCENES[path.stem.split("_")[0]]
            image = picture(brighten(shrink(rgba, size), 0.86, 1.08)).convert("RGB")
        elif path.stem in PORTRAITS or path.stem.startswith("patron_"):
            image = portrait(rgba, path.stem)
        else:
            image = symbol(rgba)
        save(image, target / f"{path.stem}.png")
        if path.stem == "nili_freude" and len(sys.argv) == 2:
            portrait(rgba, path.stem, 192).save(APP_ICON, optimize=True)


if __name__ == "__main__":
    main()
