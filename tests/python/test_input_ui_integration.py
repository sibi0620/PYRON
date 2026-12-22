"""Milestone I tests verifying UI input consumption blocks gameplay pointer events."""

from pyron.input_context import InputRouter, PointerEvent
from pyron.ui import UI


def test_ui_captures_pointer_and_blocks_gameplay() -> None:
    ui = UI()
    router = InputRouter(ui)

    router.begin_ui_frame(PointerEvent(x=40.0, y=24.0, down=True, pressed=True))
    with ui.panel(x=0.0, y=0.0, width=300.0, height=200.0):
        clicked = ui.button("Play")
    router.end_ui_frame()

    assert clicked is True
    assert router.ui_consumed_pointer is True
    assert router.allow_gameplay_pointer() is False

    # Clicking outside UI allows gameplay input through
    router.begin_ui_frame(PointerEvent(x=800.0, y=600.0, down=True, pressed=True))
    with ui.panel(x=0.0, y=0.0, width=300.0, height=200.0):
        ui.button("Play")
    router.end_ui_frame()

    assert router.ui_consumed_pointer is False
    assert router.allow_gameplay_pointer() is True
