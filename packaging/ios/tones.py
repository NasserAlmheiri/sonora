"""Writes three short test tones as WAV files, for playing in a simulator.

usage: tones.py <folder>
"""

import math
import struct
import sys
import wave
from pathlib import Path

RATE = 44_100
SECONDS = 40
# The tones differ, so a skip from one to the next is plain in a waveform or a spectrum.
TONES = {"first": 440.0, "second": 554.37, "third": 659.25}


def write(path: Path, pitch: float) -> None:
    frames = bytearray()
    for index in range(RATE * SECONDS):
        # A slow swell keeps the level moving, which is what a visualizer draws.
        swell = 0.35 + 0.25 * math.sin(2 * math.pi * 0.5 * index / RATE)
        sample = int(32767 * swell * math.sin(2 * math.pi * pitch * index / RATE))
        frames += struct.pack("<hh", sample, sample)
    with wave.open(str(path), "wb") as tone:
        tone.setnchannels(2)
        tone.setsampwidth(2)
        tone.setframerate(RATE)
        tone.writeframes(bytes(frames))


def main() -> None:
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    for name, pitch in TONES.items():
        write(folder / f"{name}.wav", pitch)


if __name__ == "__main__":
    main()
