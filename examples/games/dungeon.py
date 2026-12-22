"""Playable Top-Down Dungeon game powered by PYRON ECS (`Scene`) and Rust collision.

Controls:
    W/A/S/D or Arrow Keys : Move adventurer
    R                     : Restart dungeon
    Escape                : Quit

Goal:
    Collect all gold coins while avoiding patrolling red slimes, then enter
    the green exit portal to descend to the next floor!
"""

from __future__ import annotations

import random
import tkinter as tk

import pyron
from pyron.systems import ParticleSystem2D

TILE = 40
COLS = 20
ROWS = 14
WIDTH = COLS * TILE
HEIGHT = ROWS * TILE


def _hex(rgba: tuple[int, int, int, int]) -> str:
    return f"#{rgba[0]:02x}{rgba[1]:02x}{rgba[2]:02x}"


class DungeonGame:
    def __init__(self, root: tk.Tk) -> None:
        self.root = root
        self.root.title(f"PYRON {pyron.__version__} — Dungeon")
        self.root.resizable(False, False)

        self.canvas = tk.Canvas(
            root, width=WIDTH, height=HEIGHT, bg="#191620", highlightthickness=0
        )
        self.canvas.pack()

        self.keys: set[str] = set()
        self.particles = ParticleSystem2D()
        self.floor = 1
        self.score = 0
        self.game_over = False
        self._build_floor()

        root.bind("<KeyPress>", self._on_key_down)
        root.bind("<KeyRelease>", self._on_key_up)
        self.root.after(16, self.tick)

    def _build_floor(self) -> None:
        self.scene = pyron.Scene(f"Floor {self.floor}")
        self.walls: list[tuple[float, float, float, float]] = []

        # Outer border + inner pillars
        for x in range(COLS):
            self.walls.append((x * TILE, 0.0, float(TILE), float(TILE)))
            self.walls.append((x * TILE, (ROWS - 1) * TILE, float(TILE), float(TILE)))
        for y in range(1, ROWS - 1):
            self.walls.append((0.0, y * TILE, float(TILE), float(TILE)))
            self.walls.append(((COLS - 1) * TILE, y * TILE, float(TILE), float(TILE)))

        # Interior pillars spaced so corridors are wide & always navigable
        for px in (4, 8, 12, 16):
            for py in (4, 9):
                if random.random() < 0.75:
                    self.walls.append((px * TILE, py * TILE, float(TILE), float(TILE)))

        self.player = self.scene.create_entity("player")
        self.scene.set_transform(self.player, position=(TILE * 1.6, TILE * 1.6, 0.0))

        self.exit_pos = ((COLS - 2) * TILE + 4.0, (ROWS - 2) * TILE + 4.0)
        self.coins_remaining = 4 + min(self.floor, 4)
        self.coins: list[pyron.Entity] = []
        for _ in range(self.coins_remaining):
            cx, cy = self._random_open_tile()
            coin = self.scene.create_entity("coin")
            self.scene.set_transform(coin, position=(cx + 10.0, cy + 10.0, 0.0))
            self.coins.append(coin)

        self.enemies: list[tuple[pyron.Entity, float, float]] = []
        for _ in range(2 + min(self.floor, 4)):
            ex, ey = self._random_open_tile(min_x=TILE * 5)
            enemy = self.scene.create_entity("enemy")
            self.scene.set_transform(enemy, position=(ex + 6.0, ey + 6.0, 0.0))
            vx = random.choice([-110.0, 110.0]) * (1.0 + 0.08 * self.floor)
            vy = random.choice([-90.0, 90.0]) * (1.0 + 0.08 * self.floor)
            self.enemies.append((enemy, vx, vy))

        self.particles.particles.clear()

    def _random_open_tile(self, min_x: float = TILE * 2) -> tuple[float, float]:
        for _ in range(200):
            gx = random.randint(2, COLS - 3) * TILE
            gy = random.randint(2, ROWS - 3) * TILE
            if gx < min_x:
                continue
            box = (float(gx), float(gy), float(TILE), float(TILE))
            if not any(pyron.aabb2d_intersects(box, w) for w in self.walls):
                return (float(gx), float(gy))
        return (float(TILE * 6), float(TILE * 6))

    def _on_key_down(self, event: tk.Event) -> None:  # type: ignore[type-arg]
        k = event.keysym.lower()
        if k == "escape":
            self.root.destroy()
            return
        if k == "r":
            self.floor = 1
            self.score = 0
            self.game_over = False
            self._build_floor()
            return
        self.keys.add(k)

    def _on_key_up(self, event: tk.Event) -> None:  # type: ignore[type-arg]
        self.keys.discard(event.keysym.lower())

    def _hits_wall(self, x: float, y: float, size: float) -> bool:
        box = (x, y, size, size)
        return any(pyron.aabb2d_intersects(box, w) for w in self.walls)

    def tick(self) -> None:
        dt = 1.0 / 60.0
        self.particles.update(dt)

        if not self.game_over:
            px, py, _ = self.scene.get_position(self.player)
            dx = (1.0 if ("d" in self.keys or "right" in self.keys) else 0.0) - (
                1.0 if ("a" in self.keys or "left" in self.keys) else 0.0
            )
            dy = (1.0 if ("s" in self.keys or "down" in self.keys) else 0.0) - (
                1.0 if ("w" in self.keys or "up" in self.keys) else 0.0
            )
            speed = 210.0
            psize = 26.0
            nx = px + dx * speed * dt
            if not self._hits_wall(nx, py, psize):
                px = nx
            ny = py + dy * speed * dt
            if not self._hits_wall(px, ny, psize):
                py = ny
            self.scene.set_transform(self.player, position=(px, py, 0.0))
            pbox = (px, py, psize, psize)

            # Collect coins
            kept_coins = []
            for coin in self.coins:
                cx, cy, _ = self.scene.get_position(coin)
                if pyron.aabb2d_intersects(pbox, (cx, cy, 20.0, 20.0)):
                    self.scene.destroy_entity(coin)
                    self.score += 25
                    for _ in range(8):
                        self.particles.emit(
                            cx + 10.0,
                            cy + 10.0,
                            random.uniform(-80, 80),
                            random.uniform(-80, 80),
                            life=0.35,
                        )
                else:
                    kept_coins.append(coin)
            self.coins = kept_coins

            # Patrol enemies
            updated_enemies = []
            for enemy, vx, vy in self.enemies:
                ex, ey, _ = self.scene.get_position(enemy)
                esize = 26.0
                if self._hits_wall(ex + vx * dt, ey, esize):
                    vx = -vx
                else:
                    ex += vx * dt
                if self._hits_wall(ex, ey + vy * dt, esize):
                    vy = -vy
                else:
                    ey += vy * dt
                self.scene.set_transform(enemy, position=(ex, ey, 0.0))
                if pyron.aabb2d_intersects(pbox, (ex, ey, esize, esize)):
                    self.game_over = True
                updated_enemies.append((enemy, vx, vy))
            self.enemies = updated_enemies

            # Unlocked exit portal
            if not self.coins and pyron.aabb2d_intersects(
                pbox,
                (self.exit_pos[0], self.exit_pos[1], 32.0, 32.0),
            ):
                self.floor += 1
                self.score += 100
                self._build_floor()

        self._render()
        self.root.after(16, self.tick)

    def _render(self) -> None:
        c = self.canvas
        c.delete("all")

        # Walls
        for wx, wy, ww, wh in self.walls:
            c.create_rectangle(wx, wy, wx + ww, wy + wh, fill="#383446", outline="#262230")

        # Exit portal (gray while locked, green when all coins collected)
        ex, ey = self.exit_pos
        exit_col = _hex(pyron.GREEN if not self.coins else pyron.GRAY)
        c.create_rectangle(
            ex, ey, ex + 32, ey + 32, fill=exit_col, outline=_hex(pyron.WHITE), width=2
        )

        # Coins
        for coin in self.coins:
            cx, cy, _ = self.scene.get_position(coin)
            c.create_oval(
                cx, cy, cx + 20, cy + 20, fill=_hex(pyron.YELLOW), outline=_hex(pyron.ORANGE)
            )

        # Enemies
        for enemy, _, _ in self.enemies:
            sx, sy, _ = self.scene.get_position(enemy)
            c.create_rectangle(sx, sy, sx + 26, sy + 26, fill=_hex(pyron.RED), outline="")

        # Player
        px, py, _ = self.scene.get_position(self.player)
        c.create_rectangle(
            px, py, px + 26, py + 26, fill=_hex(pyron.CYAN), outline=_hex(pyron.WHITE)
        )

        # Particles
        for p in self.particles.particles:
            c.create_oval(p.x - 3, p.y - 3, p.x + 3, p.y + 3, fill=_hex(pyron.YELLOW), outline="")

        # HUD
        status = "EXIT UNLOCKED!" if not self.coins else f"Coins left: {len(self.coins)}"
        hud = (
            f"Floor: {self.floor}   Score: {self.score}   "
            f"{status}   Entities: {self.scene.entity_count}"
        )
        c.create_text(
            12,
            10,
            anchor="nw",
            text=hud,
            fill=_hex(pyron.WHITE),
            font=("Consolas", 13, "bold"),
        )

        if self.game_over:
            c.create_rectangle(
                WIDTH // 2 - 170,
                HEIGHT // 2 - 55,
                WIDTH // 2 + 170,
                HEIGHT // 2 + 55,
                fill="#14111a",
                outline=_hex(pyron.RED),
                width=2,
            )
            c.create_text(
                WIDTH // 2,
                HEIGHT // 2 - 14,
                text="DEFEATED",
                fill=_hex(pyron.RED),
                font=("Consolas", 24, "bold"),
            )
            c.create_text(
                WIDTH // 2,
                HEIGHT // 2 + 22,
                text="Press R to restart  |  Esc to quit",
                fill=_hex(pyron.WHITE),
                font=("Consolas", 12),
            )


def main() -> None:
    root = tk.Tk()
    DungeonGame(root)
    root.mainloop()


if __name__ == "__main__":
    main()
