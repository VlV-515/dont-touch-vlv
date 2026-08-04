#!/usr/bin/env python3
"""Generate local WAV assets bundled by package-app.sh."""

import math
import pathlib
import struct
import wave

SAMPLE_RATE = 44_100
DESTINATION = pathlib.Path(__file__).resolve().parent.parent / "Assets" / "Sounds"


def write_tone(filename: str, notes: tuple[float, ...], duration: float) -> None:
    frames = bytearray()
    total_frames = int(SAMPLE_RATE * duration)
    for index in range(total_frames):
        time = index / SAMPLE_RATE
        envelope = min(1.0, index / (SAMPLE_RATE * 0.015)) * max(0.0, 1.0 - time / duration)
        value = sum(math.sin(2 * math.pi * frequency * time) for frequency in notes) / len(notes)
        frames.extend(struct.pack("<h", int(value * envelope * 8_500)))
    with wave.open(str(DESTINATION / filename), "wb") as output:
        output.setnchannels(1)
        output.setsampwidth(2)
        output.setframerate(SAMPLE_RATE)
        output.writeframes(frames)


def main() -> None:
    DESTINATION.mkdir(parents=True, exist_ok=True)
    write_tone("soft-chime.wav", (659.25, 783.99), 0.34)
    write_tone("alert.wav", (523.25, 659.25, 1046.5), 0.22)


if __name__ == "__main__":
    main()
