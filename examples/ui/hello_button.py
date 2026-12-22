"""Simple beginner-friendly PYRON window with a HELLO button — no bitmap font boilerplate!

Run:
    uv run --no-sync python examples/ui/hello_button.py

Controls:
    Space / Enter : Press the HELLO button
    Escape        : Close the window
"""

import argparse

import pyron

parser = argparse.ArgumentParser(description="PYRON Hello Button")
parser.add_argument("--frames", type=int, default=None)
args = parser.parse_args()

pyron.init_window(640, 360, "PYRON — Hello Button")
pyron.set_target_fps(60)

clicks = 0
frame = 0

while not pyron.window_should_close():
    if pyron.key_down("escape"):
        break
    if args.frames is not None and frame >= args.frames:
        break

    pressed = pyron.key_down("space") or pyron.key_down("enter")
    if pyron.key_pressed("space") or pyron.key_pressed("enter"):
        clicks += 1
        pyron.log_info(f"Hello from PYRON! (click #{clicks})")

    w, h = pyron.get_screen_width(), pyron.get_screen_height()
    bw, bh = 280, 88
    bx, by = (w - bw) / 2, (h - bh) / 2 + (3 if pressed else 0)
    text_w = pyron.measure_text("HELLO", 6)

    pyron.begin_frame()
    pyron.clear_screen((18, 20, 31))
    pyron.fill_rect(bx - 4, by - 4, bw + 8, bh + 8, (90, 140, 242))
    pyron.fill_rect(bx, by, bw, bh, (46, 184, 107) if pressed else (41, 97, 217))
    pyron.write_text("HELLO", bx + (bw - text_w) / 2, by + (bh - 42) / 2, 6, pyron.WHITE)
    if clicks > 0:
        label = f"CLICKS: {clicks}"
        lw = pyron.measure_text(label, 3)
        pyron.write_text(label, (w - lw) / 2, by + bh + 24, 3, pyron.YELLOW)
    pyron.end_frame()
    frame += 1

pyron.close_window()
