"""Simple beginner-friendly PYRON window (native `winit` + Vulkan GPU under the hood).

Run:
    uv run --no-sync python examples/getting_started/black_window.py
"""

import pyron

pyron.init_window(800, 600, "PYRON — Black Window")
pyron.set_target_fps(60)

while not pyron.window_should_close():
    if pyron.key_down("escape"):
        break
    pyron.begin_frame()
    pyron.clear_screen(pyron.BLACK)
    pyron.end_frame()

pyron.close_window()
