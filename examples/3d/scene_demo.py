"""Integrated 3D scene demo combining Camera3D, ECS, Physics, Audio, Animation, and Profiler."""

import pyron
from pyron.debug import FrameStats, Profiler, format_debug_overlay


def main() -> None:
    prof = Profiler()
    scene = pyron.Scene("Demo")
    player = scene.create_entity("player")
    scene.set_transform(player, position=(0.0, 5.0, 0.0))

    physics = pyron.PhysicsWorld3D()
    body = physics.add_body((0.0, 5.0, 0.0), body_type="dynamic", radius=1.0, restitution=0.5)

    mixer = pyron.AudioMixer()
    sfx = mixer.register_sound("bounce.wav", sample_rate=48000, channels=1, duration_secs=0.25)
    mixer.play(sfx, position=(0.0, 1.0, 0.0))

    anim = pyron.SpriteAnimation([0, 1, 2, 3], fps=8.0, looping=True)
    cam = pyron.Camera3D(position=(5.0, 5.0, 5.0), target=(0.0, 0.0, 0.0))

    with prof.scope("simulate"):
        for _ in range(30):
            physics.step(1.0 / 60.0)
            anim.update(1.0 / 60.0)

    scene.set_transform(player, position=physics.get_position(body))
    with pyron.begin_3d(cam):
        pyron.draw_cube(scene.get_position(player), (2.0, 2.0, 2.0), pyron.RED)
        pyron.draw_grid(10, 1.0)

    print("Player position after 30 steps:", scene.get_position(player))
    print("Animation frame:", anim.current_frame)
    print("Active audio channels:", mixer.active_channel_count)
    print("3D draw commands:", pyron.get_3d_batch().command_kinds())
    stats = FrameStats(
        frame_index=30,
        fps=60.0,
        frame_time_ms=prof.summary()["simulate"]["avg_ms"],
        draw_calls=len(pyron.get_3d_batch()),
        vertices=pyron.Mesh3D.cube((2.0, 2.0, 2.0)).vertex_count,
        entities=scene.entity_count,
    )
    print("\n".join(format_debug_overlay(stats)))


if __name__ == "__main__":
    main()
