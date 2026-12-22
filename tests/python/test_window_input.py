"""Phase 4 tests for `pyron.Window` and the native input API."""

import pytest

import pyron
from pyron.errors import InvalidArgumentError


def test_window_state_and_hidpi() -> None:
    win = pyron.Window("Demo", 1280, 720, scale_factor=1.5)
    assert win.is_open
    assert win.title == "Demo"
    assert win.size == (1280, 720)
    assert win.physical_size == (1920, 1080)

    win.resize(800, 600)
    assert win.size == (800, 600)
    win.fullscreen = True
    assert win.fullscreen is True
    win.vsync = False
    assert win.vsync is False
    win.set_position(50, 75)
    assert win.position == (50, 75)

    with pytest.raises(InvalidArgumentError):
        win.resize(0, 600)
    with pytest.raises(InvalidArgumentError):
        win.scale_factor = 0.0

    win.close()
    assert not win.is_open


def test_keyboard_mouse_and_action_mapping() -> None:
    inp = pyron.get_input_state()
    inp.clear()
    pyron.bind_action("jump", [pyron.KEY_SPACE])

    inp.set_key(pyron.KEY_SPACE, True)
    assert pyron.is_key_down(pyron.KEY_SPACE)
    assert pyron.is_key_pressed(pyron.KEY_SPACE)
    assert pyron.is_action_pressed("jump")

    pyron.begin_input_frame()
    assert pyron.is_key_down(pyron.KEY_SPACE)
    assert not pyron.is_key_pressed(pyron.KEY_SPACE)
    assert pyron.is_action_down("jump")

    inp.set_key(pyron.KEY_SPACE, False)
    assert not pyron.is_key_down(pyron.KEY_SPACE)
    assert pyron.is_key_released(pyron.KEY_SPACE)

    inp.set_mouse_position(400.0, 250.0)
    assert pyron.get_mouse_position() == (400.0, 250.0)
    inp.set_mouse_button(pyron.MOUSE_LEFT, True)
    assert pyron.is_mouse_button_down(pyron.MOUSE_LEFT)
    assert pyron.is_mouse_button_pressed(pyron.MOUSE_LEFT)

    inp.add_scroll(0.0, 2.0)
    assert pyron.get_mouse_wheel() == (0.0, 2.0)

    pyron.begin_input_frame()
    assert pyron.get_mouse_wheel() == (0.0, 0.0)
    inp.clear()
