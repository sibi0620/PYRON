"""3D rendering context manager and draw helpers backed by `pyron-3d`."""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager

from pyron.colors import ColorTuple
from pyron.graphics.camera3d import Camera3D
from pyron.native.loader import NativeDrawBatch3D

_default_batch_3d = NativeDrawBatch3D()


def get_3d_batch() -> NativeDrawBatch3D:
    return _default_batch_3d


@contextmanager
def begin_3d(camera: Camera3D) -> Iterator[None]:
    """Scope 3D drawing commands to `camera`."""
    _default_batch_3d.begin(camera.native)
    try:
        yield
    finally:
        _default_batch_3d.end()


def draw_cube(
    position: tuple[float, float, float],
    size: tuple[float, float, float],
    color: ColorTuple,
) -> None:
    _default_batch_3d.draw_cube(position, size, color)


def draw_grid(slices: int, spacing: float) -> None:
    _default_batch_3d.draw_grid(slices, spacing)
