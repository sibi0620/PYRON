"""Milestone 3 tests for Lobby, SnapshotInterpolator, and UTF-8 Localization (incl. Tamil)."""

import pytest

from pyron.localization import Localization
from pyron.multiplayer.lobby import Lobby
from pyron.multiplayer.replication import NetworkStats, SnapshotInterpolator


def test_lobby_ready_chat_and_start() -> None:
    lobby = Lobby(name="Co-op", max_players=2)
    assert lobby.join(1, "Alice") is True
    assert lobby.join(2, "Bob") is True
    assert lobby.join(3, "Overflow") is False
    assert lobby.start_match() is False

    lobby.set_ready(1, True)
    assert lobby.all_ready() is False
    lobby.set_ready(2, True)
    assert lobby.all_ready() is True

    msg = lobby.send_chat(1, "Ready!")
    assert msg is not None and msg.sender_name == "Alice"
    assert lobby.start_match() is True


def test_snapshot_interpolator_and_stats() -> None:
    interp = SnapshotInterpolator()
    interp.push(0.0, 0.0, 0.0)
    interp.push(1.0, 10.0, 20.0)
    mid = interp.sample(0.5)
    assert mid == pytest.approx((5.0, 10.0))
    assert interp.sample(-1.0) == (0.0, 0.0)
    assert interp.sample(2.0) == (10.0, 20.0)

    stats = NetworkStats(ping_ms=18.5, connected_players=2)
    assert stats.ping_ms == 18.5


def test_localization_supports_tamil_unicode_and_fallback() -> None:
    loc = Localization("en")
    loc.register("en", {"welcome": "Welcome, {name}", "only_en": "English only"})
    loc.register("ta", {"welcome": "வணக்கம், {name}"})

    loc.set_locale("ta")
    assert loc.tr("welcome", name="PYRON") == "வணக்கம், PYRON"
    assert loc.tr("only_en") == "English only"
    assert loc.tr("missing_key") == "missing_key"
