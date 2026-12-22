"""Playable 2-Player Local Ping Pong game powered by PYRON subsystems.

Controls:
    Player 1 (Left)  : W / S
    Player 2 (Right) : Up / Down
    R                : Reset match
    Escape           : Quit

Uses `pyron.LocalSession` for two independent local players,
`pyron.aabb2d_intersects` (Rust) for paddle collision checks, and
`pyron.ParticleSystem2D` for impact sparks.
"""

from __future__ import annotations

import random
import tkinter as tk

import pyron
from pyron.systems import ParticleSystem2D

WIDTH = 900
HEIGHT = 540
PADDLE_W = 14
PADDLE_H = 96
BALL_SIZE = 16
PADDLE_SPEED = 420.0
WIN_SCORE = 7


def _hex(rgba: tuple[int, int, int, int]) -> str:
    return f"#{rgba[0]:02x}{rgba[1]:02x}{rgba[2]:02x}"


class PingPongGame:
    def __init__(self, root: tk.Tk) -> None:
        self.root = root
        self.root.title(f"PYRON {pyron.__version__} — Ping Pong (2P Local)")
        self.root.resizable(False, False)

        self.canvas = tk.Canvas(
            root,
            width=WIDTH,
            height=HEIGHT,
            bg="#151822",
            highlightthickness=0,
        )
        self.canvas.pack()

        # Two independent local players via PYRON's LocalSession
        self.session = pyron.LocalSession(max_players=2)
        self.p1 = self.session.add_player("P1", controller="keyboard_wasd", position=(36.0, 222.0))
        self.p2 = self.session.add_player(
            "P2",
            controller="keyboard_arrows",
            position=(WIDTH - 50.0, 222.0),
        )
        self.p1.bind("up", pyron.KEY_W)
        self.p1.bind("down", pyron.KEY_S)
        self.p2.bind("up", pyron.KEY_UP)
        self.p2.bind("down", pyron.KEY_DOWN)

        self.particles = ParticleSystem2D()
        self.scores = [0, 0]
        self.winner: str | None = None
        self._serve(direction=1)

        root.bind("<KeyPress>", lambda e: self._set_key(e.keysym.lower(), True))
        root.bind("<KeyRelease>", lambda e: self._set_key(e.keysym.lower(), False))
        self.root.after(16, self.tick)

    def _serve(self, direction: int) -> None:
        self.ball_x = WIDTH / 2 - BALL_SIZE / 2
        self.ball_y = HEIGHT / 2 - BALL_SIZE / 2
        self.ball_vx = 340.0 * direction
        self.ball_vy = random.uniform(-190.0, 190.0)

    def _reset_match(self) -> None:
        self.scores = [0, 0]
        self.winner = None
        self.p1.position[1] = HEIGHT / 2 - PADDLE_H / 2
        self.p2.position[1] = HEIGHT / 2 - PADDLE_H / 2
        self.particles.particles.clear()
        self._serve(direction=random.choice([-1, 1]))

    def _set_key(self, key: str, is_down: bool) -> None:
        if is_down and key == "escape":
            self.root.destroy()
            return
        if is_down and key == "r":
            self._reset_match()
            return
        if key == "w":
            self.p1.input.set_key(pyron.KEY_W, is_down)
        elif key == "s":
            self.p1.input.set_key(pyron.KEY_S, is_down)
        elif key == "up":
            self.p2.input.set_key(pyron.KEY_UP, is_down)
        elif key == "down":
            self.p2.input.set_key(pyron.KEY_DOWN, is_down)

    def _spawn_sparks(self, x: float, y: float, color_dir: int) -> None:
        for _ in range(10):
            self.particles.emit(
                x,
                y,
                random.uniform(40, 160) * color_dir,
                random.uniform(-140, 140),
                life=0.32,
            )

    def tick(self) -> None:
        dt = 1.0 / 60.0
        self.particles.update(dt)

        if self.winner is None:
            # Update paddles using PYRON player inputs
            for p in self.session.players:
                dy = (1.0 if p.input.is_action_down("down") else 0.0) - (
                    1.0 if p.input.is_action_down("up") else 0.0
                )
                p.position[1] = max(
                    0.0, min(HEIGHT - PADDLE_H, p.position[1] + dy * PADDLE_SPEED * dt)
                )

            # Move ball
            self.ball_x += self.ball_vx * dt
            self.ball_y += self.ball_vy * dt

            if self.ball_y <= 0.0:
                self.ball_y = 0.0
                self.ball_vy = abs(self.ball_vy)
            elif self.ball_y + BALL_SIZE >= HEIGHT:
                self.ball_y = HEIGHT - BALL_SIZE
                self.ball_vy = -abs(self.ball_vy)

            ball_box = (self.ball_x, self.ball_y, float(BALL_SIZE), float(BALL_SIZE))
            p1_box = (self.p1.position[0], self.p1.position[1], float(PADDLE_W), float(PADDLE_H))
            p2_box = (self.p2.position[0], self.p2.position[1], float(PADDLE_W), float(PADDLE_H))

            # Rust-backed AABB collision check
            if self.ball_vx < 0 and pyron.aabb2d_intersects(ball_box, p1_box):
                self.ball_x = p1_box[0] + PADDLE_W
                rel = ((self.ball_y + BALL_SIZE / 2) - (p1_box[1] + PADDLE_H / 2)) / (PADDLE_H / 2)
                self.ball_vx = min(680.0, abs(self.ball_vx) * 1.06)
                self.ball_vy = rel * 320.0
                self._spawn_sparks(self.ball_x, self.ball_y + BALL_SIZE / 2, 1)
            elif self.ball_vx > 0 and pyron.aabb2d_intersects(ball_box, p2_box):
                self.ball_x = p2_box[0] - BALL_SIZE
                rel = ((self.ball_y + BALL_SIZE / 2) - (p2_box[1] + PADDLE_H / 2)) / (PADDLE_H / 2)
                self.ball_vx = -min(680.0, abs(self.ball_vx) * 1.06)
                self.ball_vy = rel * 320.0
                self._spawn_sparks(self.ball_x + BALL_SIZE, self.ball_y + BALL_SIZE / 2, -1)

            if self.ball_x < -BALL_SIZE:
                self.scores[1] += 1
                if self.scores[1] >= WIN_SCORE:
                    self.winner = "PLAYER 2 WINS!"
                else:
                    self._serve(direction=1)
            elif self.ball_x > WIDTH:
                self.scores[0] += 1
                if self.scores[0] >= WIN_SCORE:
                    self.winner = "PLAYER 1 WINS!"
                else:
                    self._serve(direction=-1)

        self._render()
        self.root.after(16, self.tick)

    def _render(self) -> None:
        c = self.canvas
        c.delete("all")

        # Center dashed line
        for y in range(10, HEIGHT, 28):
            c.create_rectangle(
                WIDTH // 2 - 2, y, WIDTH // 2 + 2, y + 14, fill="#2e354a", outline=""
            )

        # Paddles
        c.create_rectangle(
            self.p1.position[0],
            self.p1.position[1],
            self.p1.position[0] + PADDLE_W,
            self.p1.position[1] + PADDLE_H,
            fill=_hex(pyron.CYAN),
            outline="",
        )
        c.create_rectangle(
            self.p2.position[0],
            self.p2.position[1],
            self.p2.position[0] + PADDLE_W,
            self.p2.position[1] + PADDLE_H,
            fill=_hex(pyron.ORANGE),
            outline="",
        )

        # Ball
        c.create_oval(
            self.ball_x,
            self.ball_y,
            self.ball_x + BALL_SIZE,
            self.ball_y + BALL_SIZE,
            fill=_hex(pyron.WHITE),
            outline="",
        )

        # Sparks
        for p in self.particles.particles:
            c.create_oval(p.x - 2, p.y - 2, p.x + 2, p.y + 2, fill=_hex(pyron.YELLOW), outline="")

        # Scores & hints
        c.create_text(
            WIDTH // 2 - 60,
            40,
            text=str(self.scores[0]),
            fill=_hex(pyron.CYAN),
            font=("Consolas", 36, "bold"),
        )
        c.create_text(
            WIDTH // 2 + 60,
            40,
            text=str(self.scores[1]),
            fill=_hex(pyron.ORANGE),
            font=("Consolas", 36, "bold"),
        )
        c.create_text(
            WIDTH // 2,
            HEIGHT - 18,
            text="P1: W/S   |   P2: Up/Down   |   R: Reset   |   Esc: Quit",
            fill="#8892a8",
            font=("Consolas", 11),
        )

        if self.winner:
            c.create_text(
                WIDTH // 2,
                HEIGHT // 2,
                text=self.winner,
                fill=_hex(pyron.YELLOW),
                font=("Consolas", 28, "bold"),
            )


def main() -> None:
    root = tk.Tk()
    PingPongGame(root)
    root.mainloop()


if __name__ == "__main__":
    main()
