"""Hello PYRON: checks the native Rust engine, Vulkan GPU, and runs a 3-frame loop.

Run:
    uv run --no-sync python examples/getting_started/hello_pyron.py
"""

import pyron

# 1. Show engine version and GPU details.
print(f"PYRON {pyron.native_version()} (ABI v{pyron.native_abi_version()})")
print("Backend:", pyron.get_backend_info())
print("Vulkan GPU:", pyron.probe_vulkan(request_validation=True))

# 2. Create a headless App that runs at a fixed 60 updates per second.
app = pyron.App("Hello PYRON", 1280, 720, fixed_timestep=1.0 / 60.0)


@app.update
def update(dt: float) -> None:
    print(f"  frame {app.frame_count}: dt={dt:.4f}s")


# 3. Run 3 frames and shut down cleanly.
frames = app.run(max_frames=3, fixed_dt_override=1.0 / 60.0)
app.shutdown()
print(f"Finished cleanly after {frames} frame(s).")
