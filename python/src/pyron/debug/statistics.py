"""Per-frame runtime statistics snapshot."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(slots=True)
class FrameStats:
    """Snapshot of performance counters for a single frame."""

    frame_index: int = 0
    fps: float = 0.0
    frame_time_ms: float = 0.0
    draw_calls: int = 0
    vertices: int = 0
    entities: int = 0
