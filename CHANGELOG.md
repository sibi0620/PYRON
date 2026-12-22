# Changelog

All notable changes to PYRON will be documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project intends to adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-22

### Added
- **Native Vulkan 2D Quad Renderer & Pure-PYRON Games:**
  - Added GLSL shaders `shaders/2d/quad.vert` & `shaders/2d/quad.frag` (compiled to SPIR-V) with push-constant screen-size transform and alpha blending.
  - Added `native/rust/crates/pyron-vulkan/src/renderer2d.rs` (`run_vulkan_2d_app`) and exposed `pyron.run_vulkan_2d(...)` with live keyboard state, dynamic vertex buffer upload, swapchain resize handling, and reverse-order cleanup.
  - Rewrote `examples/games/snake.py`, `examples/games/ping_pong.py`, and `examples/games/dungeon.py` to use **100% native PYRON (`winit` + Vulkan)** with zero `tkinter`.
- **Multiplayer Milestone 3 — Lobby, Interpolation, Localization & Dedicated Server:**
  - Added `python/src/pyron/multiplayer/lobby.py` (`Lobby`, `LobbyMember`, `ChatMessage`), `replication.py` (`SnapshotInterpolator`, `NetworkStats`), `python/src/pyron/localization.py` (UTF-8 localization with fallback & Tamil support), `examples/multiplayer/dedicated_server.py`, and `tests/python/test_multiplayer_advanced.py`.
- **Multiplayer Milestone 2 — LAN Host/Client Networking & Discovery:**
  - `pyron-network`: Added `protocol.rs` (versioned `PYRN` binary packet codec with strict bounds/UTF-8/finite-float validation) and non-blocking UDP `LanHost` / `LanClient` with discovery, join/full-reject, state updates, ping/pong, and `NetStats`.
  - `pyron-python` & Python API: Exposed `NativeLanHost`, `NativeLanClient`, `pyron.multiplayer.LanHost`, `pyron.multiplayer.LanClient`, and `tests/python/test_multiplayer_lan.py`.
- **Multiplayer Milestone 1 — Local Offline Multiplayer:**
  - Added `python/src/pyron/multiplayer/` (`Player`, `PlayerInput` with independent per-player `NativeInput`, `LocalSession` with join/leave callbacks, 1/2/4-player split-screen viewport layout, and shared-camera midpoint).
  - Added `tests/python/test_multiplayer_local.py` and `examples/multiplayer/local_two_player.py`.
- **Version bumped** from `0.1.0` to `0.2.0` in `Cargo.toml`, `pyproject.toml`, and `python/src/pyron/__init__.py`.

## [Unreleased]

### Added
- **Milestones D–K (Advanced Engine Expansion):**
  - **Milestone D:** `pyron-font` (`ab_glyph` TTF/OTF loading, Unicode measurement with kerning, grayscale glyph rasterization, shelf-packed `FontAtlas`), `docs/graphics/fonts.md`.
  - **Milestone E:** `pyron-assets` (`image` PNG/JPEG/BMP/TGA/WebP/HDR decoding, cached `AssetManager`, byte-budget tracking).
  - **Milestone F:** `pyron-gltf` (`gltf 1.4` `.gltf`/`.glb` mesh, material, node, and animation loading).
  - **Milestone G:** Integrated `rapier3d 0.23` simulation into `pyron-physics`.
  - **Milestone H:** Integrated `cpal 0.15` host audio device backend into `pyron-audio`.
  - **Milestone I:** Added `python/src/pyron/input_context.py` (`InputRouter`, `PointerEvent`) giving UI input priority over gameplay.
  - **Milestone J:** Added `python/src/pyron/systems.py` (`Timer`, `ParticleSystem2D`, `save_scene_json`, `load_scene_json`).
  - **Milestone K:** Added `python/src/pyron/debug/dev_ui.py` (`render_dev_overlay_ui`) built on `pyron.UI`.
- **Milestone C — Complete UI System:**
  - `pyron-ui`: Added `style.rs` (`UiTheme` dark/light), `layout.rs` (`UiRect`, `LayoutDirection`, `LayoutContainer`), and `UiContext` (immediate-mode `begin`/`end`, `push_panel`/`pop_panel`, `label`, `button`, `checkbox`, `slider`, `want_capture_mouse`, draw command list).
  - `pyron-python` & Python API: Exposed `NativeUiContext` and `pyron.UI`, added `tests/python/test_ui.py`, `examples/ui/ui_demo.py`, and `docs/ui/overview.md`.
- **Milestone B — Renderer Foundation Expansion:**
  - `pyron-renderer`: Added `frame.rs` (`FrameScheduler`), `resources.rs` (`TextureFormat`, `BufferDescriptor`, `TextureDescriptor`, `ShaderDescriptor`, `RenderTargetDescriptor`, `RenderResourceManager` with generational handle lifetime tracking), and `pipeline_cache.rs` (`PipelineKey`, `PipelineCache`).
- **Milestone A — Windowed Vulkan Presentation:**
  - `pyron-vulkan`: Added `surface.rs` (`VulkanSurface`), `swapchain.rs` (`VulkanSwapchain`), `pipeline.rs` (`TrianglePipeline`), `presentation.rs` (`winit 0.30` `ApplicationHandler` live triangle loop with `MAX_FRAMES_IN_FLIGHT = 2`, per-image `render_finished` semaphores, resize/zero-size handling, swapchain recreation, and reverse-order cleanup).
  - Updated `device.rs` (`pick_best_for_surface` with `VK_KHR_swapchain` & present queue selection) and `instance.rs` (`with_extensions`).
  - Python API, example & docs: Exposed `pyron.run_vulkan_triangle(...)`, added `examples/graphics/vulkan_triangle.py` and `docs/graphics/windowed-vulkan.md`.
- **Phase 17 — Packaging & Release:**
  - Built optimized release wheel `dist/pyron-0.1.0-cp313-cp313-win_amd64.whl` via `uv run --no-sync maturin build --release --out dist`.
- **Phase 16 — Documentation & Example Projects:**
  - Added `README.md` (with `uv` build/test/example quickstart) and `docs/index.md`.
  - Added executable examples: `examples/getting_started/hello_pyron.py`, `examples/2d/basic_drawing.py`, and `examples/3d/scene_demo.py`.
- **Phase 15 — Testing & Optimization:**
  - Added reproducible benchmark `benchmarks/python/bench_batch.py` measuring Python vs Rust (debug build) boundary overhead for tuple lists vs contiguous `f32` buffers.
  - Verified full cross-layer suite: C++20 (`1/1`), Rust (`38/38` across 11 crates), Python (`29/29`), and `ruff`.
- **Phase 14 — Developer Tools & Profiling:**
  - Added `python/src/pyron/debug/` (`Profiler`, `ProfileEntry`, `FrameStats`, `format_debug_overlay`) and `tests/python/test_debug.py`.
- **Phase 13 — Advanced Vulkan Rendering:**
  - `pyron-renderer`: Added `render_graph.rs` (`RenderGraph` topological pass compiler with duplicate/missing/cycle detection) and `material.rs` (`PbrMaterial` metallic-roughness descriptor and `PostProcessConfig` defaulting all expensive effects off).
- **Phase 12 — Animation System:**
  - `pyron-animation`: Added `SpriteAnimation` (frame stepping, FPS, looping, reset) and `KeyframeTrack` (sorted linear interpolation).
  - `pyron-python`: Exposed `NativeSpriteAnimation` and `NativeKeyframeTrack`.
  - Python API & tests: Added `python/src/pyron/animation/` (`SpriteAnimation`, `KeyframeTrack`) and `tests/python/test_animation.py`.
- **Phase 11 — Audio System:**
  - `pyron-audio`: Added headless-safe `AudioMixer`, `SoundClip`, `AudioChannel`, playback controls (`play`, `stop`, `stop_all`, volume, pitch, looping), and 3D listener `spatial_gain()` attenuation.
  - `pyron-python`: Exposed `NativeAudioMixer`.
  - Python API & tests: Added `python/src/pyron/audio.py` (`AudioMixer`) and `tests/python/test_audio.py`.
- **Phase 10 — Physics & Collision (2D & 3D):**
  - `pyron-physics`: Added `aabb2d_intersects`, `circle2d_intersects`, `BodyType`, `RigidBody3D`, and `PhysicsWorld3D` (gravity, floor plane bounce/restitution, semi-implicit Euler `step(dt)`, and sphere `raycast()`).
  - `pyron-python`: Exposed `NativePhysicsWorld3D` (GIL-released `step()`), `aabb2d_intersects`, and `circle2d_intersects`.
  - Python API & tests: Added `python/src/pyron/physics.py` (`PhysicsWorld3D`, `aabb2d_intersects`, `circle2d_intersects`) and `tests/python/test_physics.py`.
- **Phase 9 — ECS & Scene Management:**
  - `pyron-ecs`: Added generational `Entity`, `Transform`, parent-child hierarchy with cycle-guarded `world_position()`, tag/component storage, `find_by_tag()`, and `clear()`.
  - `pyron-python`: Exposed `Entity` and `NativeWorld`.
  - Python API & tests: Added `python/src/pyron/scene.py` (`Scene`, `SceneManager`) and `tests/python/test_ecs.py`.
- **Phase 8 — Complete 3D Rendering:**
  - `pyron-3d` (with `glam 0.29`): Added `camera.rs` (`Camera3D`, `Projection3D` perspective/orthographic), `mesh.rs` (`Vertex3D`, `Mesh3D` procedural `cube`, `plane`, `uv_sphere`), and `scene.rs` (`DrawCommand3D`, `DrawBatch3D`).
  - `pyron-python`: Exposed `NativeCamera3D`, `NativeMesh3D`, and `NativeDrawBatch3D`.
  - Python API & tests: Added `camera3d.py`, `mesh.py`, `scene3d.py` (`begin_3d` context manager, `draw_cube`, `draw_grid`), and `tests/python/test_3d.py`.
- **Phase 7 — Complete 2D Rendering:**
  - `pyron-2d`: Added `color.rs` (`Color`), `camera.rs` (`Camera2D` with `world_to_screen` / `screen_to_world` supporting rotation & zoom), and `batch.rs` (`DrawCommand2D`, `DrawBatch2D` with layer sorting and vertex count estimation).
  - `pyron-python`: Exposed `NativeCamera2D` and `NativeDrawBatch2D`.
  - Python API & tests: Added `python/src/pyron/colors.py`, `python/src/pyron/graphics/` (`Camera2D`, `clear_background`, `draw_line`, `draw_rectangle`, `draw_circle`, `draw_triangle`, `draw_text`, `begin_2d_frame`, `get_2d_batch`), and `tests/python/test_2d.py`.
- **Phase 6 — GPU Resource Management:**
  - `pyron-vulkan`: Added `memory.rs` (`find_memory_type`, atomic `MemoryTracker`) and `buffer.rs` (`BufferUsage`, `GpuBuffer` host-visible allocation/upload/readback/destroy, and `DeferredDeletionQueue` with `collect_completed` and `flush_all`).
  - `pyron-vulkan/src/device.rs`: Cached `PhysicalDeviceMemoryProperties` on `VulkanDevice`.
  - Python API & tests: Exposed `pyron.probe_vulkan_buffers(payload, request_validation=True)` verifying real GPU round-trip upload/readback and zero-leak deferred cleanup.
- **Phase 5 — Vulkan 1.3+ Foundation:**
  - `pyron-vulkan`: Added `instance.rs` (`VulkanInstance` with `VK_LAYER_KHRONOS_validation` detection), `device.rs` (GPU scoring, `VulkanDeviceInfo` capability detection for dynamic rendering, sync2, timeline semaphores, descriptor indexing, logical `VkDevice`, reverse-order shutdown), `shader.rs` (SPIR-V validation), and `VulkanContext` / `probe_vulkan()`.
  - Shaders & tooling: Added `shaders/2d/triangle.vert`, `shaders/2d/triangle.frag`, and `tools/compile_shaders.py` (uses `glslc` from `PATH` or `VULKAN_SDK/Bin`). Compiled SPIR-V artifacts verified on GPU via `VkShaderModule`.
  - Python API & tests: Exposed `pyron.probe_vulkan(request_validation=True)` and added `tests/python/test_vulkan.py`.
- **Phase 4 — Window & Input System:**
  - `pyron-window`: Added `WindowConfig` and `WindowState` (title, logical/physical HiDPI size, resize, fullscreen, VSync, position, close validation).
  - `pyron-input`: Added `InputState` tracking keyboard/mouse `down`/`pressed`/`released` edges, mouse position, scroll wheel delta, and named action mappings.
  - `pyron-python`: Exposed `NativeWindow` and `NativeInput`.
  - Python package: Added `python/src/pyron/constants.py`, `python/src/pyron/window.py` (`Window`), `python/src/pyron/input.py` (`is_key_down`, `is_key_pressed`, `is_key_released`, `get_mouse_position`, `get_mouse_wheel`, `is_mouse_button_*`, `bind_action`, `is_action_*`).
  - Tests: Added `tests/python/test_window_input.py`.
- **Phase 3 — Core Engine Runtime:**
  - `pyron-core`: Added `config.rs` (`EngineConfig` validation), `lifecycle.rs` (`LifecycleState` transitions), `timing.rs` (`FrameTimer` with clamped delta time, fixed-timestep accumulator, and smoothed FPS), `events.rs` (`EngineEvent`, `EventQueue`), and `engine.rs` (`Engine` combining lifecycle, timing, events, and resource registry).
  - `pyron-python`: Exposed `FrameStep` and `NativeEngine` with thread-safe `Mutex` access.
  - Python package: Added `python/src/pyron/config.py` (`AppConfig`) and `python/src/pyron/app.py` (`App` with `@update`, `@fixed_update`, `@draw`, `@on_event`, `close()`, `register_resource()`, `run()`, `shutdown()`).
  - Tests: Added `tests/python/test_runtime.py` covering deterministic fixed/variable timesteps, clean close/shutdown, and config validation.
- **Phase 2 — Native Python Binding System:**
  - `pyron-core`: Added `error.rs` (`PyronError`), `handle.rs` (`ResourceHandle`, generational `HandleArena<T>`), `batch.rs` (`transform_points_2d`, `sum_f32_slice`), and `NATIVE_ABI_VERSION` / `check_version_compatibility()`.
  - `pyron-python`: Mapped native errors to Python exceptions (`PyronError`, `InvalidArgumentError`, `ResourceNotFoundError`, `VersionMismatchError`, `EngineStateError`), exposed `ResourceHandle`, `ResourceRegistry`, GIL-released `transform_points_2d` and `sum_f32_buffer` (Python buffer protocol), ABI/version checks, and idempotent `shutdown()` / `is_shutdown()`.
  - Python package: Added `python/src/pyron/errors.py`, updated `native/loader.py`, `__init__.py` (automatic version check on import), and `types/pyron.pyi`.
  - Tests: Added `tests/python/test_bindings.py` covering exceptions, compatibility checks, stale/mismatched handles, registry shutdown, batch transform, buffer protocol, and idempotent shutdown.
- **Phase 1 — Repository & Build Infrastructure:**
  - `pyproject.toml` configured for `uv` + `maturin` (`pyron._native` PyO3 extension, `pytest`, `ruff`) and generated `uv.lock`.
  - `Cargo.toml` workspace with `pyron-core` (`engine_version`, `backend_info`, unit tests) and `pyron-python` (`_native` PyO3 module).
  - `python/src/pyron/` package (`__init__.py`, `native/loader.py`, `types/pyron.pyi`).
  - `native/cpp/` standalone C++20 CMake project with versioned C ABI header (`pyron_abi.h`), implementation, and `ctest` smoke test.
  - `tests/python/test_smoke.py` verifying Python imports and calls the real native Rust module.
  - `.gitignore` for Python, Rust, CMake, and compiled extension artifacts.
- **Phase 0 — Architecture & Foundation Docs:**
  - `docs/architecture/overview.md`: Layered architecture, acyclic crate dependency graph, technology stack, public API conventions, and verified host toolchain baseline.
  - `docs/architecture/native-design.md`: Generational handle ownership model, `PyO3` + `maturin` + `uv` binding workflow, threading model, C++20 C ABI contract, and Windows ABI risk tracking.
  - `docs/architecture/rendering.md`: Vulkan 1.3+ (`ash`) capability-driven architecture, frame synchronization, shader pipeline, and renderer phase progression.
  - `docs/architecture/decisions/0001-rust-first-architecture.md`
  - `docs/architecture/decisions/0002-python-bindings-and-uv.md`
  - `docs/architecture/decisions/0003-vulkan-backend-and-shaders.md`
  - `docs/architecture/decisions/0004-cpp-abi-boundary.md`
  - `ROADMAP.md`: Phased roadmap with explicit Phase 1 acceptance criteria.
  - `CHANGELOG.md`: Initial changelog.
