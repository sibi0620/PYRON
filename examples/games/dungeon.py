"""Textured 4-Level Boss Dungeon rendered natively with PYRON (Vulkan GPU).

Levels:
    Level 1 : Dungeon Boss — Goblin King
    Level 2 : Dungeon Boss — Frost Golem
    Level 3 : Dungeon Boss — Flame Warden
    Level 4 : FINAL BOSS   — Shadow Overlord

Run:
    uv run --no-sync python examples/games/dungeon.py

Controls:
    W/A/S/D or Arrow Keys : Move the knight
    Left Click / Space    : Shoot arcane bolt (aims toward the mouse)
    R                     : Restart game
    Escape                : Quit
"""

import argparse
import math
import random
from pathlib import Path

import pyron
from pyron.systems import ParticleSystem2D

# Dungeon map size (logical pixels — matches the window exactly at any DPI scaling)
TILE = 40
COLS = 20
ROWS = 14
SCREEN_WIDTH = COLS * TILE
SCREEN_HEIGHT = ROWS * TILE

ASSETS = Path(__file__).resolve().parent / "assets" / "dungeon"

# Boss stats for all 4 levels (first 3 are Dungeon Bosses, 4th is the Final Boss)
BOSS_LEVELS = [
    {"name": "GOBLIN KING", "hp": 100, "speed": 115.0, "size": 58.0, "fire_rate": 1.7, "shots": 1, "tex": "boss1.png", "color": pyron.LIME},
    {"name": "FROST GOLEM", "hp": 160, "speed": 95.0, "size": 64.0, "fire_rate": 1.35, "shots": 2, "tex": "boss2.png", "color": pyron.CYAN},
    {"name": "FLAME WARDEN", "hp": 220, "speed": 135.0, "size": 68.0, "fire_rate": 1.1, "shots": 3, "tex": "boss3.png", "color": pyron.ORANGE},
    {"name": "SHADOW OVERLORD", "hp": 320, "speed": 150.0, "size": 84.0, "fire_rate": 0.9, "shots": 6, "tex": "final_boss.png", "color": pyron.MAGENTA},
]


def hits_wall(x, y, size, walls):
    """Return True if a square box touches any wall tile."""
    box = (x, y, size, size)
    return any(pyron.aabb2d_intersects(box, wall) for wall in walls)


def build_level(level_index, boss_textures, particles):
    """Build walls, coins, and the boss for one dungeon level (0..3)."""
    cfg = BOSS_LEVELS[level_index]
    walls = []

    # Outer stone border walls
    for x in range(COLS):
        walls.append((float(x * TILE), 0.0, float(TILE), float(TILE)))
        walls.append((float(x * TILE), float((ROWS - 1) * TILE), float(TILE), float(TILE)))
    for y in range(1, ROWS - 1):
        walls.append((0.0, float(y * TILE), float(TILE), float(TILE)))
        walls.append((float((COLS - 1) * TILE), float(y * TILE), float(TILE), float(TILE)))

    # Cover pillars (fewer pillars in the Final Boss arena so you have room to dodge)
    pillars = [(5, 4), (14, 4), (5, 9), (14, 9)] if level_index < 3 else [(6, 6), (13, 6)]
    for px, py in pillars:
        walls.append((float(px * TILE), float(py * TILE), float(TILE), float(TILE)))

    # Place bonus golden coins around the room
    coins = []
    for _ in range(5):
        for _attempt in range(100):
            cx = float(random.randint(2, COLS - 3) * TILE + 8)
            cy = float(random.randint(2, ROWS - 3) * TILE + 8)
            if not hits_wall(cx, cy, 24.0, walls):
                coins.append((cx, cy))
                break

    # Spawn the level's boss on the right side
    size = cfg["size"]
    boss = {
        "name": cfg["name"],
        "x": SCREEN_WIDTH * 0.72 - size / 2,
        "y": SCREEN_HEIGHT * 0.5 - size / 2,
        "vx": cfg["speed"] * random.choice([-1.0, 1.0]),
        "vy": cfg["speed"] * 0.75 * random.choice([-1.0, 1.0]),
        "size": size,
        "hp": cfg["hp"],
        "max_hp": cfg["hp"],
        "fire_timer": 0.9,
        "fire_rate": cfg["fire_rate"],
        "shots": cfg["shots"],
        "tex": boss_textures[level_index],
        "color": cfg["color"],
        "flash": 0.0,
        "alive": True,
    }

    particles.particles.clear()
    return walls, coins, boss


# 1. Read optional --frames flag (used for automated tests).
parser = argparse.ArgumentParser(description="PYRON 4-Level Textured Boss Dungeon")
parser.add_argument("--frames", type=int, default=None)
args = parser.parse_args()

# 2. Open the native Vulkan window at 60 FPS.
pyron.init_window(SCREEN_WIDTH, SCREEN_HEIGHT, f"PYRON {pyron.__version__} — 4-Level Boss Dungeon")
pyron.set_target_fps(60)

# 3. Load all PNG textures onto the Vulkan GPU once at startup.
tex_player = pyron.load_texture(str(ASSETS / "player.png"))
tex_wall = pyron.load_texture(str(ASSETS / "wall.png"))
tex_floor = pyron.load_texture(str(ASSETS / "floor.png"))
tex_coin = pyron.load_texture(str(ASSETS / "coin.png"))
tex_exit = pyron.load_texture(str(ASSETS / "exit.png"))
boss_textures = [pyron.load_texture(str(ASSETS / cfg["tex"])) for cfg in BOSS_LEVELS]

# 4. Initialize game state.
particles = ParticleSystem2D()
level_index = 0
score = 0
player_x, player_y = 88.0, SCREEN_HEIGHT / 2 - 20.0
player_size = 38.0
player_hp = 5
max_hp = 5
invuln_timer = 0.0
shoot_cooldown = 0.0
aim_dx, aim_dy = 1.0, 0.0
player_bullets = []
boss_bullets = []
game_over = False
victory = False
exit_pos = (float((COLS - 2) * TILE + 2), float((ROWS // 2) * TILE - 20))

walls, coins, boss = build_level(level_index, boss_textures, particles)
frame_count = 0

# 5. Main game loop.
while not pyron.window_should_close():
    if pyron.key_down("escape"):
        break
    if args.frames is not None and frame_count >= args.frames:
        break

    if pyron.key_pressed("r"):
        level_index = 0
        score = 0
        player_x, player_y = 88.0, SCREEN_HEIGHT / 2 - 20.0
        player_hp = max_hp
        invuln_timer = 0.0
        player_bullets.clear()
        boss_bullets.clear()
        game_over = False
        victory = False
        walls, coins, boss = build_level(level_index, boss_textures, particles)

    dt = pyron.get_frame_time()
    particles.update(dt)
    invuln_timer = max(0.0, invuln_timer - dt)
    shoot_cooldown = max(0.0, shoot_cooldown - dt)
    boss["flash"] = max(0.0, boss["flash"] - dt)

    if not game_over and not victory:
        # Move the knight with WASD or Arrow keys.
        move_x = (1.0 if (pyron.key_down("d") or pyron.key_down("right")) else 0.0) - (
            1.0 if (pyron.key_down("a") or pyron.key_down("left")) else 0.0
        )
        move_y = (1.0 if (pyron.key_down("s") or pyron.key_down("down")) else 0.0) - (
            1.0 if (pyron.key_down("w") or pyron.key_down("up")) else 0.0
        )
        if move_x != 0.0 or move_y != 0.0:
            length = math.hypot(move_x, move_y)
            move_x /= length
            move_y /= length
            aim_dx, aim_dy = move_x, move_y

        speed = 230.0
        if not hits_wall(player_x + move_x * speed * dt, player_y, player_size, walls):
            player_x += move_x * speed * dt
        if not hits_wall(player_x, player_y + move_y * speed * dt, player_size, walls):
            player_y += move_y * speed * dt

        player_box = (player_x, player_y, player_size, player_size)
        pcx, pcy = player_x + player_size / 2, player_y + player_size / 2

        # Shoot toward the mouse cursor (or facing direction when pressing Space).
        wants_shoot = pyron.mouse_down("left") or pyron.key_down("space")
        if wants_shoot and shoot_cooldown <= 0.0:
            shoot_cooldown = 0.22
            if pyron.mouse_down("left"):
                mx, my = pyron.mouse_pos()
                dx, dy = mx - pcx, my - pcy
                dist = max(1.0, math.hypot(dx, dy))
                dx, dy = dx / dist, dy / dist
            else:
                dx, dy = aim_dx, aim_dy
            player_bullets.append([pcx - 5.0, pcy - 5.0, dx * 480.0, dy * 480.0])

        # Collect golden coins (+25 score).
        kept_coins = []
        for cx, cy in coins:
            if pyron.aabb2d_intersects(player_box, (cx, cy, 24.0, 24.0)):
                score += 25
                for _ in range(8):
                    particles.emit(cx + 12, cy + 12, random.uniform(-90, 90), random.uniform(-90, 90), life=0.35)
            else:
                kept_coins.append((cx, cy))
        coins = kept_coins

        # Update boss movement and attacks.
        if boss["alive"]:
            bs = boss["size"]
            if hits_wall(boss["x"] + boss["vx"] * dt, boss["y"], bs, walls):
                boss["vx"] = -boss["vx"]
            else:
                boss["x"] += boss["vx"] * dt
            if hits_wall(boss["x"], boss["y"] + boss["vy"] * dt, bs, walls):
                boss["vy"] = -boss["vy"]
            else:
                boss["y"] += boss["vy"] * dt

            bcx, bcy = boss["x"] + bs / 2, boss["y"] + bs / 2
            boss["fire_timer"] -= dt
            if boss["fire_timer"] <= 0.0:
                boss["fire_timer"] = boss["fire_rate"]
                base_angle = math.atan2(pcy - bcy, pcx - bcx)
                shots = boss["shots"]
                for i in range(shots):
                    if shots >= 6:
                        # Final Boss fires a radial void burst!
                        angle = base_angle + i * (math.tau / shots)
                    else:
                        spread = 0.28
                        angle = base_angle + (i - (shots - 1) / 2.0) * spread
                    spd = 230.0 + level_index * 20.0
                    boss_bullets.append([bcx - 6, bcy - 6, math.cos(angle) * spd, math.sin(angle) * spd])

            boss_box = (boss["x"], boss["y"], bs, bs)
            if invuln_timer <= 0.0 and pyron.aabb2d_intersects(player_box, boss_box):
                player_hp -= 1
                invuln_timer = 1.0
                if player_hp <= 0:
                    game_over = True

        # Update player bolts and check hits on the boss.
        next_pbullets = []
        for b in player_bullets:
            b[0] += b[2] * dt
            b[1] += b[3] * dt
            if hits_wall(b[0], b[1], 10.0, walls):
                continue
            if boss["alive"] and pyron.aabb2d_intersects(
                (b[0], b[1], 10.0, 10.0), (boss["x"], boss["y"], boss["size"], boss["size"])
            ):
                boss["hp"] -= 20
                boss["flash"] = 0.1
                score += 10
                for _ in range(6):
                    particles.emit(b[0], b[1], random.uniform(-110, 110), random.uniform(-110, 110), life=0.25)
                if boss["hp"] <= 0:
                    boss["alive"] = False
                    boss["hp"] = 0
                    score += 200 + level_index * 100
                    boss_bullets.clear()
                    for _ in range(28):
                        particles.emit(
                            boss["x"] + boss["size"] / 2,
                            boss["y"] + boss["size"] / 2,
                            random.uniform(-220, 220),
                            random.uniform(-220, 220),
                            life=0.65,
                        )
                    if level_index == len(BOSS_LEVELS) - 1:
                        victory = True
                continue
            next_pbullets.append(b)
        player_bullets = next_pbullets

        # Update boss projectiles and check hits on the player.
        next_bbullets = []
        for b in boss_bullets:
            b[0] += b[2] * dt
            b[1] += b[3] * dt
            if hits_wall(b[0], b[1], 12.0, walls):
                continue
            if invuln_timer <= 0.0 and pyron.aabb2d_intersects((b[0], b[1], 12.0, 12.0), player_box):
                player_hp -= 1
                invuln_timer = 1.0
                if player_hp <= 0:
                    game_over = True
                continue
            next_bbullets.append(b)
        boss_bullets = next_bbullets

        # Once a dungeon boss is defeated, step into the glowing exit portal!
        if not boss["alive"] and not victory:
            if pyron.aabb2d_intersects(player_box, (exit_pos[0], exit_pos[1], 36.0, 36.0)):
                level_index += 1
                player_x, player_y = 88.0, SCREEN_HEIGHT / 2 - 20.0
                player_hp = min(max_hp, player_hp + 2)
                player_bullets.clear()
                boss_bullets.clear()
                walls, coins, boss = build_level(level_index, boss_textures, particles)

    # 6. Render everything with Vulkan GPU textures!
    pyron.begin_frame()
    pyron.clear_screen(pyron.CHARCOAL)

    # Textured cobblestone floor
    for gx in range(1, COLS - 1):
        for gy in range(1, ROWS - 1):
            pyron.draw_texture(tex_floor, gx * TILE, gy * TILE, TILE, TILE)

    # Textured stone walls
    for wx, wy, ww, wh in walls:
        pyron.draw_texture(tex_wall, wx, wy, ww, wh)

    # Exit portal appears when the level's boss is defeated (levels 1-3)
    if not boss["alive"] and not victory:
        pyron.draw_texture(tex_exit, exit_pos[0], exit_pos[1], 36, 36)

    # Textured golden coins
    for cx, cy in coins:
        pyron.draw_texture(tex_coin, cx, cy, 24, 24)

    # Textured Dungeon Boss / Final Boss
    if boss["alive"]:
        tint = pyron.WHITE if boss["flash"] <= 0.0 else (255, 140, 140, 255)
        pyron.draw_texture(boss["tex"], boss["x"], boss["y"], boss["size"], boss["size"], tint)

    # Textured Player Knight (blinks gently when invulnerable after taking a hit)
    if invuln_timer <= 0.0 or int(invuln_timer * 16) % 2 == 0:
        pyron.draw_texture(tex_player, player_x, player_y, player_size, player_size)

    # Projectiles and spark particles
    for bx, by, _, _ in player_bullets:
        pyron.fill_circle_2d(bx + 5, by + 5, 5, pyron.SKY_BLUE)
    for bx, by, _, _ in boss_bullets:
        pyron.fill_circle_2d(bx + 6, by + 6, 6, boss["color"])
    for spark in particles.particles:
        pyron.fill_rect(spark.x - 3, spark.y - 3, 6, 6, pyron.GOLD)

    # Top HUD bar
    stage = "FINAL BOSS" if level_index == 3 else f"LVL {level_index + 1}/4"
    pyron.write_text(f"{stage}  SCORE {score}", 16, 12, 2.2, pyron.WHITE)
    for i in range(max_hp):
        hp_col = pyron.EMERALD if i < player_hp else pyron.DARK_GRAY
        pyron.fill_rect(260 + i * 22, 13, 16, 14, hp_col)

    if boss["alive"]:
        bar_w = 240
        bar_x = SCREEN_WIDTH - bar_w - 16
        ratio = max(0.0, boss["hp"] / boss["max_hp"])
        pyron.fill_rect(bar_x - 2, 11, bar_w + 4, 18, pyron.WHITE)
        pyron.fill_rect(bar_x, 13, bar_w, 14, pyron.CHARCOAL)
        pyron.fill_rect(bar_x, 13, bar_w * ratio, 14, boss["color"])
        name_w = pyron.measure_text(boss["name"], 2.0)
        pyron.write_text(boss["name"], bar_x + (bar_w - name_w) / 2, 46, 2.0, boss["color"])
    elif not victory:
        pyron.write_text("ENTER PORTAL ->", SCREEN_WIDTH - 220, 12, 2.2, pyron.EMERALD)

    # End screens
    if game_over:
        pyron.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT, (120, 12, 16, 120))
        msg = "DEFEATED - PRESS R"
        pyron.write_text(msg, (SCREEN_WIDTH - pyron.measure_text(msg, 4)) / 2, SCREEN_HEIGHT / 2 - 14, 4, pyron.GOLD)
    elif victory:
        pyron.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT, (20, 90, 50, 120))
        msg = "VICTORY! OVERLORD DEFEATED"
        sub = f"FINAL SCORE: {score}  (PRESS R)"
        pyron.write_text(msg, (SCREEN_WIDTH - pyron.measure_text(msg, 3.2)) / 2, SCREEN_HEIGHT / 2 - 30, 3.2, pyron.GOLD)
        pyron.write_text(sub, (SCREEN_WIDTH - pyron.measure_text(sub, 2.4)) / 2, SCREEN_HEIGHT / 2 + 16, 2.4, pyron.WHITE)

    pyron.end_frame()
    frame_count += 1

# 7. Cleanly close the window.
pyron.close_window()
