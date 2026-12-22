"""Anti-aliased UTF-8 TTF/OTF GPU text demo in PYRON (English, accents, Tamil, ASCII).

Run:
    uv run --no-sync python examples/ui/utf8_text.py
"""

import argparse
from pathlib import Path

import pyron

CANDIDATE_FONTS = [
    r"C:\Windows\Fonts\Nirmala.ttf",
    r"C:\Windows\Fonts\Nirmala.ttc",
    r"C:\Windows\Fonts\segoeui.ttf",
    r"C:\Windows\Fonts\arial.ttf",
]


def main() -> None:
    parser = argparse.ArgumentParser(description="PYRON UTF-8 GPU text demo")
    parser.add_argument("--font", type=str, default=None, help="Path to a .ttf/.otf font")
    parser.add_argument("--frames", type=int, default=None)
    args = parser.parse_args()

    pyron.init_window(800, 420, "PYRON — UTF-8 & ASCII GPU Text")
    pyron.set_target_fps(60)

    font_path = args.font or next((p for p in CANDIDATE_FONTS if Path(p).exists()), None)
    if font_path:
        pyron.load_font(font_path, 36.0)
        size = 36.0
    else:
        pyron.log_warning("No TTF font found; falling back to built-in 5x7 ASCII font")
        size = 3.0

    frame = 0
    while not pyron.window_should_close():
        if pyron.key_down("escape"):
            break
        if args.frames is not None and frame >= args.frames:
            break

        pyron.begin_frame()
        pyron.clear_screen((16, 18, 28))
        pyron.write_text("Hello, PYRON!  (ASCII & UTF-8)", 48, 60, size, pyron.WHITE)
        if font_path:
            pyron.write_text("தமிழ் வணக்கம்!  •  Café  •  Naïve", 48, 140, size, pyron.YELLOW)
            pyron.write_text("Symbols: @#$%&*()[]{}<>+=~^\\|", 48, 220, 26.0, pyron.CYAN)
            pyron.write_text("Anti-aliased Vulkan GPU Font Atlas", 48, 300, 24.0, pyron.GREEN)
        else:
            pyron.write_text("SYMBOLS: @#$%&*()[]{}<>+=~^\\|", 48, 140, 2.5, pyron.CYAN)
        pyron.end_frame()
        frame += 1

    pyron.unload_font()
    pyron.close_window()


if __name__ == "__main__":
    main()
