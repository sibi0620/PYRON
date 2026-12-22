"""3D camera backed by the native `pyron-3d` crate (`glam`)."""

from __future__ import annotations

from pyron.native.loader import NativeCamera3D


class Camera3D:
    """Right-handed 3D camera supporting perspective and orthographic projections."""

    def __init__(
        self,
        position: tuple[float, float, float] = (5.0, 5.0, 5.0),
        target: tuple[float, float, float] = (0.0, 0.0, 0.0),
        *,
        up: tuple[float, float, float] = (0.0, 1.0, 0.0),
        fovy: float = 60.0,
        aspect: float = 16.0 / 9.0,
        near: float = 0.1,
        far: float = 1000.0,
        projection: str = "perspective",
    ) -> None:
        self._native = NativeCamera3D(
            position=position,
            target=target,
            up=up,
            fovy_deg=fovy,
            aspect=aspect,
            near=near,
            far=far,
            projection=projection,
        )

    @property
    def native(self) -> NativeCamera3D:
        return self._native

    def view_matrix(self) -> list[float]:
        return list(self._native.view_matrix())

    def projection_matrix(self) -> list[float]:
        return list(self._native.projection_matrix())

    def view_projection_matrix(self) -> list[float]:
        return list(self._native.view_projection_matrix())
