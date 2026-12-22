"""Milestone 1 demo: offline local two-player session with independent inputs & viewports."""

import pyron


def main() -> None:
    session = pyron.LocalSession(max_players=2)

    @session.on_player_join
    def on_join(player: pyron.Player) -> None:
        print(f"Joined: {player.name} (id={player.id}, controller={player.controller})")

    p1 = session.add_player("Player 1", controller="keyboard", position=(100.0, 200.0))
    p2 = session.add_player("Player 2", controller=0, position=(500.0, 200.0))

    p1.bind("move_left", pyron.KEY_A)
    p1.bind("move_right", pyron.KEY_D)
    p1.bind("move_up", pyron.KEY_W)
    p1.bind("move_down", pyron.KEY_S)

    p2.bind("move_left", pyron.KEY_LEFT)
    p2.bind("move_right", pyron.KEY_RIGHT)
    p2.bind("move_up", pyron.KEY_UP)
    p2.bind("move_down", pyron.KEY_DOWN)

    # Simulate independent simultaneous inputs for both players
    p1.input.set_key(pyron.KEY_D, True)
    p2.input.set_key(pyron.KEY_LEFT, True)

    dt = 1.0 / 60.0
    for _ in range(30):
        for p in session.players:
            dx, dy = p.input.get_vector("move_left", "move_right", "move_up", "move_down")
            p.move(dx, dy, dt, speed=180.0)

    print("P1 position:", p1.position)
    print("P2 position:", p2.position)
    print("Shared camera target:", session.shared_camera_target())
    print("Split-screen viewports:", session.split_screen_viewports(1280, 720))


if __name__ == "__main__":
    main()
