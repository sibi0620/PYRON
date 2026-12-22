"""Lit 3D instanced cubes demo rendered natively with PYRON (Vulkan 3D).

Run:
    uv run --no-sync python examples/3d/vulkan_cubes.py

Controls:
    A/D or Left/Right : Orbit camera left or right
    W/S or Up/Down    : Move camera up or down
    Q/E               : Zoom in or out
    Space             : Pause or resume animation
    Escape            : Quit
"""

import argparse
import math

import pyron


def make_cube(x, y, z, size_x, size_y, size_z, rot_x, rot_y, rot_z, color):
    """Build one 3D cube instance tuple (position, size, rotation, color)."""
    return (x, y, z, size_x, size_y, size_z, rot_x, rot_y, rot_z, *color)


# 1. Read optional --frames argument.
parser = argparse.ArgumentParser(description="PYRON 3D cubes demo")
parser.add_argument("--frames", type=int, default=None)
args = parser.parse_args()

# 2. Define scene colors and camera starting position.
SKY_COLOR = (0.06, 0.08, 0.14, 1.0)
CUBE_COLORS = [
    (0.95, 0.28, 0.30, 1.0),  # red
    (0.24, 0.78, 0.48, 1.0),  # green
    (0.25, 0.56, 0.96, 1.0),  # blue
    (0.98, 0.76, 0.22, 1.0),  # yellow
    (0.76, 0.34, 0.92, 1.0),  # purple
    (0.18, 0.84, 0.84, 1.0),  # cyan
]

# 3. Pre-build an 8x8 checkered floor made of flat cube tiles.
floor_tiles = []
for gx in range(-4, 4):
    for gz in range(-4, 4):
        is_even = (gx + gz) % 2 == 0
        tile_color = (0.16, 0.19, 0.26, 1.0) if is_even else (0.11, 0.13, 0.18, 1.0)
        floor_tiles.append(make_cube(gx * 2.0 + 1.0, -0.25, gz * 2.0 + 1.0, 2.0, 0.5, 2.0, 0.0, 0.0, 0.0, tile_color))

# Camera and animation state
camera_angle = 0.75
camera_height = 5.5
camera_distance = 12.0
time_elapsed = 0.0
paused = False
space_was_down = False


# 4. This function runs once every frame to update the camera and list of cubes.
def on_frame(dt, width, height, keys):
    global camera_angle, camera_height, camera_distance, time_elapsed, paused, space_was_down

    if "escape" in keys:
        return (SKY_COLOR, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), [], None, True)

    # Orbit, raise/lower, and zoom camera.
    if "a" in keys or "left" in keys:
        camera_angle -= 1.6 * dt
    if "d" in keys or "right" in keys:
        camera_angle += 1.6 * dt
    if "w" in keys or "up" in keys:
        camera_height = min(16.0, camera_height + 6.0 * dt)
    if "s" in keys or "down" in keys:
        camera_height = max(1.5, camera_height - 6.0 * dt)
    if "q" in keys:
        camera_distance = max(4.5, camera_distance - 8.0 * dt)
    if "e" in keys:
        camera_distance = min(26.0, camera_distance + 8.0 * dt)

    # Toggle pause when Space is pressed.
    space_down = "space" in keys
    if space_down and not space_was_down:
        paused = not paused
        pyron.log_info("Animation", "paused" if paused else "resumed")
    space_was_down = space_down

    if not paused:
        time_elapsed += dt

    camera_pos = (
        math.cos(camera_angle) * camera_distance,
        camera_height,
        math.sin(camera_angle) * camera_distance,
    )
    camera_target = (0.0, 1.2, 0.0)

    # Start with the floor tiles, then add the spinning center cube.
    cubes = list(floor_tiles)
    center_y = 2.0 + math.sin(time_elapsed * 2.0) * 0.45
    cubes.append(
        make_cube(0.0, center_y, 0.0, 2.0, 2.0, 2.0, time_elapsed * 0.7, time_elapsed * 1.1, 0.0, CUBE_COLORS[3])
    )

    # Add a ring of 12 bouncing, spinning cubes around the center.
    for i in range(12):
        angle = i * (math.tau / 12.0) + time_elapsed * 0.35
        x = math.cos(angle) * 5.2
        z = math.sin(angle) * 5.2
        y = 1.1 + abs(math.sin(time_elapsed * 2.4 + i * 0.5)) * 1.6
        color = CUBE_COLORS[i % len(CUBE_COLORS)]
        cubes.append(make_cube(x, y, z, 1.1, 1.1, 1.1, time_elapsed + i, time_elapsed * 0.8, 0.2, color))

    return (SKY_COLOR, camera_pos, camera_target, cubes, None, False)


# 5. Open the native Vulkan 3D window.
summary = pyron.run_vulkan_3d(
    on_frame,
    title="PYRON 3D — Lit Cubes (WASD/Arrows orbit, Q/E zoom, Space pause)",
    width=1280,
    height=720,
    max_frames=args.frames,
)
pyron.log_info("3D Demo summary:", summary)
