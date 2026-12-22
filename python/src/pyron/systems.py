"""Advanced game systems: timers, 2D particles, and JSON scene serialization (Milestone J)."""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path


@dataclass(slots=True)
class Timer:
    """Repeating or one-shot countdown timer."""

    duration: float
    repeating: bool = False
    elapsed: float = 0.0
    fired_count: int = 0

    def update(self, dt: float) -> bool:
        if dt <= 0.0:
            return False
        if not self.repeating and self.fired_count > 0:
            return False
        self.elapsed += dt
        if self.elapsed >= self.duration:
            self.fired_count += 1
            if self.repeating:
                self.elapsed %= self.duration
            else:
                self.elapsed = self.duration
            return True
        return False


@dataclass(slots=True)
class Particle2D:
    x: float
    y: float
    vx: float
    vy: float
    life: float


@dataclass
class ParticleSystem2D:
    """Lightweight CPU particle pool for sparks, dust, and simple effects."""

    particles: list[Particle2D] = field(default_factory=list)

    def emit(self, x: float, y: float, vx: float, vy: float, life: float) -> None:
        self.particles.append(Particle2D(x=x, y=y, vx=vx, vy=vy, life=life))

    def update(self, dt: float) -> None:
        alive: list[Particle2D] = []
        for p in self.particles:
            p.life -= dt
            if p.life > 0.0:
                p.x += p.vx * dt
                p.y += p.vy * dt
                alive.append(p)
        self.particles = alive


def save_scene_json(path: str | Path, data: dict[str, object]) -> None:
    Path(path).write_text(json.dumps(data, indent=2), encoding="utf-8")


def load_scene_json(path: str | Path) -> dict[str, object]:
    return dict(json.loads(Path(path).read_text(encoding="utf-8")))
