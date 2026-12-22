"""Milestone C tests for `pyron.UI` immediate-mode widgets, themes, and input capture."""

import pytest

import pyron
from pyron.errors import InvalidArgumentError


def test_ui_panel_widgets_and_input_capture() -> None:
    ui = pyron.UI(theme="dark")
    assert ui.theme == "dark"

    ui.begin(mouse_x=30.0, mouse_y=55.0, mouse_down=True, mouse_pressed=True)
    with ui.panel(x=0.0, y=0.0, width=400.0, height=300.0):
        ui.label("Welcome to PYRON")
        clicked = ui.button("Start Game", width=160.0, height=32.0)
        fullscreen = ui.checkbox("Fullscreen", checked=False)
        volume = ui.slider("Volume", 0.5, min=0.0, max=1.0)
    cmd_count = ui.end()

    assert clicked is True
    assert fullscreen is False
    assert 0.0 <= volume <= 1.0
    assert ui.want_capture_mouse is True
    assert cmd_count >= 7

    ui.set_theme("light")
    assert ui.theme == "light"
    with pytest.raises(InvalidArgumentError):
        ui.set_theme("neon")
