"""Beginner-friendly Top-Down Dungeon game rendered natively with PYRON (Vulkan GPU).

Run:
    uv run --no-sync python examples/games/dungeon.py

Controls:
    W/A/S/D or Arrow Keys : Move the adventurer
    R                     : Restart dungeon
    Escape                : Quit
"""

import argparse
import random

import pyron
from pyron.systems import ParticleSystem2D

# Dungeon map size
TILE = 40
COLS = 20
ROWS = 14
SCREEN_WIDTH = COLS * TILE
SCREEN_HEIGHT = ROWS * TILE

BACKGROUND = (22, 18, 28, 255)
WALL_COLOR = (60, 54, 76, 255)


def pick_open_tile(walls, min_x=TILE * 2.0):
    """Find a random floor tile that does not overlap any wall."""
    for _ in range(200):
        x = float(random.randint(2, COLS - 3) * TILE)
        y = float(random.randint(2, ROWS - 3) * TILE)
        if x < min_x:
            continue
        box = (x, y, float(TILE), float(TILE))
        if not any(pyron.aabb2d_intersects(box, wall) for wall in walls):
            return x, y
    return TILE * 6.0, TILE * 6.0


def hits_wall(x, y, size, walls):
    """Check whether a square box collides with any wall."""
    box = (x, y, size, size)
    return any(pyron.aabb2d_intersects(box, wall) for wall in walls)


def build_floor(floor_num, particles):
    """Create walls, player, coins, and patrolling enemies for one floor."""
    scene = pyron.Scene(f"Floor {floor_num}")
    walls = []

    # Outer border walls
    for x in range(COLS):
        walls.append((float(x * TILE), 0.0, float(TILE), float(TILE)))
        walls.append((float(x * TILE), float((ROWS - 1) * TILE), float(TILE), float(TILE)))
    for y in range(1, ROWS - 1):
        walls.append((0.0, float(y * TILE), float(TILE), float(TILE)))
        walls.append((float((COLS - 1) * TILE), float(y * TILE), float(TILE), float(TILE)))

    # Random interior pillars
    for px in (4, 8, 12, 16):
        for py in (4, 9):
            if random.random() < 0.75:
                walls.append((float(px * TILE), float(py * TILE), float(TILE), float(TILE)))

    player = scene.create_entity("player")
    scene.set_transform(player, position=(TILE * 1.6, TILE * 1.6, 0.0))

    coins = []
    for _ in range(4 + min(floor_num, 4)):
        cx, cy = pick_open_tile(walls)
        coin = scene.create_entity("coin")
        scene.set_transform(coin, position=(cx + 10.0, cy + 10.0, 0.0))
        coins.append(coin)

    enemies = []
    for _ in range(2 + min(floor_num, 4)):
        ex, ey = pick_open_tile(walls, min_x=TILE * 5.0)
        enemy = scene.create_entity("enemy")
        scene.set_transform(enemy, position=(ex + 6.0, ey + 6.0, 0.0))
        vx = random.choice([-110.0, 110.0]) * (1.0 + 0.08 * floor_num)
        vy = random.choice([-90.0, 90.0]) * (1.0 + 0.08 * floor_num)
        enemies.append((enemy, vx, vy))

    particles.particles.clear()
    return scene, player, walls, coins, enemies


# 1. Read optional --frames argument.
parser = argparse.ArgumentParser(description="PYRON Dungeon")
parser.add_argument("--frames", type=int, default=None)
args = parser.parse_args()

# 2. Open the native Vulkan window at 60 FPS.
pyron.init_window(SCREEN_WIDTH, SCREEN_HEIGHT, f"PYRON {pyron.__version__} — Dungeon")
pyron.set_target_fps(60)

# 3. Build Floor 1.
particles = ParticleSystem2D()
floor_num = 1
score = 0
game_over = False
exit_pos = ((COLS - 2) * TILE + 4.0, (ROWS - 2) * TILE + 4.0)
scene, player, walls, coins, enemies = build_floor(floor_num, particles)
frame_count = 0

# 4. Main game loop.
while not pyron.window_should_close():
    if pyron.key_down("escape"):
        break
    if args.frames is not None and frame_count >= args.frames:
        break

    if pyron.key_pressed("r"):
        floor_num = 1
        score = 0
        game_over = False
        scene, player, walls, coins, enemies = build_floor(floor_num, particles)

    dt = pyron.get_frame_time()
    particles.update(dt)

    if not game_over:
        # Move player with wall collision.
        px, py, _ = scene.get_position(player)
        move_x = (1.0 if (pyron.key_down("d") or pyron.key_down("right")) else 0.0) - (
            1.0 if (pyron.key_down("a") or pyron.key_down("left")) else 0.0
        )
        move_y = (1.0 if (pyron.key_down("s") or pyron.key_down("down")) else 0.0) - (
            1.0 if (pyron.key_down("w") or pyron.key_down("up")) else 0.0
        )
        speed = 210.0
        player_size = 26.0
        if not hits_wall(px + move_x * speed * dt, py, player_size, walls):
            px += move_x * speed * dt
        if not hits_wall(px, py + move_y * speed * dt, player_size, walls):
            py += move_y * speed * dt
        scene.set_transform(player, position=(px, py, 0.0))
        player_box = (px, py, player_size, player_size)

        # Collect coins.
        remaining_coins = []
        for coin in coins:
            cx, cy, _ = scene.get_position(coin)
            if pyron.aabb2d_intersects(player_box, (cx, cy, 20.0, 20.0)):
                scene.destroy_entity(coin)
                score += 25
                for _ in range(8):
                    particles.emit(
                        cx + 10.0, cy + 10.0, random.uniform(-80, 80), random.uniform(-80, 80), life=0.35
                    )
            else:
                remaining_coins.append(coin)
        coins = remaining_coins

        # Move enemies and check if they touch the player.
        updated_enemies = []
        for enemy, vx, vy in enemies:
            ex, ey, _ = scene.get_position(enemy)
            enemy_size = 26.0
            if hits_wall(ex + vx * dt, ey, enemy_size, walls):
                vx = -vx
            else:
                ex += vx * dt
            if hits_wall(ex, ey + vy * dt, enemy_size, walls):
                vy = -vy
            else:
                ey += vy * dt
            scene.set_transform(enemy, position=(ex, ey, 0.0))
            if pyron.aabb2d_intersects(player_box, (ex, ey, enemy_size, enemy_size)):
                game_over = True
            updated_enemies.append((enemy, vx, vy))
        enemies = updated_enemies

        # Advance to the next floor when all coins are collected and player reaches the exit.
        exit_box = (exit_pos[0], exit_pos[1], 32.0, 32.0)
        if not coins and pyron.aabb2d_intersects(player_box, exit_box):
            floor_num += 1
            score += 100
            scene, player, walls, coins, enemies = build_floor(floor_num, particles)

    # 5. Draw walls, exit door, coins, enemies, player, and HUD.
    pyron.begin_frame()
    pyron.clear_screen(BACKGROUND)

    for wx, wy, ww, wh in walls:
        pyron.fill_rect(wx + 1, wy + 1, ww - 2, wh - 2, WALL_COLOR)

    exit_color = pyron.GREEN if not coins else pyron.GRAY
    pyron.fill_rect(exit_pos[0], exit_pos[1], 32, 32, exit_color)

    for coin in coins:
        cx, cy, _ = scene.get_position(coin)
        pyron.fill_rect(cx, cy, 20, 20, pyron.YELLOW)

    for enemy, _, _ in enemies:
        ex, ey, _ = scene.get_position(enemy)
        pyron.fill_rect(ex, ey, 26, 26, pyron.RED)

    px, py, _ = scene.get_position(player)
    pyron.fill_rect(px, py, 26, 26, pyron.CYAN)

    for spark in particles.particles:
        pyron.fill_rect(spark.x - 3, spark.y - 3, 6, 6, pyron.YELLOW)

    status = "EXIT OPEN" if not coins else f"COINS: {len(coins)}"
    pyron.write_text(f"FLOOR {floor_num}  SCORE {score}  {status}", 16, 12, 2.5, pyron.WHITE)

    if game_over:
        pyron.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT, (150, 12, 12, 72))
        label = "DEFEATED - PRESS R"
        lw = pyron.measure_text(label, 4)
        pyron.write_text(label, (SCREEN_WIDTH - lw) / 2, SCREEN_HEIGHT / 2 - 14, 4, pyron.YELLOW)

    pyron.end_frame()
    frame_count += 1

# 6. Cleanly close the window.
pyron.close_window()
