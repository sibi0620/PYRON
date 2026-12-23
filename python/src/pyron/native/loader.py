"""Loads the compiled Rust/PyO3 native extension (`pyron._native`)."""

from __future__ import annotations

from collections.abc import Sequence
from typing import Any

try:
    from pyron import _native
except ImportError as exc:
    raise ImportError(
        "PYRON native extension 'pyron._native' is not built or could not be loaded. "
        "Build it with: uv run maturin develop"
    ) from exc

# Re-exported native exceptions
PyronError = _native.PyronError
InvalidArgumentError = _native.InvalidArgumentError
ResourceNotFoundError = _native.ResourceNotFoundError
VersionMismatchError = _native.VersionMismatchError
EngineStateError = _native.EngineStateError

# Re-exported native handle, registry, and runtime types
ResourceHandle = _native.ResourceHandle
ResourceRegistry = _native.ResourceRegistry
FrameStep = _native.FrameStep
NativeEngine = _native.NativeEngine
NativeWindow = _native.NativeWindow
NativeInput = _native.NativeInput
NativeCamera2D = _native.NativeCamera2D
NativeDrawBatch2D = _native.NativeDrawBatch2D
NativeCamera3D = _native.NativeCamera3D
NativeMesh3D = _native.NativeMesh3D
NativeDrawBatch3D = _native.NativeDrawBatch3D
Entity = _native.Entity
NativeWorld = _native.NativeWorld
NativePhysicsWorld3D = _native.NativePhysicsWorld3D
NativeAudioMixer = _native.NativeAudioMixer
NativeSpriteAnimation = _native.NativeSpriteAnimation
NativeKeyframeTrack = _native.NativeKeyframeTrack
NativeUiContext = _native.NativeUiContext
NativeLanHost = _native.NativeLanHost
NativeLanClient = _native.NativeLanClient


init_window = _native.init_window
set_target_fps = _native.set_target_fps
window_should_close = _native.window_should_close
begin_frame = _native.begin_frame
clear_screen = _native.clear_screen
fill_rect = _native.fill_rect
draw_rect_outline = _native.draw_rect_outline
fill_circle_2d = _native.fill_circle_2d
draw_line_2d = _native.draw_line_2d
load_texture = _native.load_texture
draw_texture = _native.draw_texture
load_font = _native.load_font
unload_font = _native.unload_font
write_text = _native.write_text
measure_text = _native.measure_text
end_frame = _native.end_frame
close_window = _native.close_window
get_fps = _native.get_fps
get_frame_time = _native.get_frame_time
get_screen_width = _native.get_screen_width
get_screen_height = _native.get_screen_height
key_down = _native.key_down
key_pressed = _native.key_pressed
mouse_pos = _native.mouse_pos
mouse_down = _native.mouse_down
mouse_pressed = _native.mouse_pressed
load_wav_info = _native.load_wav_info
play_sound = _native.play_sound

aabb2d_intersects = _native.aabb2d_intersects
aabb2d_intersects_batch = _native.aabb2d_intersects_batch
count_aabb2d_intersections = _native.count_aabb2d_intersections
circle2d_intersects = _native.circle2d_intersects


def native_version() -> str:
    """Return the version string reported by the native Rust engine."""
    return str(_native.native_version())


def native_abi_version() -> int:
    """Return the native binding ABI version number."""
    return int(_native.native_abi_version())


def check_version_compatibility(python_version: str) -> None:
    """Raise VersionMismatchError if `python_version` is incompatible with the native module."""
    _native.check_version_compatibility(python_version)


def get_backend_info() -> dict[str, Any]:
    """Return diagnostic metadata about the compiled native backend."""
    return dict(_native.get_backend_info())


def probe_vulkan(*, request_validation: bool = True) -> dict[str, Any]:
    """Initialize Vulkan 1.3+, inspect the selected GPU's capabilities, and shut down cleanly."""
    return dict(_native.probe_vulkan(request_validation))


def probe_vulkan_buffers(
    payload: bytes,
    *,
    request_validation: bool = True,
) -> dict[str, Any]:
    """Allocate a Vulkan GPU buffer, upload/readback bytes, and verify zero-leak cleanup."""
    return dict(_native.probe_vulkan_buffers(list(payload), request_validation))


def run_vulkan_triangle(
    *,
    title: str = "PYRON Vulkan Demo",
    width: int = 1280,
    height: int = 720,
    vert_spirv_path: str | None = None,
    frag_spirv_path: str | None = None,
    request_validation: bool = True,
    max_frames: int | None = None,
) -> dict[str, Any]:
    """Open a real OS window (`winit`) and continuously present a Vulkan triangle."""
    return dict(
        _native.run_vulkan_triangle(
            title=title,
            width=width,
            height=height,
            vert_spirv_path=vert_spirv_path,
            frag_spirv_path=frag_spirv_path,
            request_validation=request_validation,
            max_frames=max_frames,
        )
    )


def run_vulkan_2d(
    on_frame: Any,
    *,
    title: str = "PYRON",
    width: int = 1280,
    height: int = 720,
    vert_spirv_path: str | None = None,
    frag_spirv_path: str | None = None,
    request_validation: bool = False,
    max_frames: int | None = None,
) -> dict[str, Any]:
    """Open a native `winit` + Vulkan 2D window and render batched GPU rectangles each frame."""
    return dict(
        _native.run_vulkan_2d(
            on_frame=on_frame,
            title=title,
            width=width,
            height=height,
            vert_spirv_path=vert_spirv_path,
            frag_spirv_path=frag_spirv_path,
            request_validation=request_validation,
            max_frames=max_frames,
        )
    )


def run_vulkan_3d(
    on_frame: Any,
    *,
    title: str = "PYRON 3D",
    width: int = 1280,
    height: int = 720,
    vert_spirv_path: str | None = None,
    frag_spirv_path: str | None = None,
    request_validation: bool = False,
    max_frames: int | None = None,
) -> dict[str, Any]:
    """Open a native `winit` + Vulkan 3D window with depth buffer and directional lighting."""
    return dict(
        _native.run_vulkan_3d(
            on_frame=on_frame,
            title=title,
            width=width,
            height=height,
            vert_spirv_path=vert_spirv_path,
            frag_spirv_path=frag_spirv_path,
            request_validation=request_validation,
            max_frames=max_frames,
        )
    )


def load_image_info(path: str) -> dict[str, Any]:
    """Decode an image (PNG/JPEG/BMP/TGA/WebP/HDR) via `pyron-assets` and return metadata."""
    return dict(_native.load_image_info(path))


def probe_vulkan_texture(path: str, *, request_validation: bool = False) -> dict[str, Any]:
    """Upload an image file to a real Vulkan `VkImage` + `VkSampler` and verify zero-leak cleanup."""
    return dict(_native.probe_vulkan_texture(path, request_validation=request_validation))


def load_model_info(path: str) -> dict[str, Any]:
    """Load a `.glb`, `.gltf`, or `.obj` 3D model and return mesh/material metadata."""
    return dict(_native.load_model_info(path))


def run_vulkan_model(
    path: str,
    *,
    title: str | None = None,
    width: int = 1280,
    height: int = 720,
    vert_spirv_path: str | None = None,
    frag_spirv_path: str | None = None,
    request_validation: bool = False,
    max_frames: int | None = None,
    color: tuple[float, float, float, float] = (0.85, 0.87, 0.92, 1.0),
) -> dict[str, Any]:
    """Open a native Vulkan 3D window viewing any Blender `.glb`, `.gltf`, or `.obj` model."""
    return dict(
        _native.run_vulkan_model(
            path=path,
            title=title,
            width=width,
            height=height,
            vert_spirv_path=vert_spirv_path,
            frag_spirv_path=frag_spirv_path,
            request_validation=request_validation,
            max_frames=max_frames,
            color=color,
        )
    )


def transform_points_2d(
    points: Sequence[tuple[float, float]],
    offset: tuple[float, float] = (0.0, 0.0),
    scale: tuple[float, float] = (1.0, 1.0),
) -> list[tuple[float, float]]:
    """Transform a batch of 2D points in native Rust using a fast C-API list path."""
    pts = points if isinstance(points, list) else list(points)
    return _native.transform_points_2d(pts, offset, scale)  # type: ignore[no-any-return]


transform_points_2d_buffer = _native.transform_points_2d_buffer


def sum_f32_buffer(buffer: Any) -> float:
    """Sum any Python buffer-protocol object containing float32 values natively."""
    return float(_native.sum_f32_buffer(buffer))


def shutdown() -> None:
    """Idempotently shut down the native binding runtime."""
    _native.shutdown()


def is_shutdown() -> bool:
    """Return True if `shutdown()` has been called."""
    return bool(_native.is_shutdown())
