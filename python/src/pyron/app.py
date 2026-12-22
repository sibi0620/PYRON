"""High-level PYRON application interface backed by the native Rust core runtime.

Note: Window creation attaches in Phase 4 (`winit`) and Vulkan rendering attaches in Phase 5.
In Phase 3, `App` executes the real native lifecycle, fixed/variable timestep loop, event queue,
and resource registry reliably in headless mode.
"""

from __future__ import annotations

from collections.abc import Callable
from typing import Any

from pyron.native.loader import NativeEngine, ResourceHandle

UpdateCallback = Callable[[float], Any]
DrawCallback = Callable[[], Any]
EventCallback = Callable[[tuple[str, int | None, int | None, str | None]], Any]


class App:
    """Main PYRON application controller."""

    def __init__(
        self,
        title: str = "PYRON",
        width: int = 1280,
        height: int = 720,
        *,
        vsync: bool = True,
        fixed_timestep: float = 1.0 / 60.0,
        max_delta_time: float = 0.25,
        target_fps: int | None = None,
    ) -> None:
        self._engine = NativeEngine(
            title=title,
            width=width,
            height=height,
            vsync=vsync,
            fixed_timestep=fixed_timestep,
            max_delta_time=max_delta_time,
            target_fps=target_fps,
        )
        self._on_update: UpdateCallback | None = None
        self._on_fixed_update: UpdateCallback | None = None
        self._on_draw: DrawCallback | None = None
        self._on_event: EventCallback | None = None

    @property
    def title(self) -> str:
        return str(self._engine.title)

    @property
    def width(self) -> int:
        return int(self._engine.width)

    @property
    def height(self) -> int:
        return int(self._engine.height)

    @property
    def vsync(self) -> bool:
        return bool(self._engine.vsync)

    @property
    def state(self) -> str:
        return str(self._engine.state)

    @property
    def frame_count(self) -> int:
        return int(self._engine.frame_count)

    @property
    def elapsed_time(self) -> float:
        return float(self._engine.elapsed_time)

    @property
    def delta_time(self) -> float:
        return float(self._engine.delta_time)

    @property
    def fps(self) -> float:
        return float(self._engine.fps)

    def update(self, fn: UpdateCallback) -> UpdateCallback:
        """Register the variable-timestep update callback `fn(dt)`."""
        self._on_update = fn
        return fn

    def fixed_update(self, fn: UpdateCallback) -> UpdateCallback:
        """Register the fixed-timestep update callback `fn(fixed_dt)`."""
        self._on_fixed_update = fn
        return fn

    def draw(self, fn: DrawCallback) -> DrawCallback:
        """Register the per-frame draw callback `fn()`."""
        self._on_draw = fn
        return fn

    def on_event(self, fn: EventCallback) -> EventCallback:
        """Register a callback invoked for each drained native engine event."""
        self._on_event = fn
        return fn

    def close(self) -> None:
        """Request the running loop to stop cleanly."""
        self._engine.request_close()

    def register_resource(self, label: str) -> ResourceHandle:
        """Register a named opaque resource handle owned by this app's native runtime."""
        return self._engine.register_resource(label)

    def get_resource(self, handle: ResourceHandle) -> str:
        """Look up a registered resource label by its opaque handle."""
        return str(self._engine.get_resource(handle))

    def run(
        self,
        *,
        max_frames: int | None = None,
        fixed_dt_override: float | None = None,
    ) -> int:
        """Run the native-backed application loop until closed or `max_frames` is reached.

        Returns the total number of frames executed during this run.
        """
        self._engine.start()
        frames_run = 0
        try:
            while not self._engine.should_close:
                if max_frames is not None and frames_run >= max_frames:
                    break

                events = self._engine.drain_events()
                if self._on_event is not None:
                    for ev in events:
                        self._on_event(ev)
                if self._engine.should_close:
                    break

                if fixed_dt_override is not None:
                    step = self._engine.tick_with_dt(fixed_dt_override)
                else:
                    step = self._engine.tick()

                if self._on_fixed_update is not None:
                    for _ in range(step.fixed_steps):
                        self._on_fixed_update(step.fixed_dt)

                if self._on_update is not None:
                    self._on_update(step.delta_time)

                if self._on_draw is not None:
                    self._on_draw()

                frames_run += 1
        finally:
            if self._engine.state == "running":
                self._engine.stop()

        return frames_run

    def shutdown(self) -> None:
        """Idempotently shut down the native runtime and release managed resources."""
        self._engine.shutdown()
