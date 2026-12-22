"""Phase 8 tests for `Camera3D`, procedural `Mesh3D`, and `begin_3d` batching."""

import math

import pytest

import pyron
from pyron.errors import InvalidArgumentError


def test_camera3d_matrices() -> None:
    cam = pyron.Camera3D(position=(5.0, 5.0, 5.0), target=(0.0, 0.0, 0.0))
    vp = cam.view_projection_matrix()
    assert len(vp) == 16
    assert all(math.isfinite(v) for v in vp)

    ortho = pyron.Camera3D(projection="orthographic")
    assert len(ortho.projection_matrix()) == 16

    with pytest.raises(InvalidArgumentError):
        pyron.Camera3D(projection="fisheye")


def test_procedural_meshes() -> None:
    cube = pyron.Mesh3D.cube((2.0, 2.0, 2.0))
    assert cube.vertex_count == 24
    assert cube.triangle_count == 12

    plane = pyron.Mesh3D.plane(10.0, 10.0)
    assert plane.vertex_count == 4
    assert plane.triangle_count == 2

    sphere = pyron.Mesh3D.sphere(1.0, segments=16, rings=8)
    assert sphere.triangle_count == 16 * 8 * 2


def test_begin_3d_context_and_draw_batch() -> None:
    cam = pyron.Camera3D(position=(5.0, 5.0, 5.0), target=(0.0, 0.0, 0.0))
    batch = pyron.get_3d_batch()
    assert not batch.is_active()

    with pyron.begin_3d(cam):
        assert batch.is_active()
        pyron.draw_cube((0.0, 0.0, 0.0), (2.0, 2.0, 2.0), pyron.RED)
        pyron.draw_grid(10, 1.0)

    assert not batch.is_active()
    assert len(batch) == 2
    assert batch.command_kinds() == ["cube", "grid"]
