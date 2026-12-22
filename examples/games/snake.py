"""Playable Snake game in a real window powered by PYRON subsystems.

Controls:
    W/A/S/D or Arrow Keys : Move snake
    R                     : Restart after game over
    Escape                : Quit

Note: Renders via stdlib `tkinter` Canvas while PYRON's Vulkan swapchain
currently exposes the Milestone A triangle pipeline. Game state, colors,
and particle bursts use PYRON directly.
"""

from __future__ import annotations

import random
import tkinter as tk

import pyron
from pyron.systems import ParticleSystem2D

GRID_W = 28
GRID_H = 20
CELL = 28
WIDTH = GRID_W * CELL
HEIGHT = GRID_H * CELL


def _hex(rgba: tuple[int, int, int, int]) -> str:
    return f"#{rgba[0]:02x}{rgba[1]:02x}{rgba[2]:02x}"


class SnakeGame:
    def __init__(self, root: tk.Tk) -> None:
        self.root = root
        self.root.title(f"PYRON {pyron.__version__} — Snake")
        self.root.resizable(False, False)

        self.canvas = tk.Canvas(
            root,
            width=WIDTH,
            height=HEIGHT,
            bg=_hex(pyron.DARK_GRAY),
            highlightthickness=0,
        )
        self.canvas.pack()

        self.high_score = 0
        self.particles = ParticleSystem2D()
        self.reset()

        root.bind("<KeyPress>", self.on_key)
        self.root.after(16, self.render_loop)
        self.root.after(110, self.step_loop)

    def reset(self) -> None:
        cx, cy = GRID_W // 2, GRID_H // 2
        self.snake: list[tuple[int, int]] = [(cx, cy), (cx - 1, cy), (cx - 2, cy)]
        self.direction = (1, 0)
        self.next_direction = (1, 0)
        self.score = 0
        self.game_over = False
        self.particles.particles.clear()
        self.food = self._spawn_food()

    def _spawn_food(self) -> tuple[int, int]:
        occupied = set(self.snake)
        choices = [(x, y) for x in range(GRID_W) for y in range(GRID_H) if (x, y) not in occupied]
        return random.choice(choices) if choices else (0, 0)

    def on_key(self, event: tk.Event) -> None:  # type: ignore[type-arg]
        key = event.keysym.lower()
        if key == "escape":
            self.root.destroy()
            return
        if key == "r":
            self.reset()
            return
        mapping = {
            "w": (0, -1),
            "up": (0, -1),
            "s": (0, 1),
            "down": (0, 1),
            "a": (-1, 0),
            "left": (-1, 0),
            "d": (1, 0),
            "right": (1, 0),
        }
        if key in mapping:
            dx, dy = mapping[key]
            # Prevent 180-degree reversal into self
            if (dx, dy) != (-self.direction[0], -self.direction[1]):
                self.next_direction = (dx, dy)

    def step_loop(self) -> None:
        if not self.game_over:
            self.direction = self.next_direction
            hx, hy = self.snake[0]
            nx, ny = hx + self.direction[0], hy + self.direction[1]

            if nx < 0 or nx >= GRID_W or ny < 0 or ny >= GRID_H or (nx, ny) in self.snake:
                self.game_over = True
                self.high_score = max(self.high_score, self.score)
            else:
                self.snake.insert(0, (nx, ny))
                if (nx, ny) == self.food:
                    self.score += 10
                    self.high_score = max(self.high_score, self.score)
                    fx, fy = nx * CELL + CELL / 2, ny * CELL + CELL / 2
                    for _ in range(12):
                        self.particles.emit(
                            fx,
                            fy,
                            random.uniform(-90, 90),
                            random.uniform(-90, 90),
                            life=0.4,
                        )
                    self.food = self._spawn_food()
                else:
                    self.snake.pop()

        delay_ms = max(55, 115 - self.score // 20 * 5)
        self.root.after(delay_ms, self.step_loop)

    def render_loop(self) -> None:
        self.particles.update(1.0 / 60.0)
        c = self.canvas
        c.delete("all")

        # Subtle grid
        for x in range(0, WIDTH, CELL):
            c.create_line(x, 0, x, HEIGHT, fill="#30323a")
        for y in range(0, HEIGHT, CELL):
            c.create_line(0, y, WIDTH, y, fill="#30323a")

        # Food
        fx, fy = self.food
        c.create_oval(
            fx * CELL + 4,
            fy * CELL + 4,
            (fx + 1) * CELL - 4,
            (fy + 1) * CELL - 4,
            fill=_hex(pyron.RED),
            outline="",
        )

        # Snake
        for idx, (sx, sy) in enumerate(self.snake):
            color = _hex(pyron.YELLOW if idx == 0 else pyron.GREEN)
            pad = 2 if idx == 0 else 3
            c.create_rectangle(
                sx * CELL + pad,
                sy * CELL + pad,
                (sx + 1) * CELL - pad,
                (sy + 1) * CELL - pad,
                fill=color,
                outline="",
            )

        # Particles
        for p in self.particles.particles:
            c.create_oval(
                p.x - 3,
                p.y - 3,
                p.x + 3,
                p.y + 3,
                fill=_hex(pyron.ORANGE),
                outline="",
            )

        # HUD
        c.create_text(
            12,
            12,
            anchor="nw",
            text=f"Score: {self.score}   Best: {self.high_score}",
            fill=_hex(pyron.WHITE),
            font=("Consolas", 14, "bold"),
        )

        if self.game_over:
            c.create_rectangle(
                WIDTH // 2 - 170,
                HEIGHT // 2 - 55,
                WIDTH // 2 + 170,
                HEIGHT // 2 + 55,
                fill="#14161c",
                outline=_hex(pyron.RED),
                width=2,
            )
            c.create_text(
                WIDTH // 2,
                HEIGHT // 2 - 14,
                text="GAME OVER",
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

        self.root.after(16, self.render_loop)


def main() -> None:
    root = tk.Tk()
    SnakeGame(root)
    root.mainloop()


if __name__ == "__main__":
    main()
