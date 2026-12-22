# PYRON Architecture Overview

**Tagline:** Create Worlds. Simply.

PYRON is an open-source, high-performance, Python-first 2D and 3D game development framework powered by a Rust-first native engine, selective C++20 native modules, and a Vulkan 1.3+ graphics backend.

> **Status:** Phase 0 (Research & Technical Architecture). No engine source code has been implemented yet.

---

## 1. Layered Architecture

PYRON strictly separates public ergonomics from native performance and GPU execution:

```mermaid
flowchart TD
    A["Python API Layer (python/src/pyron)"] --> B["Binding Layer (PyO3 / maturin / uv)"]
    B --> C["Rust Engine Layer (native/rust/crates/*)"]
    C --> D["C++20 Native Layer (native/cpp, C ABI)"]
    C --> E["Vulkan 1.3+ GPU Layer (pyron-vulkan via ash)"]
    D --> F["External C/C++ Libraries (Optional)"]
    E --> G["GPU Hardware / Validation Layers"]
```

### Layer Responsibilities

1. **Python API Layer (`python/src/pyron`)**
   - Beginner-friendly, raylib-inspired functions and object wrappers (`App`, `Camera2D`, `Camera3D`, `draw_*`, `is_key_*`, `load_*`).
   - Full Python typing (`pyron.pyi`), dataclasses, and clear Python exceptions.
   - Contains **no** per-vertex, per-pixel, or tight rendering/physics loops.
2. **Binding Layer (`native/rust/crates/pyron-python`)**
   - Built with **PyO3** and packaged via **maturin** driven by **uv**.
   - Converts Python calls into batched native commands and opaque integer/typed resource handles.
   - Releases the GIL (`py.allow_threads(...)`) for safe, blocking, or compute-heavy native work.
   - Never exposes raw pointers to ordinary Python users.
3. **Rust Engine Layer (`native/rust/crates/*`)**
   - Owns the runtime lifecycle, fixed/variable timestep loop, ECS, job scheduler, resource manager, windowing/input integration, 2D/3D render orchestration, and Vulkan backend.
   - Primary implementation language for safety, ownership guarantees, concurrency, and Cargo workspace modularity.
4. **C++20 Native Layer (`native/cpp`)**
   - Reserved for specialized native modules where mature C/C++ libraries or specialized geometry/asset algorithms justify the boundary.
   - Communicates exclusively via a documented, versioned C ABI (`native/cpp/include/pyron/pyron_abi.h`).
5. **GPU Layer (`pyron-vulkan` + `shaders/`)**
   - Targets **Vulkan 1.3+** using dynamic rendering, synchronization2, timeline semaphores, and descriptor indexing where hardware-supported.
   - Treats optional features as capability-detected, never assumed.

---

## 2. Module Dependency Graph

To prevent circular dependencies and keep incremental compile times fast, crates follow a strict acyclic hierarchy:

```mermaid
flowchart BT
    math["pyron-math"]
    jobs["pyron-jobs"]
    debug["pyron-debug"]
    core["pyron-core"]
    ecs["pyron-ecs"]
    window["pyron-window"]
    input["pyron-input"]
    vulkan["pyron-vulkan"]
    assets["pyron-assets"]
    renderer["pyron-renderer"]
    r2d["pyron-2d"]
    r3d["pyron-3d"]
    physics["pyron-physics"]
    audio["pyron-audio"]
    anim["pyron-animation"]
    py["pyron-python"]

    core --> math
    core --> debug
    jobs --> core
    ecs --> core
    ecs --> math
    window --> core
    input --> core
    input --> window
    vulkan --> core
    vulkan --> window
    assets --> core
    assets --> math
    renderer --> vulkan
    renderer --> assets
    renderer --> math
    r2d --> renderer
    r3d --> renderer
    physics --> core
    physics --> math
    audio --> core
    anim --> math
    anim --> assets
    py --> core
    py --> window
    py --> input
    py --> renderer
    py --> r2d
    py --> r3d
    py --> ecs
    py --> physics
    py --> audio
    py --> anim
```

> **Note:** Crates are added phase-by-phase. Phase 1 only scaffolds the workspace root, `pyron-core`, `pyron-python`, `native/cpp` minimal C ABI stub, and `python/src/pyron`.

---

## 3. Selected Core Technology Stack

| Domain | Choice | Rationale |
|---|---|---|
| Python toolchain | **uv** + **Python 3.11+** | Fast, reproducible virtualenvs, dependency locking (`uv.lock`), and seamless `maturin` builds via PEP 517/518 (`pyproject.toml`). |
| Rust-Python bindings | **PyO3** + **maturin** | Mature, zero-boilerplate bindings with safe GIL management, `abi3` options, and native `pyproject.toml` integration. |
| Vulkan bindings | **ash** | Thin, idiomatic, actively maintained Rust bindings to Vulkan 1.3+ with full explicit control over sync and memory. |
| GPU memory allocator | **gpu-allocator** (evaluate in Phase 5) | Pure-Rust allocator avoiding C++ VMA toolchain coupling while supporting Vulkan memory types cleanly. |
| Windowing & events | **winit** | Cross-platform desktop windowing (Windows/Linux/macOS) with clean integration into `raw-window-handle` for Vulkan surfaces. |
| Math | **glam** | SIMD-friendly, fast, standard Rust game math library (`Vec2/3/4`, `Mat4`, `Quat`). |
| Concurrency | **rayon** + **crossbeam** | Work-stealing parallelism and lock-free channels for job scheduling and asset loading. |
| Logging & diagnostics | **tracing** | Structured, low-overhead instrumentation across crates with configurable filters. |
| Image / glTF loading | **image** / **gltf** | Proven Rust crates; defer custom importers to C++ only when a concrete gap exists. |
| Shaders | **GLSL → SPIR-V** (`naga` or `glslc`) | See [ADR-0003](decisions/0003-vulkan-backend-and-shaders.md). |
| C++20 modules | **CMake 3.20+** + C ABI | Opt-in specialized layer. See [ADR-0004](decisions/0004-cpp-abi-boundary.md). |
| Physics (Phase 10) | Evaluate **rapier2d / rapier3d** vs **Box2D / Jolt** | Rust-native Rapier avoids ABI friction; benchmark before committing. |
| Audio (Phase 11) | Evaluate **kira** vs **rodio** / **cpal** | Proven cross-platform audio mixing and streaming backends. |

---

## 4. Public API Conventions

- **Snake case** for functions (`draw_rectangle`, `is_key_down`, `load_texture`, `native_version`).
- **PascalCase** for types and classes (`App`, `Camera2D`, `Camera3D`, `Texture`, `Mesh`).
- **UPPER_SNAKE_CASE** for constants (`KEY_SPACE`, `MOUSE_LEFT`, `RED`, `DARK_GRAY`).
- **Context managers** for scoped rendering modes (`with pyron.begin_3d(camera):`).
- **Decorators** for gameplay callbacks (`@app.update`, `@app.draw`).
- **Implementation independence:** The public Python API must never leak Rust types, C++ symbols, or raw Vulkan handles into beginner workflows.

---

## 5. Verified Host Environment (Phase 0 Baseline)

Observed on the development machine on 2026-12-22:

| Tool / Component | Status | Notes |
|---|---|---|
| `uv` | `0.11.29` (`x86_64-pc-windows-msvc`) | Installed and ready to manage venv, deps, and `maturin` builds |
| `python` | `3.13.17` | Meets Python 3.11+ requirement |
| `cargo` / `rustc` | `1.100.0` (`stable-x86_64-pc-windows-gnu`) | **Risk:** Default Rust target is GNU while CPython on Windows is MSVC-built; validate in Phase 1 |
| `cmake` | `4.5.1` (MSYS2 UCRT64) | Available |
| `ninja` | Available (`C:\Program Files\Meson\ninja.EXE`) | Available |
| `g++` / `clang++` | Available (MSYS2 UCRT64) | `cl.exe` (MSVC) is not currently on `PATH` |
| Vulkan runtime | Instance `1.4.313`, GPU `Intel(R) UHD Graphics` (`apiVersion 1.4.323`) | Exceeds Vulkan 1.3 baseline |
| `VULKAN_SDK` / `glslc` / `glslangValidator` | Not installed / not on `PATH` | Needed for validation layers and CLI shader compilation by Phase 5 (or use `naga`) |
| `git` | `2.56.1.windows.2` | Available |

---

## 6. Cross-Platform Strategy

- **Primary targets:** Windows 10/11 (`x86_64`) and Linux (`x86_64`) with Vulkan 1.3+ drivers.
- **Secondary target:** macOS via MoltenVK, gated on a dedicated compatibility phase.
- **No OS assumptions** in `pyron-core`, `pyron-renderer`, `pyron-2d`, `pyron-3d`, or Python API layers. OS-specific code is confined to `pyron-window`, `pyron-vulkan` surface creation, and platform packaging scripts.

---

## 7. Initial Repository Layout (Phase 1 Target)

Only create directories required by the current phase:

```text
PYRON/
├── PROMPT.md
├── ROADMAP.md
├── CHANGELOG.md
├── pyproject.toml              # Phase 1 (uv + maturin)
├── Cargo.toml                  # Phase 1 (Rust workspace)
├── .gitignore                  # Phase 1
├── python/
│   └── src/
│       └── pyron/
│           ├── __init__.py     # Phase 1
│           ├── native/         # Phase 1
│           └── types/          # Phase 1/2
├── native/
│   ├── rust/
│   │   └── crates/
│   │       ├── pyron-core/     # Phase 1
│   │       └── pyron-python/   # Phase 1
│   └── cpp/
│       ├── CMakeLists.txt      # Phase 1
│       ├── include/pyron/
│       │   └── pyron_abi.h     # Phase 1
│       └── src/                # Phase 1
├── tests/
│   └── python/                 # Phase 1
└── docs/
    └── architecture/           # Phase 0 (complete)
        ├── overview.md
        ├── native-design.md
        ├── rendering.md
        └── decisions/
```
