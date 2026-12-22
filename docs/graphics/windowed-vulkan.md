# Windowed Vulkan Presentation (Milestone A)

This document describes PYRON's real OS windowed Vulkan 1.3+ presentation stack built with **`winit 0.30`**, **`ash 0.38`**, **`ash-window 0.13`**, and **`raw-window-handle 0.6`**.

## Architecture

| Module | Responsibility |
|---|---|
| `pyron-vulkan/src/instance.rs` | Loads `vulkan-1.dll`, creates a Vulkan 1.3 instance with required surface extensions and optional `VK_LAYER_KHRONOS_validation`. |
| `pyron-vulkan/src/surface.rs` | Creates and owns `VkSurfaceKHR` from a live `winit::window::Window`. |
| `pyron-vulkan/src/device.rs` | Scores GPUs, verifies `VK_KHR_swapchain` support, selects compatible graphics + present queue families, and creates the logical `VkDevice`. |
| `pyron-vulkan/src/swapchain.rs` | Creates `VkSwapchainKHR` (preferring `B8G8R8A8_SRGB` and `MAILBOX` with guaranteed `FIFO` fallback), image views, extent clamping, and clean recreation. |
| `pyron-vulkan/src/pipeline.rs` | Builds the render pass, graphics pipeline (dynamic viewport/scissor, compiled SPIR-V shaders), and per-image framebuffers. |
| `pyron-vulkan/src/presentation.rs` | Runs the `winit` `ApplicationHandler` loop with `MAX_FRAMES_IN_FLIGHT = 2`, per-frame `image_available` semaphores, per-swapchain-image `render_finished` semaphores, `in_flight` fences, resize/minimize handling, and strict reverse-order cleanup. |

## Synchronization & Ownership Rules
- `render_finished` semaphores are indexed by **swapchain image index** (not frame slot) to avoid semaphore reuse while presentation holds an image.
- Zero-sized windows (minimized) skip swapchain recreation and rendering cleanly until restored.
- `cleanup()` calls `device_wait_idle()` and destroys all child handles before `pipeline`, `swapchain`, `device`, `surface`, and `instance`.

## Running the Demo

```powershell
# Compile GLSL shaders (if not already compiled)
uv run --no-sync python tools/compile_shaders.py

# Interactive live window (close window to exit)
uv run --no-sync python examples/graphics/vulkan_triangle.py

# Automated smoke run (present 15 frames and exit cleanly)
uv run --no-sync python examples/graphics/vulkan_triangle.py --frames 15
```
