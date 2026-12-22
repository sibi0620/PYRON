"""Simple headless LAN game server (no window needed).

Run:
    uv run --no-sync python examples/multiplayer/dedicated_server.py
"""

import argparse
import time

from pyron.multiplayer import LanHost

# 1. Read optional server settings.
parser = argparse.ArgumentParser(description="PYRON dedicated LAN server")
parser.add_argument("--addr", default="127.0.0.1:0", help="Bind address (ip:port)")
parser.add_argument("--name", default="PYRON Dedicated", help="Server name")
parser.add_argument("--max-players", type=int, default=8)
parser.add_argument("--ticks", type=int, default=None, help="Stop after N ticks")
args = parser.parse_args()

# 2. Start listening for LAN players.
host = LanHost(args.addr, session_name=args.name, max_players=args.max_players)
print(f"Server listening on port {host.port} (max players: {args.max_players})")

# 3. Poll network events 60 times per second until stopped (Ctrl+C).
tick = 0
try:
    while args.ticks is None or tick < args.ticks:
        for event in host.poll():
            print(f"[tick {tick}] event:", event)
        tick += 1
        time.sleep(1.0 / 60.0)
except KeyboardInterrupt:
    pass

print("Server stopped. Stats:", host.stats())
