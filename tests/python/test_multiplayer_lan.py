"""Milestone 2 loopback tests for `pyron.multiplayer.LanHost` and `LanClient`."""

import time

from pyron.multiplayer import LanClient, LanHost


def test_lan_loopback_discovery_join_state_and_ping() -> None:
    host = LanHost("127.0.0.1:0", session_name="PYRON Python LAN", max_players=2)
    addr = f"127.0.0.1:{host.port}"
    client = LanClient()

    client.send_discovery(addr)
    time.sleep(0.02)
    host.poll()
    time.sleep(0.02)
    disc = client.poll()
    assert any(m["type"] == "discovery_response" and m["port"] == host.port for m in disc)

    client.send_join(addr, "Player 2")
    time.sleep(0.02)
    host.poll()
    time.sleep(0.02)
    accepted = [m for m in client.poll() if m["type"] == "join_accept"]
    assert len(accepted) == 1
    assert host.player_count == 1

    pid = int(accepted[0]["player_id"])
    client.send_state(addr, pid, 42.0, -7.5)
    time.sleep(0.02)
    states = [m for m in host.poll() if m["type"] == "player_state"]
    assert len(states) == 1
    assert states[0]["x"] == 42.0
    assert states[0]["y"] == -7.5

    client.send_ping(addr, 987654)
    time.sleep(0.02)
    host.poll()
    time.sleep(0.02)
    pongs = [m for m in client.poll() if m["type"] == "pong"]
    assert any(m["nonce"] == 987654 for m in pongs)
    assert host.stats()["packets_received"] >= 4
