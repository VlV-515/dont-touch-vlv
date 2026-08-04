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

    for y in range(SIZE):
        for x in range(SIZE):
            # Opaque background avoids the white square from the original icon.
            progress = (x + y) / (SIZE * 2)
            color = (int(37 - 24 * progress), int(32 - 16 * progress), int(65 - 32 * progress))
            distance = math.hypot(x - 512, y - 512)

            # Raised keyboard key, then a simple, high-contrast padlock.
            if inside_rounded_rect(x, y, 156, 156, 868, 868, 196):
                color = (36, 41, 68)
            if inside_rounded_rect(x, y, 386, 282, 638, 574, 124):
                lock_progress = (x + y) / (SIZE * 2)
                color = (int(169 - 51 * lock_progress), int(213 - 95 * lock_progress), int(255 - 14 * lock_progress))
            if inside_rounded_rect(x, y, 442, 350, 582, 556, 70):
                color = (36, 41, 68)
            if inside_rounded_rect(x, y, 316, 474, 708, 774, 88):
                lock_progress = (x + y) / (SIZE * 2)
                color = (int(169 - 51 * lock_progress), int(213 - 95 * lock_progress), int(255 - 14 * lock_progress))
            if math.hypot(x - 512, y - 594) <= 36 or inside_rounded_rect(x, y, 482, 592, 542, 690, 28):
                color = (32, 37, 66)
            if 388 <= distance <= 392:
                color = (111, 141, 190)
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
