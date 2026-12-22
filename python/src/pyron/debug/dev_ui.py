"""Developer UI inspector built directly on `pyron.UI` (Milestone K)."""

from __future__ import annotations

from pyron.debug.statistics import FrameStats
from pyron.ui import UI


def render_dev_overlay_ui(ui: UI, stats: FrameStats, *, x: float = 12.0, y: float = 12.0) -> int:
    """Emit a developer performance overlay panel using PYRON's native UI system."""
    ui.begin()
    with ui.panel(x=x, y=y, width=300.0, height=160.0):
        ui.label(f"FPS: {stats.fps:.1f} ({stats.frame_time_ms:.2f} ms)")
        ui.label(f"Frame: {stats.frame_index}")
        ui.label(f"Draws: {stats.draw_calls} | Verts: {stats.vertices}")
        ui.label(f"Entities: {stats.entities}")
    return ui.end()
