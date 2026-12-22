"""Playable 2-Player Ping Pong rendered natively with PYRON (`winit` + Vulkan 1.3+).

ZERO tkinter or third-party GUI libraries — 100% native PYRON!

Controls:
    Player 1 (Left)  : W / S
    Player 2 (Right) : Up / Down
    R                : Reset match
    Escape           : Quit
"""

from __future__ import annotations

import argparse
import random

import pyron
from pyron.systems import ParticleSystem2D

WIDTH = 960
HEIGHT = 540
PADDLE_W = 14.0
PADDLE_H = 96.0
BALL_SIZE = 16.0
PADDLE_SPEED = 420.0
WIN_SCORE = 7


def _rgba(c: tuple[int, int, int, int]) -> tuple[float, float, float, float]:
    return (c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, c[3] / 255.0)


def _rect(
    x: float,
    y: float,
    w: float,
    h: float,
    color: tuple[float, float, float, float],
) -> tuple[float, float, float, float, float, float, float, float]:
    return (x, y, w, h, color[0], color[1], color[2], color[3])


def main() -> None:
    parser = argparse.ArgumentParser(description="PYRON native Vulkan 2P Ping Pong")
    parser.add_argument("--frames", type=int, default=None)
    args = parser.parse_args()

    bg = _rgba((16, 20, 30, 255))
    net_col = _rgba((46, 54, 78, 255))
    p1_col = _rgba(pyron.CYAN)
    p2_col = _rgba(pyron.ORANGE)
    ball_col = _rgba(pyron.WHITE)
    spark_col = _rgba(pyron.YELLOW)

    session = pyron.LocalSession(max_players=2)
    p1 = session.add_player("P1", controller="keyboard_wasd", position=(36.0, 222.0))
    p2 = session.add_player("P2", controller="keyboard_arrows", position=(WIDTH - 50.0, 222.0))
    p1.bind("up", pyron.KEY_W)
    p1.bind("down", pyron.KEY_S)
    p2.bind("up", pyron.KEY_UP)
    p2.bind("down", pyron.KEY_DOWN)

    particles = ParticleSystem2D()
    scores = [0, 0]
    ball = [WIDTH / 2 - BALL_SIZE / 2, HEIGHT / 2 - BALL_SIZE / 2, 340.0, 140.0]
    winner: str | None = None

    def serve(direction: int) -> None:
        ball[0] = WIDTH / 2 - BALL_SIZE / 2
        ball[1] = HEIGHT / 2 - BALL_SIZE / 2
        ball[2] = 340.0 * direction
        ball[3] = random.uniform(-190.0, 190.0)

    def spawn_sparks(x: float, y: float, dx_sign: int) -> None:
        for _ in range(10):
            particles.emit(
                x,
                y,
                random.uniform(50, 170) * dx_sign,
                random.uniform(-140, 140),
                life=0.3,
            )

    def on_frame(
        dt: float,
        _w: int,
        _h: int,
        keys: list[str],
    ) -> tuple[tuple[float, float, float, float], list[tuple[float, ...]], str | None, bool]:
        nonlocal winner
        ks = set(keys)
        if "escape" in ks:
            return (bg, [], None, True)
        if "r" in ks:
            scores[0] = 0
            scores[1] = 0
            winner = None
            p1.position[1] = HEIGHT / 2 - PADDLE_H / 2
            p2.position[1] = HEIGHT / 2 - PADDLE_H / 2
            particles.particles.clear()
            serve(random.choice([-1, 1]))

        p1.input.set_key(pyron.KEY_W, "w" in ks)
        p1.input.set_key(pyron.KEY_S, "s" in ks)
        p2.input.set_key(pyron.KEY_UP, "up" in ks)
        p2.input.set_key(pyron.KEY_DOWN, "down" in ks)

        particles.update(dt)
        if winner is None:
            for p in session.players:
                dy = (1.0 if p.input.is_action_down("down") else 0.0) - (
                    1.0 if p.input.is_action_down("up") else 0.0
                )
                p.position[1] = max(
                    0.0, min(HEIGHT - PADDLE_H, p.position[1] + dy * PADDLE_SPEED * dt)
                )

            ball[0] += ball[2] * dt
            ball[1] += ball[3] * dt
            if ball[1] <= 0.0:
                ball[1] = 0.0
                ball[3] = abs(ball[3])
            elif ball[1] + BALL_SIZE >= HEIGHT:
                ball[1] = HEIGHT - BALL_SIZE
                ball[3] = -abs(ball[3])

            ball_box = (ball[0], ball[1], BALL_SIZE, BALL_SIZE)
            p1_box = (p1.position[0], p1.position[1], PADDLE_W, PADDLE_H)
            p2_box = (p2.position[0], p2.position[1], PADDLE_W, PADDLE_H)

            if ball[2] < 0 and pyron.aabb2d_intersects(ball_box, p1_box):
                ball[0] = p1_box[0] + PADDLE_W
                rel = ((ball[1] + BALL_SIZE / 2) - (p1_box[1] + PADDLE_H / 2)) / (PADDLE_H / 2)
                ball[2] = min(680.0, abs(ball[2]) * 1.06)
                ball[3] = rel * 320.0
                spawn_sparks(ball[0], ball[1] + BALL_SIZE / 2, 1)
            elif ball[2] > 0 and pyron.aabb2d_intersects(ball_box, p2_box):
                ball[0] = p2_box[0] - BALL_SIZE
                rel = ((ball[1] + BALL_SIZE / 2) - (p2_box[1] + PADDLE_H / 2)) / (PADDLE_H / 2)
                ball[2] = -min(680.0, abs(ball[2]) * 1.06)
                ball[3] = rel * 320.0
                spawn_sparks(ball[0] + BALL_SIZE, ball[1] + BALL_SIZE / 2, -1)

            if ball[0] < -BALL_SIZE:
                scores[1] += 1
                if scores[1] >= WIN_SCORE:
                    winner = "P2 WINS"
                else:
                    serve(1)
            elif ball[0] > WIDTH:
                scores[0] += 1
                if scores[0] >= WIN_SCORE:
                    winner = "P1 WINS"
                else:
                    serve(-1)

        rects: list[tuple[float, ...]] = []
        for y in range(12, HEIGHT, 28):
            rects.append(_rect(WIDTH / 2 - 2.0, float(y), 4.0, 14.0, net_col))
        rects.append(_rect(p1.position[0], p1.position[1], PADDLE_W, PADDLE_H, p1_col))
        rects.append(_rect(p2.position[0], p2.position[1], PADDLE_W, PADDLE_H, p2_col))
        rects.append(_rect(ball[0], ball[1], BALL_SIZE, BALL_SIZE, ball_col))
        for p in particles.particles:
            rects.append(_rect(p.x - 2.5, p.y - 2.5, 5.0, 5.0, spark_col))

        # Score pips at top of screen
        for i in range(scores[0]):
            rects.append(_rect(WIDTH / 2 - 36.0 - i * 18.0, 18.0, 12.0, 12.0, p1_col))
        for i in range(scores[1]):
            rects.append(_rect(WIDTH / 2 + 24.0 + i * 18.0, 18.0, 12.0, 12.0, p2_col))

        status = f"{winner} (R to reset)" if winner else f"P1 {scores[0]} - {scores[1]} P2"
        title = f"PYRON {pyron.__version__} — Ping Pong (Vulkan) | {status}"
        return (bg, rects, title, False)

    summary = pyron.run_vulkan_2d(
        on_frame,
        title=f"PYRON {pyron.__version__} — Ping Pong (Vulkan)",
        width=WIDTH,
        height=HEIGHT,
        max_frames=args.frames,
    )
    print("Ping Pong exited:", summary)


if __name__ == "__main__":
    main()
