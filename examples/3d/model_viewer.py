"""Universal native Vulkan 3D model viewer for `.glb`, `.gltf`, and `.obj` files.

Export from Blender via: File -> Export -> glTF 2.0 (.glb)

Run:
    uv run --no-sync python examples/3d/model_viewer.py path/to/model.glb

Controls:
    A/D or Left/Right : Orbit camera
    W/S or Up/Down    : Raise/lower camera
    Q/E               : Zoom in/out
    Escape            : Quit
"""

from __future__ import annotations

import argparse

import pyron


def main() -> None:
    parser = argparse.ArgumentParser(description="PYRON native Vulkan 3D model viewer")
    parser.add_argument("model", help="Path to a .glb, .gltf, or .obj file")
    parser.add_argument("--frames", type=int, default=None)
    args = parser.parse_args()

    info = pyron.load_model_info(args.model)
    pyron.log_info("Model metadata:", info)

    summary = pyron.run_vulkan_model(args.model, max_frames=args.frames)
    pyron.log_info("Viewer closed:", summary)


if __name__ == "__main__":
    main()
