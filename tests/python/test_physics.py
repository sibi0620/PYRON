"""Phase 10 tests for `pyron.physics` (2D overlap checks and 3D rigid-body/raycast)."""

import pyron


def test_2d_collision_helpers() -> None:
    assert pyron.aabb2d_intersects((0, 0, 10, 10), (5, 5, 10, 10)) is True
    assert pyron.aabb2d_intersects((0, 0, 4, 4), (10, 10, 4, 4)) is False
    assert pyron.circle2d_intersects((0, 0, 2), (3, 0, 2)) is True
    assert pyron.circle2d_intersects((0, 0, 1), (5, 0, 1)) is False


def test_physics_world_gravity_and_raycast() -> None:
    world = pyron.PhysicsWorld3D(gravity=(0.0, -9.81, 0.0), floor_y=0.0)
    ball = world.add_body((0.0, 5.0, 0.0), body_type="dynamic", radius=1.0, restitution=0.5)
    target = world.add_body((0.0, 2.0, -6.0), body_type="static", radius=1.0)
    assert world.body_count == 2

    for _ in range(60):
        world.step(1.0 / 60.0)

    _, y, _ = world.get_position(ball)
    assert 1.0 <= y < 5.0

    hit = world.raycast((0.0, 2.0, 0.0), (0.0, 0.0, -1.0))
    assert hit is not None
    assert hit[0] == target
    assert abs(hit[1] - 5.0) < 1e-4
