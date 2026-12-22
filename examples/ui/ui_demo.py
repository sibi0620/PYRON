"""Simple immediate-mode UI demo (panel, label, button, checkbox, slider).

Run:
    uv run --no-sync python examples/ui/ui_demo.py
"""

import pyron

# 1. Create a dark-themed UI context.
ui = pyron.UI(theme="dark")
fullscreen = False
volume = 0.5

# 2. Start a UI frame with a simulated mouse click inside the panel.
ui.begin(mouse_x=40.0, mouse_y=55.0, mouse_down=True, mouse_pressed=True)

# 3. Place widgets inside a 400x300 panel.
with ui.panel(width=400, height=300):
    ui.label("Welcome to PYRON")
    if ui.button("Start Game"):
        print("Start clicked!")
    fullscreen = ui.checkbox("Fullscreen", checked=fullscreen)
    volume = ui.slider("Volume", volume, min=0.0, max=1.0)

# 4. Finish the UI frame and print the result.
draw_commands = ui.end()
print(
    f"UI frame built: {draw_commands} draw cmds | capture_mouse={ui.want_capture_mouse} "
    f"| fullscreen={fullscreen} | volume={volume:.2f}"
)
