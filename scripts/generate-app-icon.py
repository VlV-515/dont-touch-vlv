#!/usr/bin/env python3
"""Generate Dont Touch vlv icon PNG and macOS .icns without extra dependencies."""

from pathlib import Path
import math
import subprocess
import struct
import zlib

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "Assets"
ICONSET = ASSETS / "AppIcon.iconset"

SIZE = 1024


def make_icon():
    pixels = bytearray(SIZE * SIZE * 3)

    def set_pixel(x, y, color):
        index = (y * SIZE + x) * 3
        pixels[index:index + 3] = bytes(color)

    def inside_rounded_rect(x, y, left, top, right, bottom, radius):
        close_x = min(max(x, left + radius), right - radius)
        close_y = min(max(y, top + radius), bottom - radius)
        return (x - close_x) ** 2 + (y - close_y) ** 2 <= radius ** 2

    def inside_hand(x, y):
        def rounded(left, top, right, bottom, radius):
            return inside_rounded_rect(x, y, left, top, right, bottom, radius)

        palm = rounded(364, 442, 670, 752, 80)
        fingers = any((
            rounded(449, 280, 535, 573, 43), rounded(556, 252, 642, 573, 43),
            rounded(663, 292, 749, 573, 43), rounded(342, 397, 428, 625, 43),
        ))
        thumb = 340 < x < 500 and 510 < y < 770 and y > 0.85 * x + 210
        return palm or fingers or thumb

    for y in range(SIZE):
        for x in range(SIZE):
            # Midnight-violet background, rounded-square silhouette.
            if not inside_rounded_rect(x, y, 28, 28, 996, 996, 220):
                set_pixel(x, y, (255, 255, 255))
                continue
            progress = (x + y) / (SIZE * 2)
            color = (max(9, int(33 - 25 * progress)), max(12, int(19 - 7 * progress)), max(34, int(77 - 43 * progress)))
            distance = math.hypot(x - 512, y - 512)
            if distance <= 335:
                disc_progress = (x + y) / (SIZE * 2)
                color = (int(255 - 28 * disc_progress), int(107 - 56 * disc_progress), int(107 - 17 * disc_progress))
            if inside_hand(x, y):
                color = (255, 249, 246)
            if 320 <= distance <= 335:
                color = (255, 255, 255)
            set_pixel(x, y, color)

    png = ASSETS / "AppIcon-source.png"

    def chunk(kind, payload):
        return struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", zlib.crc32(kind + payload) & 0xffffffff)

    rgba_rows = bytearray()
    for y in range(SIZE):
        rgba_rows.append(0)
        start = y * SIZE * 3
        for index in range(start, start + SIZE * 3, 3):
            rgba_rows.extend(pixels[index:index + 3])
            rgba_rows.append(255)
    png.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rgba_rows), level=9))
        + chunk(b"IEND", b"")
    )
    return png


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    ICONSET.mkdir(exist_ok=True)
    source = make_icon()
    sizes = {
        "icon_16x16.png": 16, "icon_16x16@2x.png": 32,
        "icon_32x32.png": 32, "icon_32x32@2x.png": 64,
        "icon_128x128.png": 128, "icon_128x128@2x.png": 256,
        "icon_256x256.png": 256, "icon_256x256@2x.png": 512,
        "icon_512x512.png": 512, "icon_512x512@2x.png": 1024,
    }
    for name, size in sizes.items():
        subprocess.run(["sips", "-z", str(size), str(size), str(source), "--out", str(ICONSET / name)], check=True, capture_output=True)


if __name__ == "__main__":
    main()
