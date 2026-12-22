# Vulkan 1.3+ Rendering Architecture

This document defines the target rendering architecture for PYRON's `pyron-vulkan`, `pyron-renderer`, `pyron-2d`, and `pyron-3d` crates. Implementation begins in **Phase 5** (Vulkan foundation).

---

## 1. Design Goals

1. **Vulkan 1.3+ baseline** with capability detection for optional extensions.
2. **Correctness first:** explicit synchronization, validation layers in debug builds, zero validation errors on shutdown.
3. **High throughput for 2D & 3D:** batched sprite/primitive rendering, GPU instancing, minimal pipeline/descriptor churn.
4. **Clean beginner abstraction:** Python users never touch `VkDevice`, barriers, or command buffers unless using advanced APIs.

---

## 2. Device & Capability Selection

During instance/device creation (`pyron-vulkan`):
- Enumerate physical devices and score discrete GPUs > integrated GPUs > software adapters.
- Verify baseline Vulkan 1.3 support (host baseline `Intel(R) UHD Graphics` reports `1.4.323`, exceeding 1.3).
- Detect and record a `DeviceCapabilities` struct for:
  - Dynamic rendering (`VK_KHR_dynamic_rendering` / core 1.3)
  - Synchronization2 (`VK_KHR_synchronization2` / core 1.3)
  - Timeline semaphores (core 1.2)
  - Descriptor indexing / bindless textures (core 1.2 feature flags)
  - Dedicated transfer / async compute queue families
  - Swapchain presentation modes (prefer `MAILBOX` when VSync is off if supported; fallback `FIFO`)
  - Anisotropic filtering & MSAA sample counts
- **Rule:** Optional features are never enabled unconditionally.

---

## 3. Core Vulkan Subsystems (`pyron-vulkan`)

| Module | Responsibility |
|---|---|
| `instance.rs` | Instance creation, required surface extensions, optional validation layers |
| `validation.rs` | Debug utils messenger forwarding Vulkan messages into `tracing` |
| `surface.rs` | `raw-window-handle` / `winit` platform surface creation |
| `device.rs` | Physical device scoring, queue family selection, logical device & queues |
| `swapchain.rs` | Swapchain creation, image views, resize/out-of-date recreation |
| `memory.rs` | GPU memory allocation tracking and staging buffer uploads |
| `buffer.rs` / `texture.rs` | Typed vertex, index, uniform, storage buffers and sampled images |
| `descriptor.rs` | Descriptor set layouts, pools, caching |
| `pipeline.rs` | Pipeline layout and graphics/compute pipeline creation |
| `command.rs` | Per-frame command pools and primary/secondary command buffers |
| `sync.rs` | Per-frame-in-flight semaphores, fences, and barriers (Sync2) |

---

## 4. Frame Synchronization & Lifetime

- Use **2 frames in flight** by default (`MAX_FRAMES_IN_FLIGHT = 2`).
- Each frame slot owns:
  - Command pool / command buffer
  - `image_available` binary semaphore
  - `render_finished` binary semaphore (per swapchain image or properly reset)
  - `in_flight` fence (signaled on creation)
  - Deferred deletion list for GPU resources retired during that frame
- On shutdown, call `device_wait_idle()` before destroying swapchain, pipelines, buffers, textures, allocators, device, surface, debug messenger, and instance in strict reverse creation order.

---

## 5. Shader Pipeline

- Source shaders live under `shaders/` (`2d/`, `3d/`, `compute/`, `postprocess/`, `common/`) authored in **GLSL**.
- Compiled to **SPIR-V** into `shaders/compiled/` (or embedded/compiled at build time).
- **Compilation strategy:**
  - Because `glslc` / `glslangValidator` are not pre-installed on all developer machines (including the current Windows host), Phase 5 will evaluate `naga` (pure-Rust GLSL→SPIR-V) and optional `glslc` via `tools/compile_shaders.py` so contributors do not face fragile SDK requirements.
  - LunarG Vulkan SDK remains recommended for `VK_LAYER_KHRONOS_validation` during development.

---

## 6. High-Level Renderer Progression

- **Phase 5:** Window → Vulkan init → swapchain → clear → triangle → colored rectangle → resize → clean shutdown.
- **Phase 6:** Buffers, textures, samplers, descriptors, staging uploads, deferred destruction.
- **Phase 7 (2D):** Batched primitive & sprite renderer, texture atlases, `Camera2D`, font atlas text rendering, scissor clipping, layers.
- **Phase 8 (3D):** Perspective/ortho `Camera3D`, meshes, OBJ/glTF 2.0/GLB, materials, directional/point/spot lighting, basic shadow map, depth testing, face culling, skybox.
- **Phase 13 (Advanced):** Render graph, PBR metallic-roughness, cascaded shadows, HDR + tone mapping, bloom, compute particles, optional GPU culling & bindless descriptors.
