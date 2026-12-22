"""Beginner-friendly 2-Player Ping Pong game rendered natively with PYRON (Vulkan GPU).

Run:
    uv run --no-sync python examples/games/ping_pong.py

Controls:
    Player 1 (Left)  : W / S
    Player 2 (Right) : Up / Down
    R                : Reset match
    Escape           : Quit
"""

import argparse
import random

import pyron
from pyron.systems import ParticleSystem2D

# Table and paddle sizes
SCREEN_WIDTH = 960
SCREEN_HEIGHT = 540
PADDLE_WIDTH = 14
PADDLE_HEIGHT = 96
PADDLE_SPEED = 420.0
BALL_SIZE = 16
WIN_SCORE = 7

BACKGROUND = (16, 20, 30, 255)
NET_COLOR = (46, 54, 78, 255)


def spawn_sparks(particles, x, y, direction_x):
    """Create a small burst of sparks when the ball hits a paddle."""
    for _ in range(10):
        particles.emit(
            x,
            y,
            random.uniform(50, 170) * direction_x,
            random.uniform(-140, 140),
            life=0.3,
        )


def reset_ball(direction_x):
    """Place the ball back in the center and launch it."""
    return [
        SCREEN_WIDTH / 2 - BALL_SIZE / 2,
        SCREEN_HEIGHT / 2 - BALL_SIZE / 2,
        340.0 * direction_x,
        random.uniform(-190.0, 190.0),
    ]


# 1. Read optional --frames argument.
parser = argparse.ArgumentParser(description="PYRON 2P Ping Pong")
parser.add_argument("--frames", type=int, default=None)
args = parser.parse_args()

# 2. Open the native Vulkan window at 60 FPS.
pyron.init_window(SCREEN_WIDTH, SCREEN_HEIGHT, f"PYRON {pyron.__version__} — Ping Pong")
pyron.set_target_fps(60)

# 3. Create two local players using PYRON's LocalSession.
session = pyron.LocalSession(max_players=2)
player1 = session.add_player("P1", controller="keyboard_wasd", position=(36.0, 222.0))
player2 = session.add_player(
    "P2", controller="keyboard_arrows", position=(SCREEN_WIDTH - 50.0, 222.0)
)
player1.bind("up", pyron.KEY_W)
player1.bind("down", pyron.KEY_S)
player2.bind("up", pyron.KEY_UP)
player2.bind("down", pyron.KEY_DOWN)

particles = ParticleSystem2D()
score_p1 = 0
score_p2 = 0
winner = None
ball = reset_ball(1)
frame_count = 0

# 4. Main game loop.
while not pyron.window_should_close():
    if pyron.key_down("escape"):
        break
    if args.frames is not None and frame_count >= args.frames:
        break

    if pyron.key_pressed("r"):
        score_p1 = 0
        score_p2 = 0
        winner = None
        player1.position[1] = SCREEN_HEIGHT / 2 - PADDLE_HEIGHT / 2
        player2.position[1] = SCREEN_HEIGHT / 2 - PADDLE_HEIGHT / 2
        particles.particles.clear()
        ball = reset_ball(random.choice([-1, 1]))

    dt = pyron.get_frame_time()
    particles.update(dt)

    # Update player inputs.
    player1.input.set_key(pyron.KEY_W, pyron.key_down("w"))
    player1.input.set_key(pyron.KEY_S, pyron.key_down("s"))
    player2.input.set_key(pyron.KEY_UP, pyron.key_down("up"))
    player2.input.set_key(pyron.KEY_DOWN, pyron.key_down("down"))

    if winner is None:
        # Move both paddles and keep them inside the screen.
        for player in session.players:
            move_y = (1.0 if player.input.is_action_down("down") else 0.0) - (
                1.0 if player.input.is_action_down("up") else 0.0
            )
            player.position[1] = max(
                0.0, min(SCREEN_HEIGHT - PADDLE_HEIGHT, player.position[1] + move_y * PADDLE_SPEED * dt)
            )

        # Move ball and bounce off top/bottom walls.
        ball[0] += ball[2] * dt
        ball[1] += ball[3] * dt
        if ball[1] <= 0.0:
            ball[1] = 0.0
            ball[3] = abs(ball[3])
        elif ball[1] + BALL_SIZE >= SCREEN_HEIGHT:
            ball[1] = SCREEN_HEIGHT - BALL_SIZE
            ball[3] = -abs(ball[3])

        # Bounce ball off paddles using fast AABB collision checks.
        ball_box = (ball[0], ball[1], BALL_SIZE, BALL_SIZE)
        p1_box = (player1.position[0], player1.position[1], PADDLE_WIDTH, PADDLE_HEIGHT)
        p2_box = (player2.position[0], player2.position[1], PADDLE_WIDTH, PADDLE_HEIGHT)

        if ball[2] < 0 and pyron.aabb2d_intersects(ball_box, p1_box):
            ball[0] = p1_box[0] + PADDLE_WIDTH
            offset = ((ball[1] + BALL_SIZE / 2) - (p1_box[1] + PADDLE_HEIGHT / 2)) / (PADDLE_HEIGHT / 2)
            ball[2] = min(680.0, abs(ball[2]) * 1.06)
            ball[3] = offset * 320.0
            spawn_sparks(particles, ball[0], ball[1] + BALL_SIZE / 2, 1)
        elif ball[2] > 0 and pyron.aabb2d_intersects(ball_box, p2_box):
            ball[0] = p2_box[0] - BALL_SIZE
            offset = ((ball[1] + BALL_SIZE / 2) - (p2_box[1] + PADDLE_HEIGHT / 2)) / (PADDLE_HEIGHT / 2)
            ball[2] = -min(680.0, abs(ball[2]) * 1.06)
            ball[3] = offset * 320.0
            spawn_sparks(particles, ball[0] + BALL_SIZE, ball[1] + BALL_SIZE / 2, -1)

        # Check if someone scored.
        if ball[0] < -BALL_SIZE:
            score_p2 += 1
            winner = "P2 WINS" if score_p2 >= WIN_SCORE else None
            ball = reset_ball(1)
        elif ball[0] > SCREEN_WIDTH:
            score_p1 += 1
            winner = "P1 WINS" if score_p1 >= WIN_SCORE else None
            ball = reset_ball(-1)

    # 5. Draw the table, paddles, ball, particles, and scores.
    pyron.begin_frame()
    pyron.clear_screen(BACKGROUND)

    for y in range(12, SCREEN_HEIGHT, 28):
        pyron.fill_rect(SCREEN_WIDTH / 2 - 2, y, 4, 14, NET_COLOR)

    pyron.fill_rect(player1.position[0], player1.position[1], PADDLE_WIDTH, PADDLE_HEIGHT, pyron.CYAN)
    pyron.fill_rect(player2.position[0], player2.position[1], PADDLE_WIDTH, PADDLE_HEIGHT, pyron.ORANGE)
    pyron.fill_rect(ball[0], ball[1], BALL_SIZE, BALL_SIZE, pyron.WHITE)

    for spark in particles.particles:
        pyron.fill_rect(spark.x - 2.5, spark.y - 2.5, 5, 5, pyron.YELLOW)

    for i in range(score_p1):
        pyron.fill_rect(SCREEN_WIDTH / 2 - 36 - i * 18, 18, 12, 12, pyron.CYAN)
    for i in range(score_p2):
        pyron.fill_rect(SCREEN_WIDTH / 2 + 24 + i * 18, 18, 12, 12, pyron.ORANGE)

    score_text = f"{score_p1}   {score_p2}"
    sw = pyron.measure_text(score_text, 4)
    pyron.write_text(score_text, (SCREEN_WIDTH - sw) / 2, 42, 4, pyron.WHITE)

    if winner:
        label = f"{winner} - PRESS R"
        lw = pyron.measure_text(label, 4)
        pyron.write_text(label, (SCREEN_WIDTH - lw) / 2, SCREEN_HEIGHT / 2 - 14, 4, pyron.YELLOW)

    pyron.end_frame()
    frame_count += 1

# 6. Shut down cleanly.
pyron.close_window()
