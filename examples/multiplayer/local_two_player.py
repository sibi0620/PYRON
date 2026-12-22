"""Local two-player example with separate controls and split-screen viewports.

Run:
    uv run --no-sync python examples/multiplayer/local_two_player.py
"""

import pyron

# 1. Create an offline session that holds up to 2 players.
session = pyron.LocalSession(max_players=2)


@session.on_player_join
def on_join(player: pyron.Player) -> None:
    print(f"Joined: {player.name} (id={player.id}, controller={player.controller})")


# 2. Add Player 1 (WASD keys) and Player 2 (Arrow keys).
player1 = session.add_player("Player 1", controller="keyboard", position=(100.0, 200.0))
player2 = session.add_player("Player 2", controller=0, position=(500.0, 200.0))

player1.bind("move_left", pyron.KEY_A)
player1.bind("move_right", pyron.KEY_D)
player1.bind("move_up", pyron.KEY_W)
player1.bind("move_down", pyron.KEY_S)

player2.bind("move_left", pyron.KEY_LEFT)
player2.bind("move_right", pyron.KEY_RIGHT)
player2.bind("move_up", pyron.KEY_UP)
player2.bind("move_down", pyron.KEY_DOWN)

# 3. Simulate Player 1 moving right and Player 2 moving left for 30 frames.
player1.input.set_key(pyron.KEY_D, True)
player2.input.set_key(pyron.KEY_LEFT, True)

dt = 1.0 / 60.0
for _ in range(30):
    for player in session.players:
        dx, dy = player.input.get_vector("move_left", "move_right", "move_up", "move_down")
        player.move(dx, dy, dt, speed=180.0)

# 4. Show final positions, midpoint camera target, and split-screen rectangles.
print("Player 1 position:", player1.position)
print("Player 2 position:", player2.position)
print("Shared camera target:", session.shared_camera_target())
print("Split-screen viewports:", session.split_screen_viewports(1280, 720))
