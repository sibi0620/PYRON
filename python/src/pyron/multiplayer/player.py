"""Unified player identity and per-player native input wrapper."""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field

from pyron.native.loader import NativeInput


class PlayerInput:
    """Independent per-player input state backed by `pyron-input`."""

    def __init__(self) -> None:
        self._native = NativeInput()

    @property
    def native(self) -> NativeInput:
        return self._native

    def bind(self, action: str, keys: int | Sequence[int]) -> None:
        key_list = [keys] if isinstance(keys, int) else list(keys)
        self._native.bind_action(action, key_list)

    def set_key(self, key: int, is_down: bool) -> None:
        self._native.set_key(key, is_down)

    def begin_frame(self) -> None:
        self._native.begin_frame()

    def is_action_down(self, action: str) -> bool:
        return bool(self._native.is_action_down(action))

    def is_action_pressed(self, action: str) -> bool:
        return bool(self._native.is_action_pressed(action))

    def get_vector(self, left: str, right: str, up: str, down: str) -> tuple[float, float]:
        x = (1.0 if self.is_action_down(right) else 0.0) - (
            1.0 if self.is_action_down(left) else 0.0
        )
        y = (1.0 if self.is_action_down(down) else 0.0) - (
            1.0 if self.is_action_down(up) else 0.0
        )
        return (x, y)


@dataclass
class Player:
    """Represents a local player slot with independent input and position."""

    id: int
    slot: int
    name: str
    controller: str | int = "keyboard"
    position: list[float] = field(default_factory=lambda: [0.0, 0.0])
    input: PlayerInput = field(default_factory=PlayerInput)

    def bind(self, action: str, keys: int | Sequence[int]) -> None:
        self.input.bind(action, keys)

    def move(self, dx: float, dy: float, dt: float, speed: float = 200.0) -> None:
        self.position[0] += dx * speed * dt
        self.position[1] += dy * speed * dt
