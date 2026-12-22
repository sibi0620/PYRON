"""Phase 7 tests for `Camera2D`, color constants, and 2D draw-command batching."""

import pytest

import pyron


def test_camera2d_world_screen_roundtrip() -> None:
    cam = pyron.Camera2D(target=(100.0, 50.0), offset=(640.0, 360.0), rotation=30.0, zoom=2.0)
    sx, sy = cam.world_to_screen(125.0, 75.0)
    wx, wy = cam.screen_to_world(sx, sy)
    assert wx == pytest.approx(125.0, abs=1e-4)
    assert wy == pytest.approx(75.0, abs=1e-4)


def test_2d_drawing_batch_and_layer_sorting() -> None:
    pyron.begin_2d_frame()
    pyron.clear_background(pyron.DARK_GRAY)
    pyron.draw_rectangle(50, 50, 200, 100, pyron.RED, layer=2)
    pyron.draw_circle(400, 200, 50, pyron.BLUE, layer=0)
    pyron.draw_line(0, 0, 300, 300, pyron.WHITE, layer=1)
    pyron.draw_triangle((0, 0), (10, 0), (5, 10), pyron.GREEN, layer=2)
    pyron.draw_text("Hello PYRON", 20, 20, 24, pyron.WHITE, layer=3)

    batch = pyron.get_2d_batch()
    assert len(batch) == 5
    batch.sort_by_layer()
    assert batch.command_kinds() == [
        ("circle", 0),
        ("line", 1),
        ("rectangle", 2),
        ("triangle", 2),
        ("text", 3),
    ]
    assert batch.estimated_vertex_count() > 0
    assert batch.clear_color() is not None
