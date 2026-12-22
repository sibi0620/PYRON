"""Headless dedicated server example running `LanHost` without a graphics window."""

from __future__ import annotations

import argparse
import time

from pyron.multiplayer import LanHost


def main() -> None:
    parser = argparse.ArgumentParser(description="PYRON headless dedicated LAN server")
    parser.add_argument("--addr", default="127.0.0.1:0", help="Bind address (ip:port)")
    parser.add_argument("--name", default="PYRON Dedicated", help="Session name")
    parser.add_argument("--max-players", type=int, default=8)
    parser.add_argument("--ticks", type=int, default=None, help="Optional tick limit to exit after")
    args = parser.parse_args()

    host = LanHost(args.addr, session_name=args.name, max_players=args.max_players)
    print(f"Dedicated server listening on port {host.port} (max_players={args.max_players})")

    tick = 0
    try:
        while args.ticks is None or tick < args.ticks:
            events = host.poll()
            for ev in events:
                print(f"[tick {tick}] event:", ev)
            tick += 1
            time.sleep(1.0 / 60.0)
    except KeyboardInterrupt:
        pass

    print("Server stopped. Stats:", host.stats())


if __name__ == "__main__":
    main()
