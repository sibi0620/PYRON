"""Basic 2D drawing batch example using `Camera2D` and raylib-style primitives."""

import pyron


def main() -> None:
    cam = pyron.Camera2D(target=(100.0, 50.0), offset=(640.0, 360.0), zoom=1.5)
    print("Screen pos of world (120, 70):", cam.world_to_screen(120.0, 70.0))

    pyron.begin_2d_frame()
    pyron.clear_background(pyron.DARK_GRAY)
    pyron.draw_rectangle(50, 50, 200, 100, pyron.RED, layer=1)
    pyron.draw_circle(400, 200, 50, pyron.BLUE, layer=0)
    pyron.draw_line(0, 0, 300, 300, pyron.WHITE, layer=2)
    pyron.draw_text("Hello PYRON", 20, 20, 24, pyron.WHITE, layer=3)

    batch = pyron.get_2d_batch()
    batch.sort_by_layer()
    print("Sorted commands:", batch.command_kinds())
    print("Estimated vertices:", batch.estimated_vertex_count())


if __name__ == "__main__":
    main()
