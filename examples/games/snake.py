"""Playable Snake game rendered natively with PYRON (`winit` + Vulkan 1.3+).

ZERO tkinter or third-party GUI libraries — 100% native PYRON!

Controls:
    W/A/S/D or Arrow Keys : Move snake
    R                     : Restart after game over
    Escape                : Quit
"""

from __future__ import annotations

import argparse
import random

import pyron
from pyron.systems import ParticleSystem2D

GRID_W = 28
GRID_H = 20
CELL = 28
WIDTH = GRID_W * CELL
HEIGHT = GRID_H * CELL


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
    parser = argparse.ArgumentParser(description="PYRON native Vulkan Snake")
    parser.add_argument("--frames", type=int, default=None)
    args = parser.parse_args()

    bg = _rgba((18, 20, 28, 255))
    grid_col = _rgba((32, 36, 48, 255))
    head_col = _rgba(pyron.YELLOW)
    body_col = _rgba(pyron.GREEN)
    food_col = _rgba(pyron.RED)
    spark_col = _rgba(pyron.ORANGE)

    particles = ParticleSystem2D()
    high_score = 0
    step_timer = 0.0

    def spawn_food(snake: list[tuple[int, int]]) -> tuple[int, int]:
        occupied = set(snake)
        choices = [(x, y) for x in range(GRID_W) for y in range(GRID_H) if (x, y) not in occupied]
        return random.choice(choices) if choices else (0, 0)

    state: dict[str, object] = {}

    def reset() -> None:
        cx, cy = GRID_W // 2, GRID_H // 2
        snake = [(cx, cy), (cx - 1, cy), (cx - 2, cy)]
        state["snake"] = snake
        state["dir"] = (1, 0)
        state["next_dir"] = (1, 0)
        state["score"] = 0
        state["game_over"] = False
        state["food"] = spawn_food(snake)
        particles.particles.clear()

    reset()

    def on_frame(
        dt: float,
        _w: int,
        _h: int,
        keys: list[str],
    ) -> tuple[tuple[float, float, float, float], list[tuple[float, ...]], str | None, bool]:
        nonlocal high_score, step_timer
        key_set = set(keys)
        if "escape" in key_set:
            return (bg, [], None, True)
        if "r" in key_set:
            reset()

        cur_dir: tuple[int, int] = state["dir"]  # type: ignore[assignment]
        for k, d in [
            ("w", (0, -1)),
            ("up", (0, -1)),
            ("s", (0, 1)),
            ("down", (0, 1)),
            ("a", (-1, 0)),
            ("left", (-1, 0)),
            ("d", (1, 0)),
            ("right", (1, 0)),
        ]:
            if k in key_set and d != (-cur_dir[0], -cur_dir[1]):
                state["next_dir"] = d

        particles.update(dt)
        snake: list[tuple[int, int]] = state["snake"]  # type: ignore[assignment]
        score: int = state["score"]  # type: ignore[assignment]
        game_over: bool = state["game_over"]  # type: ignore[assignment]
        food: tuple[int, int] = state["food"]  # type: ignore[assignment]

        step_interval = max(0.055, 0.115 - (score // 20) * 0.005)
        step_timer += dt
        if not game_over and step_timer >= step_interval:
            step_timer = 0.0
            state["dir"] = state["next_dir"]
            dx, dy = state["dir"]  # type: ignore[misc]
            nx, ny = snake[0][0] + dx, snake[0][1] + dy
            if nx < 0 or nx >= GRID_W or ny < 0 or ny >= GRID_H or (nx, ny) in snake:
                state["game_over"] = True
                high_score = max(high_score, score)
            else:
                snake.insert(0, (nx, ny))
                if (nx, ny) == food:
                    score += 10
                    state["score"] = score
                    high_score = max(high_score, score)
                    fx, fy = nx * CELL + CELL * 0.5, ny * CELL + CELL * 0.5
                    for _ in range(14):
                        particles.emit(
                            fx,
                            fy,
                            random.uniform(-110, 110),
                            random.uniform(-110, 110),
                            life=0.4,
                        )
                    state["food"] = spawn_food(snake)
                else:
                    snake.pop()

        food = state["food"]  # type: ignore[assignment]
        rects: list[tuple[float, ...]] = []
        for gx in range(0, WIDTH, CELL):
            rects.append(_rect(float(gx), 0.0, 1.0, float(HEIGHT), grid_col))
        for gy in range(0, HEIGHT, CELL):
            rects.append(_rect(0.0, float(gy), float(WIDTH), 1.0, grid_col))

        fx, fy = food
        rects.append(_rect(fx * CELL + 4.0, fy * CELL + 4.0, CELL - 8.0, CELL - 8.0, food_col))
        for idx, (sx, sy) in enumerate(snake):
            col = head_col if idx == 0 else body_col
            pad = 2.0 if idx == 0 else 3.0
            rects.append(
                _rect(sx * CELL + pad, sy * CELL + pad, CELL - pad * 2, CELL - pad * 2, col)
            )
        for p in particles.particles:
            rects.append(_rect(p.x - 3.0, p.y - 3.0, 6.0, 6.0, spark_col))

        if state["game_over"]:
            rects.append(_rect(0.0, 0.0, float(WIDTH), float(HEIGHT), (0.6, 0.05, 0.05, 0.28)))

        status = "GAME OVER (R to restart)" if state["game_over"] else f"Score: {score}"
        title = f"PYRON {pyron.__version__} — Snake (Vulkan) | {status} | Best: {high_score}"
        return (bg, rects, title, False)

    summary = pyron.run_vulkan_2d(
        on_frame,
        title=f"PYRON {pyron.__version__} — Snake (Vulkan)",
        width=WIDTH,
        height=HEIGHT,
        max_frames=args.frames,
    )
    print("Snake exited:", summary)


if __name__ == "__main__":
    main()
