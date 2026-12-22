"""Window state wrapper backed by the native `pyron-window` crate."""

from __future__ import annotations

from pyron.native.loader import NativeWindow


class Window:
    """Platform-independent window configuration and state controller."""

    def __init__(
        self,
        title: str = "PYRON",
        width: int = 1280,
        height: int = 720,
        *,
        fullscreen: bool = False,
        resizable: bool = True,
        vsync: bool = True,
        scale_factor: float = 1.0,
    ) -> None:
        self._native = NativeWindow(
            title=title,
            width=width,
            height=height,
            fullscreen=fullscreen,
            resizable=resizable,
            vsync=vsync,
            scale_factor=scale_factor,
        )

    @property
    def title(self) -> str:
        return str(self._native.title)

    @title.setter
    def title(self, value: str) -> None:
        self._native.set_title(value)

    @property
    def size(self) -> tuple[int, int]:
        return tuple(self._native.size())  # type: ignore[return-value]

    @property
    def physical_size(self) -> tuple[int, int]:
        return tuple(self._native.physical_size())  # type: ignore[return-value]

    def resize(self, width: int, height: int) -> None:
        self._native.resize(width, height)

    @property
    def fullscreen(self) -> bool:
        return bool(self._native.fullscreen)

    @fullscreen.setter
    def fullscreen(self, value: bool) -> None:
        self._native.set_fullscreen(value)

    @property
    def vsync(self) -> bool:
        return bool(self._native.vsync)

    @vsync.setter
    def vsync(self, value: bool) -> None:
        self._native.set_vsync(value)

    @property
    def scale_factor(self) -> float:
        return float(self._native.scale_factor)

    @scale_factor.setter
    def scale_factor(self, value: float) -> None:
        self._native.set_scale_factor(value)

    @property
    def position(self) -> tuple[int, int] | None:
        pos = self._native.position()
        return None if pos is None else (int(pos[0]), int(pos[1]))

    def set_position(self, x: int, y: int) -> None:
        self._native.set_position(x, y)

    @property
    def is_open(self) -> bool:
        return bool(self._native.is_open)

    def close(self) -> None:
        self._native.close()
