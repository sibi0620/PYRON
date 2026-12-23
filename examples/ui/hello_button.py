"""Simple beginner-friendly PYRON window with a real mouse-clickable HELLO button.

Run:
    uv run --no-sync python examples/ui/hello_button.py

Controls:
    Mouse click   : Click the HELLO button
    Space / Enter : Press the HELLO button with the keyboard
    Escape        : Close the window
"""

import argparse

import pyron

# 1. Read optional --frames argument.
parser = argparse.ArgumentParser(description="PYRON Hello Button")
parser.add_argument("--frames", type=int, default=None)
args = parser.parse_args()

# 2. Open the native Vulkan window at 60 FPS.
pyron.init_window(640, 360, "PYRON — Hello Button")
pyron.set_target_fps(60)

clicks = 0
frame = 0

# 3. Main loop — hover and click the button with your mouse (or press Space)!
while not pyron.window_should_close():
    if pyron.key_down("escape"):
        break
    if args.frames is not None and frame >= args.frames:
        break

    w, h = pyron.get_screen_width(), pyron.get_screen_height()
    bw, bh = 280, 88

    pyron.begin_frame()
    pyron.clear_screen(pyron.MIDNIGHT)

    if pyron.button("HELLO", (w - bw) / 2, (h - bh) / 2, bw, bh, font_size=6, hotkey="space"):
        clicks += 1
        pyron.log_info(f"Hello from PYRON! (click #{clicks})")

    if clicks > 0:
        label = f"CLICKS: {clicks}"
        lw = pyron.measure_text(label, 3)
        pyron.write_text(label, (w - lw) / 2, (h + bh) / 2 + 24, 3, pyron.GOLD)

    pyron.end_frame()
    frame += 1

# 4. Clean up and close.
pyron.close_window()
