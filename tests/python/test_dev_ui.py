"""Milestone K tests verifying the developer overlay renders via `pyron.UI`."""

from pyron.debug import FrameStats
from pyron.debug.dev_ui import render_dev_overlay_ui
from pyron.ui import UI


def test_dev_overlay_renders_ui_commands() -> None:
    ui = UI(theme="dark")
    stats = FrameStats(
        frame_index=10,
        fps=60.0,
        frame_time_ms=16.6,
        draw_calls=5,
        vertices=120,
        entities=3,
    )
    cmds = render_dev_overlay_ui(ui, stats)
    assert cmds >= 6
