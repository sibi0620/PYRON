"""Universal 3D model viewer for Blender `.glb`, `.gltf`, and `.obj` files.

Export from Blender via: File -> Export -> glTF 2.0 (.glb)

Run:
    uv run --no-sync python examples/3d/model_viewer.py path/to/model.glb

Controls:
    A/D or Left/Right : Orbit camera around the model
    W/S or Up/Down    : Move camera up or down
    Q/E               : Zoom in or out
    Escape            : Close window
"""

import argparse

import pyron

# 1. Read the model file path from the command line.
parser = argparse.ArgumentParser(description="PYRON 3D model viewer")
parser.add_argument("model", help="Path to a .glb, .gltf, or .obj file")
parser.add_argument("--frames", type=int, default=None, help="Exit after N frames")
args = parser.parse_args()

# 2. Show model details (meshes, vertices, triangles, materials).
model_info = pyron.load_model_info(args.model)
pyron.log_info("Model metadata:", model_info)

# 3. Open the native Vulkan 3D viewer window.
summary = pyron.run_vulkan_model(args.model, max_frames=args.frames)
pyron.log_info("Viewer closed:", summary)
