"""Tests for image decoding, Vulkan GPU texture upload, and `.obj`/`.glb` model loading."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

import pyron


def _make_png(width: int, height: int, rgba: tuple[int, int, int, int]) -> bytes:
    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = b"".join(b"\x00" + bytes(rgba) * width for _ in range(height))
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw))
        + chunk(b"IEND", b"")
    )


def test_load_image_and_upload_vulkan_texture(tmp_path: Path) -> None:
    png_path = tmp_path / "swatch.png"
    png_path.write_bytes(_make_png(4, 4, (255, 64, 32, 255)))

    info = pyron.load_image_info(str(png_path))
    assert info["width"] == 4
    assert info["height"] == 4
    assert info["bytes"] == 4 * 4 * 4
    assert info["format"] == "RGBA8"

    gpu = pyron.probe_vulkan_texture(str(png_path), request_validation=True)
    assert gpu["upload_ok"] is True
    assert gpu["width"] == 4
    assert gpu["height"] == 4
    assert gpu["bytes_uploaded"] == 64
    assert gpu["live_allocations_after_cleanup"] == 0
    assert gpu["live_bytes_after_cleanup"] == 0


def test_load_obj_model_info(tmp_path: Path) -> None:
    obj_path = tmp_path / "pyramid.obj"
    obj_path.write_text(
        "\n".join(
            [
                "v 0 1 0",
                "v -1 0 1",
                "v 1 0 1",
                "v 1 0 -1",
                "v -1 0 -1",
                "f 1 2 3",
                "f 1 3 4",
                "f 1 4 5",
                "f 1 5 2",
                "f 2 5 4 3",
            ]
        ),
        encoding="utf-8",
    )

    info = pyron.load_model_info(str(obj_path))
    assert info["mesh_count"] == 1
    assert info["triangle_count"] == 6
    assert info["index_count"] == 18
    assert info["texture_count"] == 0


def test_load_wav_info(tmp_path: Path) -> None:
    sample_rate = 44100
    channels = 1
    bits = 16
    num_samples = 4410  # 0.1s
    pcm = b"\x00\x00" * num_samples
    byte_rate = sample_rate * channels * (bits // 8)
    block_align = channels * (bits // 8)
    fmt_chunk = struct.pack(
        "<4sIHHIIHH", b"fmt ", 16, 1, channels, sample_rate, byte_rate, block_align, bits
    )
    data_chunk = struct.pack("<4sI", b"data", len(pcm)) + pcm
    riff = struct.pack("<4sI4s", b"RIFF", 4 + len(fmt_chunk) + len(data_chunk), b"WAVE")

    wav_path = tmp_path / "beep.wav"
    wav_path.write_bytes(riff + fmt_chunk + data_chunk)

    info = pyron.load_wav_info(str(wav_path))
    assert info["sample_rate"] == 44100
    assert info["channels"] == 1
    assert info["bits_per_sample"] == 16
    assert abs(info["duration_secs"] - 0.1) < 1e-3
