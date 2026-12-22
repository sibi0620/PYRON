"""Milestone 1 tests for offline local two-player and four-player multiplayer."""

import pytest

import pyron
from pyron.errors import InvalidArgumentError


def test_version_matches_native_and_is_at_least_0_2_0() -> None:
    assert pyron.__version__ == pyron.native_version()
    parts = tuple(int(p) for p in pyron.__version__.split("."))
    assert parts >= (0, 2, 0)


def test_local_two_player_independent_input_and_movement() -> None:
    session = pyron.LocalSession(max_players=2)
    joined: list[int] = []
    left: list[int] = []
    session.on_player_join(lambda p: joined.append(p.id))
    session.on_player_leave(lambda p: left.append(p.id))

    p1 = session.add_player("Player 1", controller="keyboard", position=(100.0, 100.0))
    p2 = session.add_player("Player 2", controller=0, position=(300.0, 100.0))
    assert joined == [p1.id, p2.id]

    p1.bind("move_left", pyron.KEY_A)
    p1.bind("move_right", pyron.KEY_D)
    p1.bind("move_up", pyron.KEY_W)
    p1.bind("move_down", pyron.KEY_S)

    p2.bind("move_left", pyron.KEY_LEFT)
    p2.bind("move_right", pyron.KEY_RIGHT)
    p2.bind("move_up", pyron.KEY_UP)
    p2.bind("move_down", pyron.KEY_DOWN)

    # P1 moves right, P2 moves left simultaneously with zero interference
    p1.input.set_key(pyron.KEY_D, True)
    p2.input.set_key(pyron.KEY_LEFT, True)

    v1 = p1.input.get_vector("move_left", "move_right", "move_up", "move_down")
    v2 = p2.input.get_vector("move_left", "move_right", "move_up", "move_down")
    assert v1 == (1.0, 0.0)
    assert v2 == (-1.0, 0.0)

    p1.move(v1[0], v1[1], dt=0.5, speed=100.0)
    p2.move(v2[0], v2[1], dt=0.5, speed=100.0)
    assert p1.position == [150.0, 100.0]
    assert p2.position == [250.0, 100.0]
    assert session.shared_camera_target() == (200.0, 100.0)

    with pytest.raises(InvalidArgumentError):
        session.add_player("Overflow")

    assert session.remove_player(p2.id) is True
    assert left == [p2.id]


def test_split_screen_viewports() -> None:
    session = pyron.LocalSession(max_players=4)
    for i in range(4):
        session.add_player(f"P{i + 1}", controller=i)

    vps = session.split_screen_viewports(1280, 720)
    assert len(vps) == 4
    assert (vps[0].x, vps[0].y, vps[0].width, vps[0].height) == (0, 0, 640, 360)
    assert (vps[3].x, vps[3].y, vps[3].width, vps[3].height) == (640, 360, 640, 360)
