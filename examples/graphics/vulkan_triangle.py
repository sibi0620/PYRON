"""Milestone A example: opens a real OS window and presents a live Vulkan 1.3+ triangle.

Run interactively until you close the window:
    uv run --no-sync python examples/graphics/vulkan_triangle.py

Or pass `--frames N` for an automated smoke run:
    uv run --no-sync python examples/graphics/vulkan_triangle.py --frames 10
"""

from __future__ import annotations

import argparse

import pyron


def main() -> None:
    parser = argparse.ArgumentParser(description="PYRON live windowed Vulkan triangle demo")
    parser.add_argument(
        "--frames",
        type=int,
        default=None,
        help="Optional frame limit to exit after",
    )
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    args = parser.parse_args()

    summary = pyron.run_vulkan_triangle(
        title="PYRON Vulkan Demo",
        width=args.width,
        height=args.height,
        request_validation=True,
        max_frames=args.frames,
    )
    print("Presentation summary:", summary)


if __name__ == "__main__":
    main()
