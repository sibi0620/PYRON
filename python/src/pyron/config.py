"""Configuration dataclasses for PYRON applications."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(slots=True)
class AppConfig:
    """Configuration options passed when creating a `pyron.App`."""

    title: str = "PYRON"
    width: int = 1280
    height: int = 720
    vsync: bool = True
    fixed_timestep: float = 1.0 / 60.0
    max_delta_time: float = 0.25
    target_fps: int | None = None
