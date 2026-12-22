"""Snapshot interpolation and network diagnostic summary types."""

from __future__ import annotations

from dataclasses import dataclass, field


@dataclass(slots=True)
class NetworkStats:
    """High-level network telemetry compatible with developer overlays."""

    ping_ms: float = 0.0
    jitter_ms: float = 0.0
    packet_loss: float = 0.0
    upload_rate_bps: float = 0.0
    download_rate_bps: float = 0.0
    connected_players: int = 0
    replicated_entities: int = 0


@dataclass
class SnapshotInterpolator:
    """Smoothly interpolates timestamped 2D `(x, y)` entity snapshots."""

    max_history: int = 16
    _samples: list[tuple[float, float, float]] = field(default_factory=list)

    def push(self, timestamp: float, x: float, y: float) -> None:
        self._samples.append((timestamp, x, y))
        self._samples.sort(key=lambda s: s[0])
        if len(self._samples) > self.max_history:
            self._samples = self._samples[-self.max_history :]

    def sample(self, render_time: float) -> tuple[float, float] | None:
        if not self._samples:
            return None
        if render_time <= self._samples[0][0]:
            _, x, y = self._samples[0]
            return (x, y)
        for i in range(len(self._samples) - 1):
            t0, x0, y0 = self._samples[i]
            t1, x1, y1 = self._samples[i + 1]
            if render_time <= t1:
                span = max(t1 - t0, 1e-6)
                alpha = (render_time - t0) / span
                return (x0 + (x1 - x0) * alpha, y0 + (y1 - y0) * alpha)
        _, x, y = self._samples[-1]
        return (x, y)
