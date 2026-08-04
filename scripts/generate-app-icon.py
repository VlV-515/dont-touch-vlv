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
            # Opaque midnight background: no white square around the app icon.
            progress = (x + y) / (SIZE * 2)
            color = (int(24 - 13 * progress), int(38 - 22 * progress), int(74 - 40 * progress))
            # Guard-eye mark: watching when locked, invisible input effect otherwise.
            if inside_rounded_rect(x, y, 118, 118, 906, 906, 256):
                color = (21, 30, 58)
            eye_width = 348 * max(0, 1 - ((y - 512) / 262) ** 2) ** 0.5
            if 250 <= y <= 774 and abs(x - 512) <= eye_width:
                color = (237, 247, 255)
            iris_distance = math.hypot(x - 512, y - 512)
            if iris_distance <= 164:
                iris_progress = min(1, iris_distance / 164)
                color = (int(184 - 149 * iris_progress), int(255 - 40 * iris_progress), int(245 - 58 * iris_progress))
            if iris_distance <= 77:
                color = (17, 27, 57)
            if math.hypot(x - 452, y - 444) <= 31:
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
