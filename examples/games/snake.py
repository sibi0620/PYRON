"""Beginner-friendly Snake game rendered natively with PYRON (Vulkan GPU).

Run:
    uv run --no-sync python examples/games/snake.py

Controls:
    W/A/S/D or Arrow Keys : Move the snake
    R                     : Restart after game over
    Escape                : Quit
"""

import argparse
import random

import pyron
from pyron.systems import ParticleSystem2D

# Game board settings
GRID_WIDTH = 28
GRID_HEIGHT = 20
CELL_SIZE = 28
SCREEN_WIDTH = GRID_WIDTH * CELL_SIZE
SCREEN_HEIGHT = GRID_HEIGHT * CELL_SIZE

# Colors (R, G, B, A from 0 to 255)
BACKGROUND = (18, 20, 28, 255)
GRID_LINE = (32, 36, 48, 255)


def pick_random_food(snake):
    """Pick an empty grid cell for the next apple."""
    occupied = set(snake)
    empty_cells = [
        (x, y) for x in range(GRID_WIDTH) for y in range(GRID_HEIGHT) if (x, y) not in occupied
    ]
    return random.choice(empty_cells) if empty_cells else (0, 0)


def reset_game(particles):
    """Start a fresh Snake match."""
    center_x = GRID_WIDTH // 2
    center_y = GRID_HEIGHT // 2
    snake = [(center_x, center_y), (center_x - 1, center_y), (center_x - 2, center_y)]
    particles.particles.clear()
    return snake, (1, 0), (1, 0), pick_random_food(snake), 0, False


# 1. Read optional --frames argument (useful for automated tests).
parser = argparse.ArgumentParser(description="PYRON Snake")
parser.add_argument("--frames", type=int, default=None)
args = parser.parse_args()

# 2. Open a native Vulkan window at 60 FPS.
pyron.init_window(SCREEN_WIDTH, SCREEN_HEIGHT, f"PYRON {pyron.__version__} — Snake")
pyron.set_target_fps(60)

# 3. Set up initial game state.
particles = ParticleSystem2D()
snake, direction, next_direction, food, score, game_over = reset_game(particles)
high_score = 0
move_timer = 0.0
frame_count = 0

# 4. Main game loop.
while not pyron.window_should_close():
    if pyron.key_down("escape"):
        break
    if args.frames is not None and frame_count >= args.frames:
        break
    if pyron.key_pressed("r"):
        snake, direction, next_direction, food, score, game_over = reset_game(particles)

    dt = pyron.get_frame_time()

    # Read movement keys (prevent reversing straight into yourself).
    if (pyron.key_down("w") or pyron.key_down("up")) and direction != (0, 1):
        next_direction = (0, -1)
    if (pyron.key_down("s") or pyron.key_down("down")) and direction != (0, -1):
        next_direction = (0, 1)
    if (pyron.key_down("a") or pyron.key_down("left")) and direction != (1, 0):
        next_direction = (-1, 0)
    if (pyron.key_down("d") or pyron.key_down("right")) and direction != (-1, 0):
        next_direction = (1, 0)

    # Update particles and advance the snake on a steady timer.
    particles.update(dt)
    speed_delay = max(0.055, 0.115 - (score // 20) * 0.005)
    move_timer += dt

    if not game_over and move_timer >= speed_delay:
        move_timer = 0.0
        direction = next_direction
        new_x = snake[0][0] + direction[0]
        new_y = snake[0][1] + direction[1]

        hit_wall = new_x < 0 or new_x >= GRID_WIDTH or new_y < 0 or new_y >= GRID_HEIGHT
        hit_self = (new_x, new_y) in snake

        if hit_wall or hit_self:
            game_over = True
            high_score = max(high_score, score)
        else:
            snake.insert(0, (new_x, new_y))
            if (new_x, new_y) == food:
                score += 10
                high_score = max(high_score, score)
                food_px = new_x * CELL_SIZE + CELL_SIZE * 0.5
                food_py = new_y * CELL_SIZE + CELL_SIZE * 0.5
                for _ in range(14):
                    particles.emit(
                        food_px,
                        food_py,
                        random.uniform(-110, 110),
                        random.uniform(-110, 110),
                        life=0.4,
                    )
                food = pick_random_food(snake)
            else:
                snake.pop()

    # 5. Draw everything on the screen.
    pyron.begin_frame()
    pyron.clear_screen(BACKGROUND)

    # Draw subtle grid lines.
    for x in range(0, SCREEN_WIDTH, CELL_SIZE):
        pyron.fill_rect(x, 0, 1, SCREEN_HEIGHT, GRID_LINE)
    for y in range(0, SCREEN_HEIGHT, CELL_SIZE):
        pyron.fill_rect(0, y, SCREEN_WIDTH, 1, GRID_LINE)

    # Draw food, snake segments, and spark particles.
    pyron.fill_rect(
        food[0] * CELL_SIZE + 4, food[1] * CELL_SIZE + 4, CELL_SIZE - 8, CELL_SIZE - 8, pyron.RED
    )
    for index, (sx, sy) in enumerate(snake):
        color = pyron.YELLOW if index == 0 else pyron.GREEN
        pad = 2 if index == 0 else 3
        pyron.fill_rect(
            sx * CELL_SIZE + pad,
            sy * CELL_SIZE + pad,
            CELL_SIZE - pad * 2,
            CELL_SIZE - pad * 2,
            color,
        )
    for spark in particles.particles:
        pyron.fill_rect(spark.x - 3, spark.y - 3, 6, 6, pyron.ORANGE)

    # Draw score HUD and game-over banner.
    pyron.write_text(f"SCORE: {score}  BEST: {high_score}", 16, 12, 2.5, pyron.WHITE)
    if game_over:
        pyron.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT, (150, 12, 12, 72))
        label = "GAME OVER - PRESS R"
        lw = pyron.measure_text(label, 4)
        pyron.write_text(label, (SCREEN_WIDTH - lw) / 2, SCREEN_HEIGHT / 2 - 14, 4, pyron.YELLOW)

    pyron.end_frame()
    frame_count += 1

# 6. Cleanly close the window and GPU resources.
pyron.close_window()
