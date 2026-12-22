# PYRON

**Create Worlds. Simply.**

Open-source, high-performance Python game development framework powered by a Rust-first native engine, selective C++20 modules (C ABI), and a Vulkan 1.3+ backend.

## Architecture & Docs
- [Documentation Hub](docs/index.md)
- [Architecture Overview](docs/architecture/overview.md)
- [Native Engine & `uv` Binding Design](docs/architecture/native-design.md)
- [Vulkan 1.3+ Rendering Architecture](docs/architecture/rendering.md)
- [Roadmap](ROADMAP.md) | [Changelog](CHANGELOG.md)

## Quick Start (with `uv`)

```powershell
# 1. Install dev tools (maturin, pytest, ruff) into .venv
uv sync --dev --no-install-project

# 2. Build & install the native Rust extension
uv run --no-sync maturin develop

# 3. Run Python tests & lint
uv run --no-sync pytest
uv run --no-sync ruff check python/src tests/python tools benchmarks examples

# 4. Run Rust tests & C++20 ABI test
cargo test --workspace --exclude pyron-python
cmake -S native/cpp -B build/cpp -G Ninja
cmake --build build/cpp
ctest --test-dir build/cpp --output-on-failure

# 5. Compile GLSL shaders to SPIR-V (requires LunarG Vulkan SDK)
uv run --no-sync python tools/compile_shaders.py
```

## Examples

```powershell
uv run --no-sync python examples/getting_started/hello_pyron.py
uv run --no-sync python examples/2d/basic_drawing.py
uv run --no-sync python examples/3d/scene_demo.py
```
