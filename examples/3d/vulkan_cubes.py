"""Native Vulkan 3D lit instanced cubes demo (`winit` + Vulkan 1.3+).

Run:
    uv run --no-sync python examples/3d/vulkan_cubes.py

Controls:
    A/D or Left/Right : Orbit camera left/right
    W/S or Up/Down    : Raise/lower camera
    Q/E               : Zoom in/out
    Space             : Pause/resume animation
    Escape            : Quit
"""

from __future__ import annotations

import argparse
import math

import pyron

Instance = tuple[
    float,
    float,
    float,
    float,
    float,
    float,
    float,
    float,
    float,
    float,
    float,
    float,
    float,
]


def main() -> None:
    parser = argparse.ArgumentParser(description="PYRON native Vulkan 3D cubes demo")
    parser.add_argument("--frames", type=int, default=None)
    args = parser.parse_args()

    sky = (0.06, 0.08, 0.14, 1.0)
    palette = [
        (0.95, 0.28, 0.30, 1.0),
        (0.24, 0.78, 0.48, 1.0),
        (0.25, 0.56, 0.96, 1.0),
        (0.98, 0.76, 0.22, 1.0),
        (0.76, 0.34, 0.92, 1.0),
        (0.18, 0.84, 0.84, 1.0),
    ]

    yaw = 0.75
    cam_y = 5.5
    radius = 12.0
    elapsed = 0.0
    paused = False
    space_was_down = False

    # Pre-build a crisp checkered floor (8x8 tiles).
    floor_tiles: list[Instance] = []
    for gx in range(-4, 4):
        for gz in range(-4, 4):
            even = (gx + gz) % 2 == 0
            c = (0.16, 0.19, 0.26, 1.0) if even else (0.11, 0.13, 0.18, 1.0)
            floor_tiles.append((gx * 2.0 + 1.0, -0.25, gz * 2.0 + 1.0, 2.0, 0.5, 2.0, 0.0, 0.0, 0.0, *c))

    def on_frame(
        dt: float,
        _w: int,
        _h: int,
        keys: list[str],
    ) -> tuple[
        tuple[float, float, float, float],
        tuple[float, float, float],
        tuple[float, float, float],
        list[Instance],
        str | None,
        bool,
    ]:
        nonlocal yaw, cam_y, radius, elapsed, paused, space_was_down

        if "escape" in keys:
            return (sky, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), [], None, True)

        if "a" in keys or "left" in keys:
            yaw -= 1.6 * dt
        if "d" in keys or "right" in keys:
            yaw += 1.6 * dt
        if "w" in keys or "up" in keys:
            cam_y = min(16.0, cam_y + 6.0 * dt)
        if "s" in keys or "down" in keys:
            cam_y = max(1.5, cam_y - 6.0 * dt)
        if "q" in keys:
            radius = max(4.5, radius - 8.0 * dt)
        if "e" in keys:
            radius = min(26.0, radius + 8.0 * dt)

        space_down = "space" in keys
        if space_down and not space_was_down:
            paused = not paused
            pyron.log_info("Animation", "paused" if paused else "resumed")
        space_was_down = space_down

        if not paused:
            elapsed += dt

        cam_pos = (math.cos(yaw) * radius, cam_y, math.sin(yaw) * radius)
        cam_target = (0.0, 1.2, 0.0)

        instances = list(floor_tiles)
        # Hero rotating cube in center.
        instances.append(
            (0.0, 2.0 + math.sin(elapsed * 2.0) * 0.45, 0.0, 2.0, 2.0, 2.0, elapsed * 0.7, elapsed * 1.1, 0.0, *palette[3])
        )
        # Ring of 12 bouncing, spinning cubes.
        for i in range(12):
            angle = i * (math.tau / 12.0) + elapsed * 0.35
            dist = 5.2
            x = math.cos(angle) * dist
            z = math.sin(angle) * dist
            y = 1.1 + abs(math.sin(elapsed * 2.4 + i * 0.5)) * 1.6
            col = palette[i % len(palette)]
            instances.append((x, y, z, 1.1, 1.1, 1.1, elapsed + i, elapsed * 0.8, 0.2, *col))

        return (sky, cam_pos, cam_target, instances, None, False)

    summary = pyron.run_vulkan_3d(
        on_frame,
        title="PYRON 3D — Lit Instanced Cubes (WASD/Arrows orbit, Q/E zoom, Space pause)",
        width=1280,
        height=720,
        max_frames=args.frames,
    )
    pyron.log_info("3D Demo summary:", summary)


if __name__ == "__main__":
    main()
