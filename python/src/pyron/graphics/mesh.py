"""Procedural 3D mesh builders backed by `pyron-3d`."""

from __future__ import annotations

from pyron.native.loader import NativeMesh3D


class Mesh3D:
    """Indexed 3D triangle mesh."""

    def __init__(self, native_mesh: NativeMesh3D) -> None:
        self._native = native_mesh

    @classmethod
    def cube(cls, size: tuple[float, float, float] = (1.0, 1.0, 1.0)) -> Mesh3D:
        return cls(NativeMesh3D.cube(size))

    @classmethod
    def plane(cls, width: float = 1.0, depth: float = 1.0) -> Mesh3D:
        return cls(NativeMesh3D.plane(width, depth))

    @classmethod
    def sphere(cls, radius: float = 1.0, segments: int = 16, rings: int = 8) -> Mesh3D:
        return cls(NativeMesh3D.uv_sphere(radius, segments, rings))

    @property
    def vertex_count(self) -> int:
        return int(self._native.vertex_count)

    @property
    def triangle_count(self) -> int:
        return int(self._native.triangle_count)
