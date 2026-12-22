"""Playable Top-Down Dungeon rendered natively with PYRON (`winit` + Vulkan 1.3+).

ZERO tkinter or third-party GUI libraries — 100% native PYRON!

Controls:
    W/A/S/D or Arrow Keys : Move adventurer
    R                     : Restart dungeon
    Escape                : Quit
"""

from __future__ import annotations

import argparse
import random

import pyron
from pyron.systems import ParticleSystem2D

TILE = 40
COLS = 20
ROWS = 14
WIDTH = COLS * TILE
HEIGHT = ROWS * TILE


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
    parser = argparse.ArgumentParser(description="PYRON native Vulkan Dungeon")
    parser.add_argument("--frames", type=int, default=None)
    args = parser.parse_args()

    bg = _rgba((22, 18, 28, 255))
    wall_col = _rgba((60, 54, 76, 255))
    player_col = _rgba(pyron.CYAN)
    enemy_col = _rgba(pyron.RED)
    coin_col = _rgba(pyron.YELLOW)
    exit_locked = _rgba(pyron.GRAY)
    exit_open = _rgba(pyron.GREEN)

    particles = ParticleSystem2D()
    floor_num = 1
    score = 0
    game_over = False

    walls: list[tuple[float, float, float, float]] = []
    coins: list[pyron.Entity] = []
    enemies: list[tuple[pyron.Entity, float, float]] = []
    scene = pyron.Scene("Floor 1")
    player = scene.create_entity("player")
    exit_pos = ((COLS - 2) * TILE + 4.0, (ROWS - 2) * TILE + 4.0)

    def random_open(min_x: float = TILE * 2.0) -> tuple[float, float]:
        for _ in range(200):
            gx = float(random.randint(2, COLS - 3) * TILE)
            gy = float(random.randint(2, ROWS - 3) * TILE)
            if gx < min_x:
                continue
            box = (gx, gy, float(TILE), float(TILE))
            if not any(pyron.aabb2d_intersects(box, w) for w in walls):
                return (gx, gy)
        return (TILE * 6.0, TILE * 6.0)

    def build_floor() -> None:
        nonlocal scene, player, walls, coins, enemies
        scene = pyron.Scene(f"Floor {floor_num}")
        walls = []
        for x in range(COLS):
            walls.append((float(x * TILE), 0.0, float(TILE), float(TILE)))
            walls.append((float(x * TILE), float((ROWS - 1) * TILE), float(TILE), float(TILE)))
        for y in range(1, ROWS - 1):
            walls.append((0.0, float(y * TILE), float(TILE), float(TILE)))
            walls.append((float((COLS - 1) * TILE), float(y * TILE), float(TILE), float(TILE)))
        for px in (4, 8, 12, 16):
            for py in (4, 9):
                if random.random() < 0.75:
                    walls.append((float(px * TILE), float(py * TILE), float(TILE), float(TILE)))

        player = scene.create_entity("player")
        scene.set_transform(player, position=(TILE * 1.6, TILE * 1.6, 0.0))

        coins = []
        for _ in range(4 + min(floor_num, 4)):
            cx, cy = random_open()
            c_ent = scene.create_entity("coin")
            scene.set_transform(c_ent, position=(cx + 10.0, cy + 10.0, 0.0))
            coins.append(c_ent)

        enemies = []
        for _ in range(2 + min(floor_num, 4)):
            ex, ey = random_open(min_x=TILE * 5.0)
            e_ent = scene.create_entity("enemy")
            scene.set_transform(e_ent, position=(ex + 6.0, ey + 6.0, 0.0))
            vx = random.choice([-110.0, 110.0]) * (1.0 + 0.08 * floor_num)
            vy = random.choice([-90.0, 90.0]) * (1.0 + 0.08 * floor_num)
            enemies.append((e_ent, vx, vy))

        particles.particles.clear()

    def hits_wall(x: float, y: float, size: float) -> bool:
        box = (x, y, size, size)
        return any(pyron.aabb2d_intersects(box, w) for w in walls)

    build_floor()

    def on_frame(
        dt: float,
        _w: int,
        _h: int,
        keys: list[str],
    ) -> tuple[tuple[float, float, float, float], list[tuple[float, ...]], str | None, bool]:
        nonlocal floor_num, score, game_over, coins, enemies
        ks = set(keys)
        if "escape" in ks:
            return (bg, [], None, True)
        if "r" in ks:
            floor_num = 1
            score = 0
            game_over = False
            build_floor()

        particles.update(dt)
        if not game_over:
            px, py, _ = scene.get_position(player)
            dx = (1.0 if ("d" in ks or "right" in ks) else 0.0) - (
                1.0 if ("a" in ks or "left" in ks) else 0.0
            )
            dy = (1.0 if ("s" in ks or "down" in ks) else 0.0) - (
                1.0 if ("w" in ks or "up" in ks) else 0.0
            )
            speed = 210.0
            psize = 26.0
            if not hits_wall(px + dx * speed * dt, py, psize):
                px += dx * speed * dt
            if not hits_wall(px, py + dy * speed * dt, psize):
                py += dy * speed * dt
            scene.set_transform(player, position=(px, py, 0.0))
            pbox = (px, py, psize, psize)

            kept: list[pyron.Entity] = []
            for coin in coins:
                cx, cy, _ = scene.get_position(coin)
                if pyron.aabb2d_intersects(pbox, (cx, cy, 20.0, 20.0)):
                    scene.destroy_entity(coin)
                    score += 25
                    for _ in range(8):
                        particles.emit(
                            cx + 10.0,
                            cy + 10.0,
                            random.uniform(-80, 80),
                            random.uniform(-80, 80),
                            life=0.35,
                        )
                else:
                    kept.append(coin)
            coins = kept

            updated_enemies: list[tuple[pyron.Entity, float, float]] = []
            for ent, vx, vy in enemies:
                ex, ey, _ = scene.get_position(ent)
                esize = 26.0
                if hits_wall(ex + vx * dt, ey, esize):
                    vx = -vx
                else:
                    ex += vx * dt
                if hits_wall(ex, ey + vy * dt, esize):
                    vy = -vy
                else:
                    ey += vy * dt
                scene.set_transform(ent, position=(ex, ey, 0.0))
                if pyron.aabb2d_intersects(pbox, (ex, ey, esize, esize)):
                    game_over = True
                updated_enemies.append((ent, vx, vy))
            enemies = updated_enemies

            if not coins and pyron.aabb2d_intersects(pbox, (exit_pos[0], exit_pos[1], 32.0, 32.0)):
                floor_num += 1
                score += 100
                build_floor()

        rects: list[tuple[float, ...]] = []
        for wx, wy, ww, wh in walls:
            rects.append(_rect(wx + 1.0, wy + 1.0, ww - 2.0, wh - 2.0, wall_col))
        ex, ey = exit_pos
        rects.append(_rect(ex, ey, 32.0, 32.0, exit_open if not coins else exit_locked))
        for coin in coins:
            cx, cy, _ = scene.get_position(coin)
            rects.append(_rect(cx, cy, 20.0, 20.0, coin_col))
        for ent, _, _ in enemies:
            sx, sy, _ = scene.get_position(ent)
            rects.append(_rect(sx, sy, 26.0, 26.0, enemy_col))
        px, py, _ = scene.get_position(player)
        rects.append(_rect(px, py, 26.0, 26.0, player_col))
        for p in particles.particles:
            rects.append(_rect(p.x - 3.0, p.y - 3.0, 6.0, 6.0, coin_col))

        if game_over:
            rects.append(_rect(0.0, 0.0, float(WIDTH), float(HEIGHT), (0.6, 0.05, 0.05, 0.28)))

        status = (
            "DEFEATED (R)" if game_over else ("EXIT OPEN" if not coins else f"Coins: {len(coins)}")
        )
        title = (
            f"PYRON {pyron.__version__} — Dungeon (Vulkan) | "
            f"Floor {floor_num} | Score {score} | {status}"
        )
        return (bg, rects, title, False)

    summary = pyron.run_vulkan_2d(
        on_frame,
        title=f"PYRON {pyron.__version__} — Dungeon (Vulkan)",
        width=WIDTH,
        height=HEIGHT,
        max_frames=args.frames,
    )
    print("Dungeon exited:", summary)


if __name__ == "__main__":
    main()
