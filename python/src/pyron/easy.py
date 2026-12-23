"""High-level beginner helpers for clickable UI buttons and simple 3D scenes."""

from __future__ import annotations

from collections.abc import Callable
from typing import Any

from pyron import colors
from pyron.native import loader


def button(
    label: str,
    x: float,
    y: float,
    w: float,
    h: float,
    *,
    font_size: float = 4.0,
    color: tuple[int, int, int, int] = colors.ROYAL_BLUE,
    hover_color: tuple[int, int, int, int] = colors.SKY_BLUE,
    pressed_color: tuple[int, int, int, int] = colors.EMERALD,
    border_color: tuple[int, int, int, int] = colors.LIGHT_BLUE,
    text_color: tuple[int, int, int, int] = colors.WHITE,
    hotkey: str | None = None,
) -> bool:
    """Draw a real mouse-clickable button and return True on click (or hotkey press)."""
    mx, my = loader.mouse_pos()
    hovered = x <= mx <= x + w and y <= my <= y + h
    is_down = hovered and loader.mouse_down("left")
    clicked = hovered and loader.mouse_pressed("left")
    if hotkey and loader.key_pressed(hotkey):
        clicked = True
        is_down = True
    elif hotkey and loader.key_down(hotkey):
        is_down = True

    dy = 3.0 if is_down else 0.0
    fill = pressed_color if is_down else (hover_color if hovered else color)

    loader.fill_rect(x - 3.0, y + dy - 3.0, w + 6.0, h + 6.0, border_color)
    loader.fill_rect(x, y + dy, w, h, fill)

    tw = loader.measure_text(label, font_size)
    tx = x + (w - tw) / 2.0
    ty = y + dy + (h - 7.0 * font_size) / 2.0
    loader.write_text(label, tx, ty, font_size, text_color)
    return clicked


class Simple3D:
    """Beginner-friendly 3D scene builder wrapping ``pyron.run_vulkan_3d``."""

    def __init__(
        self,
        title: str = "PYRON 3D",
        width: int = 1280,
        height: int = 720,
        background: tuple[int, int, int, int] = colors.MIDNIGHT,
    ) -> None:
        self.title = title
        self.width = width
        self.height = height
        self.background = colors.color_float(background)
        self.camera_pos: tuple[float, float, float] = (8.0, 5.0, 8.0)
        self.camera_target: tuple[float, float, float] = (0.0, 0.0, 0.0)
        self._cubes: list[tuple[float, ...]] = []

    def clear_cubes(self) -> None:
        self._cubes.clear()

    def set_camera(
        self,
        pos: tuple[float, float, float],
        target: tuple[float, float, float] = (0.0, 0.0, 0.0),
    ) -> None:
        self.camera_pos = pos
        self.camera_target = target

    def cube(
        self,
        pos: tuple[float, float, float],
        size: tuple[float, float, float] = (1.0, 1.0, 1.0),
        color: tuple[int, int, int, int] = colors.RED,
        rotation: tuple[float, float, float] = (0.0, 0.0, 0.0),
    ) -> None:
        c = colors.color_float(color)
        self._cubes.append((*pos, *size, *rotation, *c))

    def run(
        self,
        on_update: Callable[[float, list[str]], bool | None] | None = None,
        *,
        max_frames: int | None = None,
    ) -> dict[str, Any]:
        def _frame(dt: float, _w: int, _h: int, keys: list[str]) -> Any:
            if "escape" in keys:
                return (self.background, self.camera_pos, self.camera_target, [], None, True)
            should_quit = False
            if on_update is not None:
                res = on_update(dt, keys)
                should_quit = bool(res) if res is not None else False
            return (
                self.background,
                self.camera_pos,
                self.camera_target,
                self._cubes,
                None,
                should_quit,
            )

        return loader.run_vulkan_3d(
            _frame,
            title=self.title,
            width=self.width,
            height=self.height,
            max_frames=max_frames,
        )


__all__ = ["Simple3D", "button"]
