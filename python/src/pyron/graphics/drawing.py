"""Immediate-style 2D drawing functions backed by native batched draw commands."""

from __future__ import annotations

from pyron.colors import ColorTuple
from pyron.native.loader import NativeDrawBatch2D

_default_batch = NativeDrawBatch2D()


def get_2d_batch() -> NativeDrawBatch2D:
    """Return the active native 2D draw batch."""
    return _default_batch


def begin_2d_frame() -> None:
    """Reset the active 2D draw batch for a new frame."""
    _default_batch.begin_frame()


def clear_background(color: ColorTuple) -> None:
    _default_batch.clear_background(color)


def draw_line(
    x1: float,
    y1: float,
    x2: float,
    y2: float,
    color: ColorTuple,
    *,
    thickness: float = 1.0,
    layer: int = 0,
) -> None:
    _default_batch.draw_line(x1, y1, x2, y2, color, thickness=thickness, layer=layer)


def draw_rectangle(
    x: float,
    y: float,
    width: float,
    height: float,
    color: ColorTuple,
    *,
    layer: int = 0,
) -> None:
    _default_batch.draw_rectangle(x, y, width, height, color, layer=layer)


def draw_circle(
    cx: float,
    cy: float,
    radius: float,
    color: ColorTuple,
    *,
    layer: int = 0,
) -> None:
    _default_batch.draw_circle(cx, cy, radius, color, layer=layer)


def draw_triangle(
    p1: tuple[float, float],
    p2: tuple[float, float],
    p3: tuple[float, float],
    color: ColorTuple,
    *,
    layer: int = 0,
) -> None:
    _default_batch.draw_triangle(p1, p2, p3, color, layer=layer)


def draw_text(
    text: str,
    x: float,
    y: float,
    font_size: float,
    color: ColorTuple,
    *,
    layer: int = 0,
) -> None:
    _default_batch.draw_text(text, x, y, font_size, color, layer=layer)
