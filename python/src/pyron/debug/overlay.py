"""Text formatter for the PYRON debug overlay."""

from __future__ import annotations

from pyron.debug.statistics import FrameStats


def format_debug_overlay(stats: FrameStats) -> list[str]:
    """Format a `FrameStats` snapshot into overlay lines."""
    return [
        f"FPS: {stats.fps:.1f} ({stats.frame_time_ms:.2f} ms)",
        f"Frame: {stats.frame_index}",
        f"Draw calls: {stats.draw_calls} | Vertices: {stats.vertices}",
        f"Entities: {stats.entities}",
    ]
