"""Local offline multiplayer session manager with split-screen and shared-camera helpers."""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

from pyron.errors import InvalidArgumentError
from pyron.multiplayer.player import Player

PlayerCallback = Callable[[Player], None]


@dataclass(slots=True, frozen=True)
class Viewport:
    """Pixel viewport rectangle for a player's split-screen camera."""

    player_id: int
    x: int
    y: int
    width: int
    height: int


class LocalSession:
    """Manages up to `max_players` local offline players with zero network dependency."""

    def __init__(self, max_players: int = 4) -> None:
        if max_players < 1:
            raise InvalidArgumentError("max_players must be at least 1")
        self.max_players = max_players
        self._players: list[Player] = []
        self._next_id = 1
        self._on_join: list[PlayerCallback] = []
        self._on_leave: list[PlayerCallback] = []

    @property
    def players(self) -> list[Player]:
        return list(self._players)

    def on_player_join(self, fn: PlayerCallback) -> PlayerCallback:
        self._on_join.append(fn)
        return fn

    def on_player_leave(self, fn: PlayerCallback) -> PlayerCallback:
        self._on_leave.append(fn)
        return fn

    def add_player(
        self,
        name: str | None = None,
        *,
        controller: str | int = "keyboard",
        position: tuple[float, float] = (0.0, 0.0),
    ) -> Player:
        if len(self._players) >= self.max_players:
            raise InvalidArgumentError(f"session is full (max_players={self.max_players})")
        slot = len(self._players)
        player = Player(
            id=self._next_id,
            slot=slot,
            name=name or f"Player {slot + 1}",
            controller=controller,
            position=[position[0], position[1]],
        )
        self._next_id += 1
        self._players.append(player)
        for cb in self._on_join:
            cb(player)
        return player

    def remove_player(self, player_id: int) -> bool:
        for i, p in enumerate(self._players):
            if p.id == player_id:
                removed = self._players.pop(i)
                for cb in self._on_leave:
                    cb(removed)
                return True
        return False

    def split_screen_viewports(
        self,
        width: int,
        height: int,
        *,
        layout: str = "vertical",
    ) -> list[Viewport]:
        """Compute non-overlapping viewports for 1, 2, or 3–4 local players."""
        count = len(self._players)
        if count == 0:
            return []
        if count == 1:
            return [Viewport(self._players[0].id, 0, 0, width, height)]
        if count == 2:
            if layout == "horizontal":
                half_h = height // 2
                return [
                    Viewport(self._players[0].id, 0, 0, width, half_h),
                    Viewport(self._players[1].id, 0, half_h, width, height - half_h),
                ]
            half_w = width // 2
            return [
                Viewport(self._players[0].id, 0, 0, half_w, height),
                Viewport(self._players[1].id, half_w, 0, width - half_w, height),
            ]
        half_w = width // 2
        half_h = height // 2
        quads = [
            (0, 0, half_w, half_h),
            (half_w, 0, width - half_w, half_h),
            (0, half_h, half_w, height - half_h),
            (half_w, half_h, width - half_w, height - half_h),
        ]
        return [
            Viewport(p.id, *quads[i])
            for i, p in enumerate(self._players[:4])
        ]

    def shared_camera_target(self) -> tuple[float, float]:
        """Return the midpoint of all active local players for shared-screen cameras."""
        if not self._players:
            return (0.0, 0.0)
        sx = sum(p.position[0] for p in self._players)
        sy = sum(p.position[1] for p in self._players)
        n = len(self._players)
        return (sx / n, sy / n)
