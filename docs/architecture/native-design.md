# Native Engine & Binding Design

This document specifies PYRON's Rust-first native architecture, ownership model, Python binding layer (`PyO3` + `maturin` + `uv`), multithreading model, and C++20 C ABI boundary.

---

## 1. Ownership & Memory Model

### 1.1 Resource Handles (No Raw Pointers to Python)
Every GPU or engine-managed resource (texture, buffer, mesh, shader, font, sound, entity, scene) is owned inside a native generational arena/registry in Rust and exposed to Python as a lightweight opaque handle:

- **Rust side:** Typed generational index (`slot + generation`) preventing use-after-free and double-free bugs.
- **Python side:** Thin wrapper class holding the handle ID plus ergonomic methods and automatic `close()` / `__del__` hooks where appropriate.
- **Lifetime rule:** Python garbage collection never destroys an active GPU resource mid-frame; destruction requests enqueue into a **deferred deletion queue** flushed after the GPU fence for that frame completes.

### 1.2 Memory Ownership Boundaries
| Layer | Allocator / Owner | Rule |
|---|---|---|
| Python | CPython refcount / GC | Owns only Python wrappers and user gameplay state |
| Rust | Rust ownership & `Drop` | Owns engine state, ECS storage, registries, and Vulkan handles |
| C++20 | RAII inside C++ module | Memory allocated by C++ must be freed by a matching C ABI `*_free` function; never freed by Rust/Python |
| GPU | Dedicated Vulkan allocator | Tracked by allocation count and byte budget; destroyed strictly before `vkDestroyDevice` |

---

## 2. Python Binding Architecture (`PyO3` + `maturin` + `uv`)

### 2.1 Build & Development Workflow with `uv`
`uv` acts as the single Python workflow entrypoint:

- `pyproject.toml` configures `maturin` as the PEP 517 build backend (`build-backend = "maturin"`), pointing `manifest-path` to the Rust binding crate (`native/rust/crates/pyron-python/Cargo.toml`) and `python-source` to `python/src`.
- Local editable/native builds run via:
  - `uv venv` (create isolated `.venv` targeting Python 3.11+)
  - `uv sync --dev` (install `maturin`, `pytest`, `ruff`, `mypy`/`pyright` from `uv.lock`)
  - `uv run maturin develop` (compile `_pyron` native module and install into `.venv`)
  - `uv run pytest` (run Python and integration tests)
- Release wheel builds run via `uv run maturin build --release`.

### 2.2 Binding Responsibilities
- Module name: `pyron._native` (internal extension), re-exported through the clean public package `pyron`.
- Version handshake: `pyron.native_version()` and `pyron.get_backend_info()` allow runtime mismatch checks between Python package and compiled extension.
- Error propagation: Native `PyronError` enum maps deterministically to Python exception subclasses in `pyron.errors` (no silent swallowing).
- GIL discipline:
  - Short queries/state flips execute with the GIL held.
  - Asset decoding, mesh processing, physics steps, and blocking waits release the GIL with `py.allow_threads(...)`.
  - **No** Python callbacks are ever invoked directly from arbitrary native worker threads; events are queued and drained on the main thread.

### 2.3 Reducing Boundary Overhead
- Batch draw commands (e.g., sprite batches, primitive vertex buffers) in Rust rather than issuing one Vulkan call per Python call.
- Support NumPy/buffer-protocol views for bulk vertex/pixel/matrix transfers where applicable.
- Reuse native handles across frames instead of re-uploading data each tick.

---

## 3. Threading & Main-Thread Ownership

| Thread | Responsibility |
|---|---|
| Main thread | Python interpreter, `winit` event loop, window operations, input polling, rendering submission coordination |
| Worker pool (`rayon`) | Parallel asset decoding, geometry processing, animation evaluation, safe ECS systems |
| Async I/O / transfer (future) | Streaming assets and staging buffer uploads |

Frame execution order:
1. Poll window & input events (main thread).
2. Advance fixed-timestep simulation accumulator (physics, fixed callbacks).
3. Run variable-timestep `update(dt)` callback (Python, main thread).
4. Record `draw()` commands into frame command list (Python submits batched commands).
5. Prepare & submit Vulkan command buffers (Rust renderer).
6. Present swapchain image and advance frame-in-flight slot.

---

## 4. C++20 Integration Boundary

C++ is strictly **opt-in** for specialized native modules (e.g., mature C/C++ libraries, heavy geometry processing) and must not duplicate Rust engine functionality without benchmarked justification.

### 4.1 C ABI Contract (`native/cpp/include/pyron/pyron_abi.h`)
- Pure C header (`extern "C"` under C++), no C++ exceptions, STL containers, or classes crossing the boundary.
- Versioned ABI struct/function (`pyron_cpp_abi_version()`).
- Explicit status return codes (`PYRON_OK`, `PYRON_ERR_INVALID_ARG`, `PYRON_ERR_OUT_OF_MEMORY`, etc.).
- Fixed-width integer types (`uint32_t`, `int32_t`, `uint64_t`) and `size_t`.
- Caller/callee ownership explicitly documented on every pointer parameter.
- Rust loads/links the C++ library behind a safe wrapper module containing the minimal required `unsafe` FFI block.

### 4.2 CMake Integration
- Standalone `native/cpp/CMakeLists.txt` targeting C++20 (`CMAKE_CXX_STANDARD 20`, warnings enabled).
- Builds a static or shared library into `build/cpp/` cleanly independently of Python.
- Verified in Phase 1 with a minimal `pyron_cpp_abi_version()` / diagnostic probe and C++ unit test.

---

## 5. Windows Toolchain Compatibility Risk (Tracked for Phase 1)

The host machine currently has:
- `uv` (`x86_64-pc-windows-msvc`) and CPython `3.13.17` (MSVC ABI)
- `rustc` default host `stable-x86_64-pc-windows-gnu` (MSYS2 UCRT64 `g++` / `clang++`)

**Mitigation plan for Phase 1:**
1. Test whether `uv run maturin develop` links cleanly against Python 3.13 with the installed GNU toolchain.
2. If MSVC import library mismatch or linker errors occur, either switch Rust to `stable-x86_64-pc-windows-msvc` (requires Visual Studio Build Tools) or document the exact required target/linker setup in `docs/installation/`.
3. Never mix C++ GNU objects and Rust MSVC objects in the same link unit; match the C++ compiler toolchain to the Rust target ABI.
