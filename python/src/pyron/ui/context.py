"""High-level immediate-mode UI wrapper backed by `pyron-ui`."""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager

from pyron.native.loader import NativeUiContext


class UI:
    """Immediate-mode UI matching PYRON's beginner-friendly panel/widget API."""

    def __init__(self, *, theme: str = "dark") -> None:
        self._ctx = NativeUiContext(theme=theme)

    def set_theme(self, theme: str) -> None:
        self._ctx.set_theme(theme)

    @property
    def theme(self) -> str:
        return str(self._ctx.theme_name)

    def begin(
        self,
        *,
        mouse_x: float = 0.0,
        mouse_y: float = 0.0,
        mouse_down: bool = False,
        mouse_pressed: bool = False,
        scroll_y: float = 0.0,
    ) -> None:
        self._ctx.begin(
            mouse_x=mouse_x,
            mouse_y=mouse_y,
            mouse_down=mouse_down,
            mouse_pressed=mouse_pressed,
            scroll_y=scroll_y,
        )

    def end(self) -> int:
        return int(self._ctx.end())

    @property
    def want_capture_mouse(self) -> bool:
        return bool(self._ctx.want_capture_mouse)

    @property
    def command_count(self) -> int:
        return int(self._ctx.command_count())

    @contextmanager
    def panel(
        self,
        *,
        x: float = 0.0,
        y: float = 0.0,
        width: float = 400.0,
        height: float = 300.0,
        horizontal: bool = False,
    ) -> Iterator[None]:
        self._ctx.push_panel(x=x, y=y, width=width, height=height, horizontal=horizontal)
        try:
            yield
        finally:
            self._ctx.pop_panel()

    def label(self, text: str) -> None:
        self._ctx.label(text)

    def button(self, label: str, *, width: float = 160.0, height: float = 32.0) -> bool:
        return bool(self._ctx.button(label, width=width, height=height))

    def checkbox(self, label: str, *, checked: bool = False) -> bool:
        return bool(self._ctx.checkbox(label, checked))

    def slider(
        self,
        label: str,
        value: float,
        *,
        min: float = 0.0,
        max: float = 1.0,
        width: float = 200.0,
    ) -> float:
        return float(self._ctx.slider(label, value, min=min, max=max, width=width))
