"""Python wrappers for PYRON's non-blocking UDP LAN host and client (`pyron-network`)."""

from __future__ import annotations

from typing import Any

from pyron.native.loader import NativeLanClient, NativeLanHost


class LanHost:
    """Non-blocking UDP LAN game host."""

    def __init__(
        self,
        addr: str = "0.0.0.0:7777",
        *,
        session_name: str = "PYRON LAN",
        max_players: int = 8,
    ) -> None:
        self._native = NativeLanHost(addr=addr, session_name=session_name, max_players=max_players)

    @property
    def port(self) -> int:
        return int(self._native.port)

    @property
    def player_count(self) -> int:
        return int(self._native.player_count)

    def poll(self) -> list[dict[str, Any]]:
        return list(self._native.poll())

    def stats(self) -> dict[str, int]:
        return dict(self._native.stats())


class LanClient:
    """Non-blocking UDP LAN client."""

    def __init__(self) -> None:
        self._native = NativeLanClient()

    def send_discovery(self, addr: str) -> None:
        self._native.send_discovery(addr)

    def send_join(self, addr: str, player_name: str) -> None:
        self._native.send_join(addr, player_name)

    def send_state(self, addr: str, player_id: int, x: float, y: float) -> None:
        self._native.send_state(addr, player_id, x, y)

    def send_ping(self, addr: str, nonce: int) -> None:
        self._native.send_ping(addr, nonce)

    def poll(self) -> list[dict[str, Any]]:
        return list(self._native.poll())
