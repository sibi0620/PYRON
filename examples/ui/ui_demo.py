"""Milestone C example demonstrating PYRON's immediate-mode UI API."""

import pyron


def main() -> None:
    ui = pyron.UI(theme="dark")
    fullscreen = False
    volume = 0.5

    ui.begin(mouse_x=40.0, mouse_y=55.0, mouse_down=True, mouse_pressed=True)
    with ui.panel(width=400, height=300):
        ui.label("Welcome to PYRON")
        if ui.button("Start Game"):
            print("Start clicked!")
        fullscreen = ui.checkbox("Fullscreen", checked=fullscreen)
        volume = ui.slider("Volume", volume, min=0.0, max=1.0)
    cmd_count = ui.end()

    print(
        f"UI frame built: {cmd_count} draw cmds | capture_mouse={ui.want_capture_mouse} "
        f"| fullscreen={fullscreen} | volume={volume:.2f}"
    )


if __name__ == "__main__":
    main()
