"""Opens a native Vulkan window and draws a colorful triangle.

Run:
    uv run --no-sync python examples/graphics/vulkan_triangle.py

Optional flags:
    --frames 10     Close automatically after 10 frames
    --width 1280    Window width
    --height 720    Window height
"""

import argparse

import pyron

# 1. Read optional command-line settings.
parser = argparse.ArgumentParser(description="PYRON Vulkan triangle demo")
parser.add_argument("--frames", type=int, default=None, help="Exit after N frames")
parser.add_argument("--width", type=int, default=1280)
parser.add_argument("--height", type=int, default=720)
args = parser.parse_args()

# 2. Open the window and draw the triangle using PYRON's built-in Vulkan shaders.
summary = pyron.run_vulkan_triangle(
    title="PYRON Vulkan Demo",
    width=args.width,
    height=args.height,
    request_validation=True,
    max_frames=args.frames,
)
print("Presentation summary:", summary)
