"""Input routing with UI priority so UI clicks do not leak into gameplay (Milestone I)."""

from __future__ import annotations

from dataclasses import dataclass

from pyron.ui import UI


@dataclass(slots=True)
class PointerEvent:
    x: float
    y: float
    down: bool = False
    pressed: bool = False
    scroll_y: float = 0.0


class InputRouter:
    """Routes pointer input to `UI` first and reports whether gameplay should consume it."""

    def __init__(self, ui: UI) -> None:
        self.ui = ui
        self.ui_consumed_pointer: bool = False

    def begin_ui_frame(self, pointer: PointerEvent) -> None:
        self.ui.begin(
            mouse_x=pointer.x,
            mouse_y=pointer.y,
            mouse_down=pointer.down,
            mouse_pressed=pointer.pressed,
            scroll_y=pointer.scroll_y,
        )

    def end_ui_frame(self) -> int:
        cmd_count = self.ui.end()
        self.ui_consumed_pointer = self.ui.want_capture_mouse
        return cmd_count

    def allow_gameplay_pointer(self) -> bool:
        """Return True only if the UI did not capture the pointer this frame."""
        return not self.ui_consumed_pointer
