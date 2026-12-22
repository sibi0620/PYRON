"""Raylib-style logging system for PYRON.

Example:
    import pyron

    pyron.set_trace_log_level(pyron.LOG_DEBUG)
    pyron.trace_log(pyron.LOG_INFO, "Window initialized")
    pyron.log_warning("Low memory:", 128, "MB")
"""

from __future__ import annotations

import os
import sys
import threading
import time
from collections.abc import Callable
from enum import IntEnum


class LogLevel(IntEnum):
    """Log severity levels matching raylib's ``TraceLogLevel``."""

    ALL = 0
    TRACE = 1
    DEBUG = 2
    INFO = 3
    WARNING = 4
    ERROR = 5
    FATAL = 6
    NONE = 7


LOG_ALL = LogLevel.ALL
LOG_TRACE = LogLevel.TRACE
LOG_DEBUG = LogLevel.DEBUG
LOG_INFO = LogLevel.INFO
LOG_WARNING = LogLevel.WARNING
LOG_ERROR = LogLevel.ERROR
LOG_FATAL = LogLevel.FATAL
LOG_NONE = LogLevel.NONE

_LEVEL_PREFIX: dict[int, str] = {
    LOG_TRACE: "TRACE: ",
    LOG_DEBUG: "DEBUG: ",
    LOG_INFO: "INFO: ",
    LOG_WARNING: "WARNING: ",
    LOG_ERROR: "ERROR: ",
    LOG_FATAL: "FATAL: ",
}

_LEVEL_COLORS: dict[int, str] = {
    LOG_TRACE: "\033[90m",  # bright black / gray
    LOG_DEBUG: "\033[36m",  # cyan
    LOG_INFO: "\033[32m",  # green
    LOG_WARNING: "\033[33m",  # yellow
    LOG_ERROR: "\033[31m",  # red
    LOG_FATAL: "\033[1;31m",  # bold red
}
_ANSI_RESET = "\033[0m"

LogCallback = Callable[[int, str], None]

_lock = threading.Lock()
_min_level: int = int(LOG_INFO)
_callback: LogCallback | None = None
_use_color: bool = sys.stderr.isatty() if hasattr(sys.stderr, "isatty") else False
_show_timestamps: bool = False


def set_trace_log_level(level: int) -> None:
    """Set the minimum log level emitted by :func:`trace_log` and native Rust lifecycle logs."""
    global _min_level
    with _lock:
        _min_level = int(level)
        os.environ["PYRON_LOG_LEVEL"] = str(_min_level)


def get_trace_log_level() -> int:
    """Return the current minimum log level."""
    with _lock:
        return _min_level


def set_trace_log_callback(callback: LogCallback | None) -> None:
    """Set a custom log callback ``(level, message) -> None`` or ``None`` to restore default."""
    global _callback
    with _lock:
        _callback = callback


def set_trace_log_color(enabled: bool) -> None:
    """Enable or disable ANSI color codes in default console output."""
    global _use_color
    with _lock:
        _use_color = bool(enabled)


def set_trace_log_timestamps(enabled: bool) -> None:
    """Enable or disable ``HH:MM:SS`` timestamps in default console output."""
    global _show_timestamps
    with _lock:
        _show_timestamps = bool(enabled)


def trace_log(level: int, *args: object, sep: str = " ") -> None:
    """Emit a formatted raylib-style log message if ``level`` passes the active threshold."""
    lvl = int(level)
    with _lock:
        if lvl < _min_level or _min_level >= LOG_NONE:
            return
        cb = _callback
        use_color = _use_color
        show_ts = _show_timestamps

    text = sep.join(str(a) for a in args)

    if cb is not None:
        cb(lvl, text)
        return

    prefix = _LEVEL_PREFIX.get(lvl, "")
    ts = f"[{time.strftime('%H:%M:%S')}] " if show_ts else ""
    stream = sys.stderr if lvl >= LOG_WARNING else sys.stdout

    if use_color and lvl in _LEVEL_COLORS:
        color = _LEVEL_COLORS[lvl]
        line = f"{ts}{color}{prefix}{_ANSI_RESET}{text}"
    else:
        line = f"{ts}{prefix}{text}"

    stream.write(f"{line}\n")
    stream.flush()


def log_trace(*args: object, sep: str = " ") -> None:
    """Shortcut for ``trace_log(LOG_TRACE, *args)``."""
    trace_log(LOG_TRACE, *args, sep=sep)


def log_debug(*args: object, sep: str = " ") -> None:
    """Shortcut for ``trace_log(LOG_DEBUG, *args)``."""
    trace_log(LOG_DEBUG, *args, sep=sep)


def log_info(*args: object, sep: str = " ") -> None:
    """Shortcut for ``trace_log(LOG_INFO, *args)``."""
    trace_log(LOG_INFO, *args, sep=sep)


def log_warning(*args: object, sep: str = " ") -> None:
    """Shortcut for ``trace_log(LOG_WARNING, *args)``."""
    trace_log(LOG_WARNING, *args, sep=sep)


def log_error(*args: object, sep: str = " ") -> None:
    """Shortcut for ``trace_log(LOG_ERROR, *args)``."""
    trace_log(LOG_ERROR, *args, sep=sep)


def log_fatal(*args: object, sep: str = " ") -> None:
    """Shortcut for ``trace_log(LOG_FATAL, *args)``."""
    trace_log(LOG_FATAL, *args, sep=sep)


__all__ = [
    "LOG_ALL",
    "LOG_DEBUG",
    "LOG_ERROR",
    "LOG_FATAL",
    "LOG_INFO",
    "LOG_NONE",
    "LOG_TRACE",
    "LOG_WARNING",
    "LogLevel",
    "get_trace_log_level",
    "log_debug",
    "log_error",
    "log_fatal",
    "log_info",
    "log_trace",
    "log_warning",
    "set_trace_log_callback",
    "set_trace_log_color",
    "set_trace_log_level",
    "set_trace_log_timestamps",
    "trace_log",
]
