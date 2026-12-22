"""2D orthographic camera backed by the native `pyron-2d` crate."""

from __future__ import annotations

from pyron.native.loader import NativeCamera2D


class Camera2D:
    """2D camera supporting target tracking, offset, rotation, and zoom."""

    def __init__(
        self,
        target: tuple[float, float] = (0.0, 0.0),
        offset: tuple[float, float] = (0.0, 0.0),
        rotation: float = 0.0,
        zoom: float = 1.0,
    ) -> None:
        self._native = NativeCamera2D(
            target=target,
            offset=offset,
            rotation_deg=rotation,
            zoom=zoom,
        )

    @property
    def target(self) -> tuple[float, float]:
        x, y = self._native.target
        return (float(x), float(y))

    @target.setter
    def target(self, value: tuple[float, float]) -> None:
        self._native.target = value

    @property
    def offset(self) -> tuple[float, float]:
        x, y = self._native.offset
        return (float(x), float(y))

    @offset.setter
    def offset(self, value: tuple[float, float]) -> None:
        self._native.offset = value

    @property
    def rotation(self) -> float:
        return float(self._native.rotation_deg)

    @rotation.setter
    def rotation(self, value: float) -> None:
        self._native.rotation_deg = value

    @property
    def zoom(self) -> float:
        return float(self._native.zoom)

    @zoom.setter
    def zoom(self, value: float) -> None:
        self._native.zoom = value

    def world_to_screen(self, x: float, y: float) -> tuple[float, float]:
        sx, sy = self._native.world_to_screen(x, y)
        return (float(sx), float(sy))

    def screen_to_world(self, x: float, y: float) -> tuple[float, float]:
        wx, wy = self._native.screen_to_world(x, y)
        return (float(wx), float(wy))
