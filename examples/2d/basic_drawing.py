"""Basic 2D drawing example using PYRON's camera and drawing commands.

Run:
    uv run --no-sync python examples/2d/basic_drawing.py
"""

import pyron

# 1. Create a 2D camera zoomed in 1.5x looking at world position (100, 50).
camera = pyron.Camera2D(target=(100.0, 50.0), offset=(640.0, 360.0), zoom=1.5)
print("Screen position of world point (120, 70):", camera.world_to_screen(120.0, 70.0))

# 2. Record 2D shapes with different draw layers (lower layer draws first).
pyron.begin_2d_frame()
pyron.clear_background(pyron.DARK_GRAY)
pyron.draw_rectangle(50, 50, 200, 100, pyron.RED, layer=1)
pyron.draw_circle(400, 200, 50, pyron.BLUE, layer=0)
pyron.draw_line(0, 0, 300, 300, pyron.WHITE, layer=2)
pyron.draw_text("Hello PYRON", 20, 20, 24, pyron.WHITE, layer=3)

# 3. Sort commands by layer so background shapes draw behind foreground ones.
batch = pyron.get_2d_batch()
batch.sort_by_layer()
print("Sorted commands:", batch.command_kinds())
print("Estimated vertices:", batch.estimated_vertex_count())
