"""Hello PYRON example: inspects native backend + Vulkan GPU and runs a headless App loop."""

import pyron


def main() -> None:
    print(f"PYRON {pyron.native_version()} (ABI v{pyron.native_abi_version()})")
    print("Backend:", pyron.get_backend_info())
    print("Vulkan:", pyron.probe_vulkan(request_validation=True))

    app = pyron.App("Hello PYRON", 1280, 720, fixed_timestep=1.0 / 60.0)

    @app.update
    def update(dt: float) -> None:
        print(f"  frame {app.frame_count}: dt={dt:.4f}s")

    frames = app.run(max_frames=3, fixed_dt_override=1.0 / 60.0)
    app.shutdown()
    print(f"Finished cleanly after {frames} frame(s).")


if __name__ == "__main__":
    main()
