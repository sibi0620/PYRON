"""2D overlap helpers and fixed-timestep 3D physics world backed by `pyron-physics`."""

from __future__ import annotations

from pyron.native.loader import (
    NativePhysicsWorld3D,
    aabb2d_intersects,
    aabb2d_intersects_batch,
    circle2d_intersects,
    count_aabb2d_intersections,
)


class PhysicsWorld3D:
    """Fixed-timestep 3D physics simulation world."""

    def __init__(
        self,
        gravity: tuple[float, float, float] = (0.0, -9.81, 0.0),
        floor_y: float | None = 0.0,
    ) -> None:
        self._native = NativePhysicsWorld3D(gravity=gravity, floor_y=floor_y)

    def add_body(
        self,
        position: tuple[float, float, float],
        *,
        body_type: str = "dynamic",
        radius: float = 1.0,
        mass: float = 1.0,
        restitution: float = 0.5,
    ) -> int:
        return int(
            self._native.add_body(
                position,
                body_type=body_type,
                radius=radius,
                mass=mass,
                restitution=restitution,
            )
        )

    def get_position(self, body_id: int) -> tuple[float, float, float]:
        x, y, z = self._native.body_position(body_id)
        return (float(x), float(y), float(z))

    @property
    def body_count(self) -> int:
        return int(self._native.body_count())

    def step(self, dt: float) -> None:
        self._native.step(dt)

    def raycast(
        self,
        origin: tuple[float, float, float],
        direction: tuple[float, float, float],
    ) -> tuple[int, float] | None:
        hit = self._native.raycast(origin, direction)
        return None if hit is None else (int(hit[0]), float(hit[1]))


__all__ = [
    "PhysicsWorld3D",
    "aabb2d_intersects",
    "aabb2d_intersects_batch",
    "circle2d_intersects",
    "count_aabb2d_intersections",
]
