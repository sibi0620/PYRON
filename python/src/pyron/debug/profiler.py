"""Lightweight CPU section profiler using `time.perf_counter()`."""

from __future__ import annotations

import time
from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass


@dataclass(slots=True)
class ProfileEntry:
    """Accumulated timing metrics for a named section."""

    calls: int = 0
    total_ms: float = 0.0
    min_ms: float = float("inf")
    max_ms: float = 0.0

    @property
    def avg_ms(self) -> float:
        return self.total_ms / self.calls if self.calls > 0 else 0.0


class Profiler:
    """Records elapsed wall-clock milliseconds for named code sections."""

    def __init__(self) -> None:
        self._entries: dict[str, ProfileEntry] = {}

    @contextmanager
    def scope(self, name: str) -> Iterator[None]:
        start = time.perf_counter()
        try:
            yield
        finally:
            elapsed_ms = (time.perf_counter() - start) * 1000.0
            entry = self._entries.get(name)
            if entry is None:
                entry = ProfileEntry()
                self._entries[name] = entry
            entry.calls += 1
            entry.total_ms += elapsed_ms
            if elapsed_ms < entry.min_ms:
                entry.min_ms = elapsed_ms
            if elapsed_ms > entry.max_ms:
                entry.max_ms = elapsed_ms

    def get(self, name: str) -> ProfileEntry | None:
        return self._entries.get(name)

    def summary(self) -> dict[str, dict[str, float | int]]:
        return {
            name: {
                "calls": entry.calls,
                "total_ms": entry.total_ms,
                "avg_ms": entry.avg_ms,
                "min_ms": 0.0 if entry.calls == 0 else entry.min_ms,
                "max_ms": entry.max_ms,
            }
            for name, entry in self._entries.items()
        }

    def reset(self) -> None:
        self._entries.clear()
