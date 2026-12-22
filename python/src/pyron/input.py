"""Public keyboard, mouse, and input action-mapping API backed by `pyron-input`."""

from __future__ import annotations

from collections.abc import Sequence

from pyron.native.loader import NativeInput

_default_input = NativeInput()


def get_input_state() -> NativeInput:
    """Return the active native input state object."""
    return _default_input


def begin_input_frame() -> None:
    """Clear per-frame edge states (pressed/released/scroll)."""
    _default_input.begin_frame()


def is_key_down(key: int) -> bool:
    return bool(_default_input.is_key_down(key))


def is_key_pressed(key: int) -> bool:
    return bool(_default_input.is_key_pressed(key))


def is_key_released(key: int) -> bool:
    return bool(_default_input.is_key_released(key))


def is_mouse_button_down(button: int) -> bool:
    return bool(_default_input.is_mouse_button_down(button))


def is_mouse_button_pressed(button: int) -> bool:
    return bool(_default_input.is_mouse_button_pressed(button))


def is_mouse_button_released(button: int) -> bool:
    return bool(_default_input.is_mouse_button_released(button))


def get_mouse_position() -> tuple[float, float]:
    x, y = _default_input.mouse_position()
    return (float(x), float(y))


def get_mouse_wheel() -> tuple[float, float]:
    dx, dy = _default_input.scroll_delta()
    return (float(dx), float(dy))


def bind_action(action: str, keys: Sequence[int]) -> None:
    _default_input.bind_action(action, list(keys))


def is_action_down(action: str) -> bool:
    return bool(_default_input.is_action_down(action))


def is_action_pressed(action: str) -> bool:
    return bool(_default_input.is_action_pressed(action))
