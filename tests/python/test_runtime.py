"""Phase 3 tests for the core native engine runtime and `pyron.App`."""

import pytest

import pyron
from pyron.errors import EngineStateError, InvalidArgumentError


def test_app_runs_fixed_and_variable_timesteps_deterministically() -> None:
    app = pyron.App(title="PYRON Test", width=800, height=600, fixed_timestep=0.01)
    assert app.state == "created"
    assert app.title == "PYRON Test"
    assert (app.width, app.height) == (800, 600)

    fixed_calls = 0
    update_calls = 0
    draw_calls = 0

    @app.fixed_update
    def on_fixed(dt: float) -> None:
        nonlocal fixed_calls
        assert dt == pytest.approx(0.01)
        fixed_calls += 1

    @app.update
    def on_update(dt: float) -> None:
        nonlocal update_calls
        assert dt == pytest.approx(0.025)
        update_calls += 1

    @app.draw
    def on_draw() -> None:
        nonlocal draw_calls
        draw_calls += 1

    frames = app.run(max_frames=4, fixed_dt_override=0.025)
    assert frames == 4
    assert app.state == "stopped"
    assert app.frame_count == 4
    assert update_calls == 4
    assert draw_calls == 4
    # 4 * 0.025 = 0.100s at 0.01s fixed step => 10 fixed updates
    assert fixed_calls == 10
    assert app.elapsed_time == pytest.approx(0.1)


def test_app_close_from_callback_and_shutdown_cleans_resources() -> None:
    app = pyron.App("Close Test", 640, 480)
    handle = app.register_resource("hero_sprite")
    assert app.get_resource(handle) == "hero_sprite"

    @app.update
    def on_update(dt: float) -> None:
        if app.frame_count >= 3:
            app.close()

    frames = app.run(max_frames=100, fixed_dt_override=1.0 / 60.0)
    assert frames == 3

    app.shutdown()
    assert app.state == "shutdown"
    with pytest.raises(EngineStateError):
        app.register_resource("late_resource")


def test_app_rejects_invalid_config() -> None:
    with pytest.raises(InvalidArgumentError):
        pyron.App(title="", width=800, height=600)
    with pytest.raises(InvalidArgumentError):
        pyron.App(title="Bad", width=0, height=600)
    with pytest.raises(InvalidArgumentError):
        pyron.App(title="Bad", fixed_timestep=-1.0)
