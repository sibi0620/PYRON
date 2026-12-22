# PYRON Development Roadmap

**Tagline:** Create Worlds. Simply.

This roadmap tracks PYRON's incremental implementation strictly against real, verified milestones. A phase is marked complete only after its code, tests, docs, and exit criteria pass.

---

## Status Overview

| Phase | Name | Status |
|---|---|---|
| **0** | Research & Technical Architecture | **Complete** |
| **1** | Repository & Build Infrastructure (`uv` + `maturin` + Cargo + CMake) | **Complete** |
| **2** | Native Python Binding System (`PyO3`) | **Complete** |
| **3** | Core Engine Runtime (`pyron-core`) | **Complete** |
| **4** | Window & Input System (`pyron-window` + `pyron-input`) | **Complete** |
| **5** | Vulkan 1.3+ Foundation (`pyron-vulkan` via `ash`, SPIR-V shaders) | **Complete** |
| **6** | GPU Resource Management (buffers, memory tracker, deferred deletion) | **Complete** |
| **7** | Complete 2D Rendering (`pyron-2d`, `Camera2D`, batched primitives) | **Complete** |
| **8** | Complete 3D Rendering (`pyron-3d`, `glam`, `Camera3D`, `Mesh3D`, `begin_3d`) | **Complete** |
| **9** | ECS & Scene Management (`pyron-ecs`, `Scene`, `SceneManager`) | **Complete** |
| **10** | Physics & Collision (`pyron-physics`, 2D overlap, 3D bodies & raycast) | **Complete** |
| **11** | Audio System (`pyron-audio`, `AudioMixer`, spatial attenuation) | **Complete** |
| **12** | Animation System (`pyron-animation`, `SpriteAnimation`, `KeyframeTrack`) | **Complete** |
| **13** | Advanced Vulkan Rendering (`pyron-renderer`, render graph, PBR config) | **Complete** |
| **14** | Developer Tools & Profiling (`pyron.debug`) | **Complete** |
| **15** | Testing & Optimization (benchmarks + cross-layer verification) | **Complete** |
| **16** | Documentation & Example Projects (`README.md`, `docs/index.md`, examples) | **Complete** |
| **17** | Packaging & Release (`dist/pyron-0.1.0-cp313-cp313-win_amd64.whl`) | **Complete** |
| **A** | Windowed Vulkan Presentation (`winit` + `ash` live triangle) | **Complete** (committed `d0199f8`) |
| **B** | Renderer Foundation Expansion (`FrameScheduler`, `RenderResourceManager`, `PipelineCache`) | **Complete** (committed `21356af`) |
| **C** | Complete UI System (`pyron-ui` + `pyron.UI`) | **Complete** (committed `276a364`) |
| **D** | Font & Text Rendering Engine (`pyron-font` via `ab_glyph`) | **Complete** (committed `95fe5bb`) |
| **E** | Image & Asset System (`pyron-assets` via `image`) | **Complete** (committed `f9c503e`) |
| **F** | glTF & 3D Model System (`pyron-gltf` via `gltf`) | **Complete** (committed `974ac03`) |
| **G** | Physics Engine (`rapier3d` integration in `pyron-physics`) | **Complete** (committing) |
| **H** | Audio Engine (`cpal` integration in `pyron-audio`) | **Complete** (committing) |
| **I** | Input & UI Integration (`pyron.input_context.InputRouter`) | **Complete** (committing) |
| **J** | Advanced Game Systems (`pyron.systems`: timers, particles, JSON scenes) | **Complete** (committing) |
| **K** | Developer UI & Debug Tools (`pyron.debug.dev_ui` on `pyron.UI`) | **Complete** (committed `289c342`) |
| **MP-1** | v0.2.0 — Two-Player & Four-Player Offline Local Multiplayer (`LocalSession`, `Player`, split-screen) | **Complete** (committed `19a5d22`) |
| **MP-2** | LAN Host/Client Networking & Discovery (`pyron-network`, `LanHost`, `LanClient`) | **Complete** (committed `19753e2`) |
| **MP-3** | Lobby, Chat, Snapshot Interpolation, Localization (Tamil UTF-8) & Dedicated Server | **Complete** (committing) |

---

## Phase 0 — Research & Technical Architecture ✅
- Inspected workspace and verified host toolchain (`uv 0.11.29`, Python `3.13.17`, Rust `1.100.0`, CMake `4.5.1`, Ninja, MSYS2 `g++`/`clang++`, Vulkan `1.4.323` on Intel UHD Graphics).
- Documented Rust-first layered architecture, acyclic crate graph, `uv` + `maturin` + `PyO3` binding workflow, Vulkan 1.3+ design, and C++20 C ABI boundary.
- Identified two concrete environment risks early:
  1. Windows ABI alignment: default Rust target is `stable-x86_64-pc-windows-gnu` while Python 3.13 is typically MSVC-built.
  2. Vulkan SDK / `glslc` / validation layers are not currently installed on `PATH`.

---

## Phase 1 — Repository & Build Infrastructure (Acceptance Criteria)
Before marking Phase 1 complete, **all** of the following must pass:

1. **Workspace scaffolding:** `pyproject.toml`, `Cargo.toml`, `.gitignore`, `python/src/pyron/`, `native/rust/crates/pyron-core/`, `native/rust/crates/pyron-python/`, `native/cpp/CMakeLists.txt`, `native/cpp/include/pyron/pyron_abi.h`, `tests/python/`.
2. **`uv` + `maturin` build succeeds:**
   - `uv sync --dev` creates `.venv` and `uv.lock`.
   - `uv run maturin develop` builds and installs the native `pyron._native` extension into `.venv`.
   - `uv run python -c "import pyron; print(pyron.native_version())"` executes a real Rust function and prints the version.
3. **Rust workspace checks pass:**
   - `cargo check --workspace`
   - `cargo test --workspace`
   - `cargo fmt --check`
   - `cargo clippy --workspace --all-targets`
4. **C++20 CMake project builds & passes smoke test:**
   - `cmake -S native/cpp -B build/cpp -G Ninja`
   - `cmake --build build/cpp`
   - Verified `pyron_cpp_abi_version()` symbol / test.
5. **Python tests pass:**
   - `uv run pytest` verifies importing `pyron` and calling the native version function.
6. **ABI decision verified:** Confirmed whether GNU target links cleanly with Python 3.13 on Windows or documented/switched to MSVC target.

---

## Future Phase Highlights

- **Phases 2–4:** Complete PyO3 binding layer (`native_version`, `get_backend_info`, GIL release, error types), `pyron-core` fixed/variable timestep loop & `App`, and `winit` window + keyboard/mouse/gamepad input.
- **Phases 5–6:** Vulkan 1.3+ backend (`ash`), validation layers, swapchain resize handling, first triangle & colored rectangle, GPU buffer/texture/descriptor/deferred-deletion resource manager.
- **Phases 7–8:** Complete raylib-inspired 2D API (primitives, textures, sprites, `Camera2D`, text) and 3D API (`Camera3D`, meshes, OBJ/glTF/GLB, materials, lighting, shadows, skybox).
- **Phases 9–12:** Data-oriented ECS & scenes, 2D/3D physics (fixed timestep), native audio, sprite & skeletal animation.
- **Phases 13–17:** Render graph, PBR/HDR/bloom/compute particles, profiler & debug overlay, cross-platform benchmarks, 15 executable examples, and automated wheel releases.
