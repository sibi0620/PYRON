# ADR-0003: Vulkan 1.3+ Backend (`ash`) and GLSL → SPIR-V Pipeline

- **Status:** Accepted
- **Date:** 2026-12-22
- **Phase:** 0

## Context
PYRON requires a modern, cross-platform, explicit GPU API capable of 2D batching, 3D PBR rendering, compute shaders, and fine-grained memory/synchronization control.

## Decision
- Use **Vulkan 1.3+** as the primary graphics backend, accessed from Rust via **`ash`**.
- Treat optional Vulkan features (bindless descriptors, async compute, MSAA levels, presentation modes) as capability-detected.
- Author shaders in **GLSL** under `shaders/` and compile to **SPIR-V**. Support `glslc` (from Vulkan SDK) when present and evaluate pure-Rust **`naga`** as a fallback compiler in Phase 5.
- Enable Khronos validation layers in development builds when installed.

## Consequences
- **Positive:** Full control over modern Vulkan 1.3 features (dynamic rendering, sync2, timeline semaphores) without heavy abstraction overhead.
- **Positive:** Host GPU (`Intel(R) UHD Graphics`) supports Vulkan `1.4.323`, exceeding the 1.3 baseline.
- **Negative:** Higher initial implementation complexity than OpenGL; mitigated by implementing a minimal, validated triangle milestone in Phase 5 before expanding.
- **Gap to close by Phase 5:** `VULKAN_SDK` and `glslc` are not currently installed on the host machine.
