"""Tests for PYRON's raylib-style logging system."""

from __future__ import annotations

import pyron
from pyron import log


def test_trace_log_filtering_and_callback() -> None:
    prev_level = pyron.get_trace_log_level()
    captured: list[tuple[int, str]] = []
    try:
        pyron.set_trace_log_callback(lambda lvl, msg: captured.append((lvl, msg)))
        pyron.set_trace_log_level(pyron.LOG_WARNING)

        pyron.log_trace("hidden trace")
        pyron.log_debug("hidden debug")
        pyron.log_info("hidden info")
        pyron.log_warning("visible warning")
        pyron.log_error("visible", "error")
        pyron.trace_log(pyron.LOG_FATAL, "visible fatal")

        assert captured == [
            (pyron.LOG_WARNING, "visible warning"),
            (pyron.LOG_ERROR, "visible error"),
            (pyron.LOG_FATAL, "visible fatal"),
        ]

        captured.clear()
        pyron.set_trace_log_level(pyron.LOG_NONE)
        pyron.log_fatal("muted")
        assert captured == []
    finally:
        pyron.set_trace_log_callback(None)
        pyron.set_trace_log_level(prev_level)


def test_trace_log_console_format(capsys) -> None:  # type: ignore[no-untyped-def]
    prev_level = log.get_trace_log_level()
    try:
        log.set_trace_log_callback(None)
        log.set_trace_log_color(False)
        log.set_trace_log_timestamps(False)
        log.set_trace_log_level(log.LOG_ALL)

        log.log_info("engine ready")
        log.log_warning("careful")

        out, err = capsys.readouterr()
        assert out == "INFO: engine ready\n"
        assert err == "WARNING: careful\n"
    finally:
        log.set_trace_log_level(prev_level)
