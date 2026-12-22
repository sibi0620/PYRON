"""3D scene demo combining physics, audio, animation, ECS, and profiling.

Run:
    uv run --no-sync python examples/3d/scene_demo.py
"""

import pyron
from pyron.debug import FrameStats, Profiler, format_debug_overlay

# 1. Create a scene with a player entity at height y=5.
profiler = Profiler()
scene = pyron.Scene("Demo")
player = scene.create_entity("player")
scene.set_transform(player, position=(0.0, 5.0, 0.0))

# 2. Add a 3D physics world and a falling sphere body for the player.
physics = pyron.PhysicsWorld3D()
body = physics.add_body((0.0, 5.0, 0.0), body_type="dynamic", radius=1.0, restitution=0.5)

# 3. Register a sound effect and start playing it in 3D space.
audio = pyron.AudioMixer()
bounce_sound = audio.register_sound("bounce.wav", sample_rate=48000, channels=1, duration_secs=0.25)
audio.play(bounce_sound, position=(0.0, 1.0, 0.0))

# 4. Create a looping 4-frame animation and a 3D camera.
animation = pyron.SpriteAnimation([0, 1, 2, 3], fps=8.0, looping=True)
camera = pyron.Camera3D(position=(5.0, 5.0, 5.0), target=(0.0, 0.0, 0.0))

# 5. Simulate 30 frames (0.5 seconds) of physics and animation.
with profiler.scope("simulate"):
    for _ in range(30):
        physics.step(1.0 / 60.0)
        animation.update(1.0 / 60.0)

# 6. Copy the physics position back to the player and record a 3D draw frame.
scene.set_transform(player, position=physics.get_position(body))
with pyron.begin_3d(camera):
    pyron.draw_cube(scene.get_position(player), (2.0, 2.0, 2.0), pyron.RED)
    pyron.draw_grid(10, 1.0)

# 7. Print summary and debug overlay.
print("Player position after 30 steps:", scene.get_position(player))
print("Animation frame:", animation.current_frame)
print("Active audio channels:", audio.active_channel_count)
print("3D draw commands:", pyron.get_3d_batch().command_kinds())

stats = FrameStats(
    frame_index=30,
    fps=60.0,
    frame_time_ms=profiler.summary()["simulate"]["avg_ms"],
    draw_calls=len(pyron.get_3d_batch()),
    vertices=pyron.Mesh3D.cube((2.0, 2.0, 2.0)).vertex_count,
    entities=scene.entity_count,
)
print("\n".join(format_debug_overlay(stats)))
