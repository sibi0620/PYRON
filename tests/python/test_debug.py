"""Phase 14 tests for `pyron.debug` profiler, stats, and overlay formatting."""

from pyron.debug import FrameStats, Profiler, format_debug_overlay


def test_profiler_records_section_timings() -> None:
    prof = Profiler()
    for _ in range(3):
        with prof.scope("update"):
            _ = sum(range(1000))

    summary = prof.summary()
    assert "update" in summary
    assert summary["update"]["calls"] == 3
    assert summary["update"]["total_ms"] >= 0.0
    assert summary["update"]["max_ms"] >= summary["update"]["min_ms"]

    prof.reset()
    assert prof.summary() == {}


def test_debug_overlay_formatting() -> None:
    stats = FrameStats(
        frame_index=42,
        fps=60.0,
        frame_time_ms=16.67,
        draw_calls=12,
        vertices=3600,
        entities=25,
    )
    lines = format_debug_overlay(stats)
    assert any("FPS: 60.0" in line for line in lines)
    assert any("Draw calls: 12" in line for line in lines)
    assert any("Entities: 25" in line for line in lines)
