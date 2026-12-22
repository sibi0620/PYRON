"""Simple native PYRON window (`winit` + Vulkan) with a "HELLO" button.

Run:
    uv run --no-sync python examples/ui/hello_button.py

Controls:
    Space / Enter : Press the HELLO button
    Escape        : Close the window
"""

from __future__ import annotations

import argparse

import pyron

# Minimal 5x7 bitmap font for the "HELLO" label on the button.
FONT_5X7: dict[str, list[str]] = {
    "H": [
        "#...#",
        "#...#",
        "#...#",
        "#####",
        "#...#",
        "#...#",
        "#...#",
    ],
    "E": [
        "#####",
        "#....",
        "#....",
        "####.",
        "#....",
        "#....",
        "#####",
    ],
    "L": [
        "#....",
        "#....",
        "#....",
        "#....",
        "#....",
        "#....",
        "#####",
    ],
    "O": [
        ".###.",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        ".###.",
    ],
}

Rect = tuple[float, float, float, float, float, float, float, float]


def _rect(x: float, y: float, w: float, h: float, c: tuple[float, float, float, float]) -> Rect:
    return (x, y, w, h, c[0], c[1], c[2], c[3])


def _draw_text_5x7(
    text: str,
    cx: float,
    cy: float,
    scale: float,
    color: tuple[float, float, float, float],
) -> list[Rect]:
    char_w = 5 * scale
    gap = 2 * scale
    total_w = len(text) * char_w + max(0, len(text) - 1) * gap
    total_h = 7 * scale
    start_x = cx - total_w / 2.0
    start_y = cy - total_h / 2.0

    rects: list[Rect] = []
    for idx, ch in enumerate(text):
        glyph = FONT_5X7.get(ch)
        if not glyph:
            continue
        gx = start_x + idx * (char_w + gap)
        for row, line in enumerate(glyph):
            for col, px in enumerate(line):
                if px == "#":
                    rects.append(_rect(gx + col * scale, start_y + row * scale, scale, scale, color))
    return rects


def main() -> None:
    parser = argparse.ArgumentParser(description="PYRON Hello Button example")
    parser.add_argument("--frames", type=int, default=None)
    args = parser.parse_args()

    bg = (0.07, 0.08, 0.12, 1.0)
    border_col = (0.35, 0.55, 0.95, 1.0)
    btn_idle = (0.16, 0.38, 0.85, 1.0)
    btn_pressed = (0.18, 0.72, 0.42, 1.0)
    text_col = (1.0, 1.0, 1.0, 1.0)

    clicks = 0
    was_down = False
    flash = 0.0

    def on_frame(
        dt: float,
        w: int,
        h: int,
        keys: list[str],
    ) -> tuple[tuple[float, float, float, float], list[Rect], str | None, bool]:
        nonlocal clicks, was_down, flash

        if "escape" in keys:
            return (bg, [], None, True)

        is_down = "space" in keys or "enter" in keys
        new_title: str | None = None
        if is_down and not was_down:
            clicks += 1
            flash = 0.25
            pyron.log_info(f"Hello from PYRON! (click #{clicks})")
            new_title = f"PYRON Hello Button — clicked {clicks}x"
        was_down = is_down
        flash = max(0.0, flash - dt)

        bw, bh = 280.0, 88.0
        bx, by = (w - bw) / 2.0, (h - bh) / 2.0
        if flash > 0.0 or is_down:
            by += 3.0
            fill = btn_pressed
        else:
            fill = btn_idle

        rects = [
            _rect(bx - 4.0, by - 4.0, bw + 8.0, bh + 8.0, border_col),
            _rect(bx, by, bw, bh, fill),
        ]
        rects.extend(_draw_text_5x7("HELLO", bx + bw / 2.0, by + bh / 2.0, 6.0, text_col))
        return (bg, rects, new_title, False)

    summary = pyron.run_vulkan_2d(
        on_frame,
        title="PYRON Hello Button — Press Space or Enter",
        width=640,
        height=360,
        max_frames=args.frames,
    )
    pyron.log_info("Closed:", summary)


if __name__ == "__main__":
    main()
