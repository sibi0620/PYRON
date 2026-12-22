"""Sprite frame animation and keyframe timeline wrappers backed by `pyron-animation`."""

from __future__ import annotations

from collections.abc import Sequence

from pyron.native.loader import NativeKeyframeTrack, NativeSpriteAnimation


class SpriteAnimation:
    """Frame-based 2D sprite animation player."""

    def __init__(self, frames: Sequence[int], *, fps: float = 12.0, looping: bool = True) -> None:
        self._native = NativeSpriteAnimation(list(frames), fps=fps, looping=looping)

    def update(self, dt: float) -> None:
        self._native.update(dt)

    @property
    def current_frame(self) -> int:
        return int(self._native.current_frame())

    @property
    def is_finished(self) -> bool:
        return bool(self._native.is_finished())

    def reset(self) -> None:
        self._native.reset()


class KeyframeTrack:
    """Scalar keyframe timeline with linear interpolation."""

    def __init__(self, keys: Sequence[tuple[float, float]]) -> None:
        self._native = NativeKeyframeTrack(list(keys))

    @property
    def duration(self) -> float:
        return float(self._native.duration)

    def sample(self, time: float) -> float:
        return float(self._native.sample(time))
