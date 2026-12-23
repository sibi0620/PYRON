//! PyO3 extension module (`pyron._native`) exposing PYRON's native Rust engine to Python.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use pyo3::buffer::PyBuffer;
use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use pyron_2d::{Camera2D, Color, DrawBatch2D, DrawCommand2D};
use pyron_3d::{Camera3D, DrawBatch3D, DrawCommand3D, Mesh3D, Projection3D};
use pyron_animation::{KeyframeTrack, SpriteAnimation};
use pyron_audio::AudioMixer;
use pyron_core::batch;
use pyron_core::config::EngineConfig;
use pyron_core::engine::Engine;
use pyron_core::error::PyronError as CoreError;
use pyron_core::events::EngineEvent;
use pyron_core::handle::{HandleArena, ResourceHandle as CoreHandle};
use pyron_ecs::{Entity as CoreEntity, Transform, World};
use pyron_input::InputState;
use pyron_network::{LanClient, LanHost, NetMessage};
use pyron_physics::{BodyType, PhysicsWorld3D};
use pyron_ui::{UiContext, UiInput, UiTheme};
use pyron_window::{WindowConfig, WindowState};

// Structured Python exception hierarchy mapped from `pyron_core::PyronError`.
create_exception!(_native, PyronError, PyException);
create_exception!(_native, InvalidArgumentError, PyronError);
create_exception!(_native, ResourceNotFoundError, PyronError);
create_exception!(_native, VersionMismatchError, PyronError);
create_exception!(_native, EngineStateError, PyronError);

static SHUTDOWN_FLAG: AtomicBool = AtomicBool::new(false);

type EventTuple = (String, Option<u32>, Option<u32>, Option<String>);

fn map_err(err: CoreError) -> PyErr {
    let msg = err.to_string();
    match err {
        CoreError::InvalidArgument(_) => InvalidArgumentError::new_err(msg),
        CoreError::NotFound(_) => ResourceNotFoundError::new_err(msg),
        CoreError::VersionMismatch { .. } => VersionMismatchError::new_err(msg),
        CoreError::AlreadyShutdown => EngineStateError::new_err(msg),
        CoreError::Internal(_) => PyronError::new_err(msg),
    }
}

/// Opaque generational handle referencing a native PYRON resource.
#[pyclass(name = "ResourceHandle", frozen, eq, hash)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PyResourceHandle {
    inner: CoreHandle,
}

#[pymethods]
impl PyResourceHandle {
    #[getter]
    fn slot(&self) -> u32 {
        self.inner.slot()
    }

    #[getter]
    fn generation(&self) -> u32 {
        self.inner.generation()
    }

    #[getter]
    fn kind(&self) -> u16 {
        self.inner.kind()
    }

    fn __repr__(&self) -> String {
        format!(
            "ResourceHandle(slot={}, generation={}, kind={})",
            self.inner.slot(),
            self.inner.generation(),
            self.inner.kind()
        )
    }
}

/// Thread-safe generational registry for opaque named native resources.
#[pyclass(name = "ResourceRegistry")]
struct PyResourceRegistry {
    arena: Mutex<HandleArena<String>>,
    closed: AtomicBool,
}

#[pymethods]
impl PyResourceRegistry {
    #[new]
    #[pyo3(signature = (kind = 1))]
    fn new(kind: u16) -> Self {
        Self {
            arena: Mutex::new(HandleArena::new(kind)),
            closed: AtomicBool::new(false),
        }
    }

    fn insert(&self, label: String) -> PyResult<PyResourceHandle> {
        self.ensure_open()?;
        let mut arena = self
            .arena
            .lock()
            .map_err(|_| PyronError::new_err("registry lock poisoned"))?;
        let handle = arena.insert(label).map_err(map_err)?;
        Ok(PyResourceHandle { inner: handle })
    }

    fn get(&self, handle: PyResourceHandle) -> PyResult<String> {
        self.ensure_open()?;
        let arena = self
            .arena
            .lock()
            .map_err(|_| PyronError::new_err("registry lock poisoned"))?;
        arena.get(handle.inner).cloned().map_err(map_err)
    }

    fn remove(&self, handle: PyResourceHandle) -> PyResult<String> {
        self.ensure_open()?;
        let mut arena = self
            .arena
            .lock()
            .map_err(|_| PyronError::new_err("registry lock poisoned"))?;
        arena.remove(handle.inner).map_err(map_err)
    }

    fn __len__(&self) -> PyResult<usize> {
        let arena = self
            .arena
            .lock()
            .map_err(|_| PyronError::new_err("registry lock poisoned"))?;
        Ok(arena.len())
    }

    fn clear(&self) -> PyResult<()> {
        let mut arena = self
            .arena
            .lock()
            .map_err(|_| PyronError::new_err("registry lock poisoned"))?;
        arena.clear();
        Ok(())
    }

    fn shutdown(&self) -> PyResult<()> {
        self.closed.store(true, Ordering::SeqCst);
        self.clear()
    }

    #[getter]
    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }
}

impl PyResourceRegistry {
    fn ensure_open(&self) -> PyResult<()> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(map_err(CoreError::AlreadyShutdown));
        }
        Ok(())
    }
}

/// Timing snapshot returned by `Engine.tick()` / `Engine.tick_with_dt()`.
#[pyclass(name = "FrameStep", frozen)]
#[derive(Debug, Clone, Copy)]
struct PyFrameStep {
    #[pyo3(get)]
    frame_index: u64,
    #[pyo3(get)]
    delta_time: f64,
    #[pyo3(get)]
    elapsed_time: f64,
    #[pyo3(get)]
    fixed_steps: u32,
    #[pyo3(get)]
    fixed_dt: f64,
    #[pyo3(get)]
    alpha: f64,
    #[pyo3(get)]
    fps: f64,
}

/// Native core engine runtime managing lifecycle, frame timing, events, and resources.
#[pyclass(name = "NativeEngine")]
struct PyNativeEngine {
    inner: Mutex<Engine>,
}

#[pymethods]
impl PyNativeEngine {
    #[new]
    #[pyo3(signature = (
        title = "PYRON",
        width = 1280,
        height = 720,
        vsync = true,
        fixed_timestep = 1.0 / 60.0,
        max_delta_time = 0.25,
        target_fps = None
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        title: &str,
        width: u32,
        height: u32,
        vsync: bool,
        fixed_timestep: f64,
        max_delta_time: f64,
        target_fps: Option<u32>,
    ) -> PyResult<Self> {
        let cfg = EngineConfig {
            title: title.to_string(),
            width,
            height,
            vsync,
            fixed_timestep,
            max_delta_time,
            target_fps,
        };
        let engine = Engine::new(cfg).map_err(map_err)?;
        Ok(Self {
            inner: Mutex::new(engine),
        })
    }

    #[getter]
    fn title(&self) -> PyResult<String> {
        Ok(self.lock()?.config().title.clone())
    }

    #[getter]
    fn width(&self) -> PyResult<u32> {
        Ok(self.lock()?.config().width)
    }

    #[getter]
    fn height(&self) -> PyResult<u32> {
        Ok(self.lock()?.config().height)
    }

    #[getter]
    fn vsync(&self) -> PyResult<bool> {
        Ok(self.lock()?.config().vsync)
    }

    #[getter]
    fn state(&self) -> PyResult<&'static str> {
        Ok(self.lock()?.state().as_str())
    }

    #[getter]
    fn should_close(&self) -> PyResult<bool> {
        Ok(self.lock()?.should_close())
    }

    #[getter]
    fn frame_count(&self) -> PyResult<u64> {
        Ok(self.lock()?.frame_count())
    }

    #[getter]
    fn elapsed_time(&self) -> PyResult<f64> {
        Ok(self.lock()?.elapsed_time())
    }

    #[getter]
    fn delta_time(&self) -> PyResult<f64> {
        Ok(self.lock()?.delta_time())
    }

    #[getter]
    fn fps(&self) -> PyResult<f64> {
        Ok(self.lock()?.fps())
    }

    fn start(&self) -> PyResult<()> {
        self.lock()?.start().map_err(map_err)
    }

    fn stop(&self) -> PyResult<()> {
        self.lock()?.stop().map_err(map_err)
    }

    fn request_close(&self) -> PyResult<()> {
        self.lock()?.request_close();
        Ok(())
    }

    fn tick(&self) -> PyResult<PyFrameStep> {
        let step = self.lock()?.tick().map_err(map_err)?;
        Ok(PyFrameStep {
            frame_index: step.frame_index,
            delta_time: step.delta_time,
            elapsed_time: step.elapsed_time,
            fixed_steps: step.fixed_steps,
            fixed_dt: step.fixed_dt,
            alpha: step.alpha,
            fps: step.fps,
        })
    }

    fn tick_with_dt(&self, dt: f64) -> PyResult<PyFrameStep> {
        let step = self.lock()?.tick_with_dt(dt).map_err(map_err)?;
        Ok(PyFrameStep {
            frame_index: step.frame_index,
            delta_time: step.delta_time,
            elapsed_time: step.elapsed_time,
            fixed_steps: step.fixed_steps,
            fixed_dt: step.fixed_dt,
            alpha: step.alpha,
            fps: step.fps,
        })
    }

    fn push_resize_event(&self, width: u32, height: u32) -> PyResult<()> {
        self.lock()?
            .push_event(EngineEvent::Resized { width, height });
        Ok(())
    }

    fn push_custom_event(&self, payload: String) -> PyResult<()> {
        self.lock()?.push_event(EngineEvent::Custom(payload));
        Ok(())
    }

    fn drain_events(&self) -> PyResult<Vec<EventTuple>> {
        let events = self.lock()?.drain_events();
        Ok(events
            .into_iter()
            .map(|ev| match ev {
                EngineEvent::Quit => ("quit".to_string(), None, None, None),
                EngineEvent::Resized { width, height } => {
                    ("resized".to_string(), Some(width), Some(height), None)
                }
                EngineEvent::Custom(msg) => ("custom".to_string(), None, None, Some(msg)),
            })
            .collect())
    }

    fn register_resource(&self, label: String) -> PyResult<PyResourceHandle> {
        let handle = self.lock()?.register_resource(label).map_err(map_err)?;
        Ok(PyResourceHandle { inner: handle })
    }

    fn get_resource(&self, handle: PyResourceHandle) -> PyResult<String> {
        self.lock()?
            .get_resource(handle.inner)
            .map(str::to_string)
            .map_err(map_err)
    }

    fn resource_count(&self) -> PyResult<usize> {
        Ok(self.lock()?.resource_count())
    }

    fn shutdown(&self) -> PyResult<()> {
        self.lock()?.shutdown();
        Ok(())
    }
}

impl PyNativeEngine {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, Engine>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("engine lock poisoned"))
    }
}

/// Platform-independent native window state wrapper.
#[pyclass(name = "NativeWindow")]
struct PyNativeWindow {
    inner: Mutex<WindowState>,
}

#[pymethods]
impl PyNativeWindow {
    #[new]
    #[pyo3(signature = (
        title = "PYRON",
        width = 1280,
        height = 720,
        fullscreen = false,
        resizable = true,
        vsync = true,
        scale_factor = 1.0
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        title: &str,
        width: u32,
        height: u32,
        fullscreen: bool,
        resizable: bool,
        vsync: bool,
        scale_factor: f64,
    ) -> PyResult<Self> {
        let cfg = WindowConfig {
            title: title.to_string(),
            width,
            height,
            fullscreen,
            resizable,
            vsync,
            scale_factor,
            position: None,
        };
        let state = WindowState::new(cfg).map_err(map_err)?;
        Ok(Self {
            inner: Mutex::new(state),
        })
    }

    #[getter]
    fn title(&self) -> PyResult<String> {
        Ok(self.lock()?.title().to_string())
    }

    fn set_title(&self, title: String) -> PyResult<()> {
        self.lock()?.set_title(title).map_err(map_err)
    }

    fn size(&self) -> PyResult<(u32, u32)> {
        Ok(self.lock()?.size())
    }

    fn physical_size(&self) -> PyResult<(u32, u32)> {
        Ok(self.lock()?.physical_size())
    }

    fn resize(&self, width: u32, height: u32) -> PyResult<()> {
        self.lock()?.resize(width, height).map_err(map_err)
    }

    #[getter]
    fn fullscreen(&self) -> PyResult<bool> {
        Ok(self.lock()?.is_fullscreen())
    }

    fn set_fullscreen(&self, fullscreen: bool) -> PyResult<()> {
        self.lock()?.set_fullscreen(fullscreen);
        Ok(())
    }

    #[getter]
    fn vsync(&self) -> PyResult<bool> {
        Ok(self.lock()?.is_vsync())
    }

    fn set_vsync(&self, vsync: bool) -> PyResult<()> {
        self.lock()?.set_vsync(vsync);
        Ok(())
    }

    #[getter]
    fn scale_factor(&self) -> PyResult<f64> {
        Ok(self.lock()?.scale_factor())
    }

    fn set_scale_factor(&self, scale_factor: f64) -> PyResult<()> {
        self.lock()?.set_scale_factor(scale_factor).map_err(map_err)
    }

    fn position(&self) -> PyResult<Option<(i32, i32)>> {
        Ok(self.lock()?.position())
    }

    fn set_position(&self, x: i32, y: i32) -> PyResult<()> {
        self.lock()?.set_position(x, y);
        Ok(())
    }

    #[getter]
    fn is_open(&self) -> PyResult<bool> {
        Ok(self.lock()?.is_open())
    }

    fn close(&self) -> PyResult<()> {
        self.lock()?.close();
        Ok(())
    }
}

impl PyNativeWindow {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, WindowState>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("window lock poisoned"))
    }
}

/// Thread-safe native input state wrapper.
#[pyclass(name = "NativeInput")]
struct PyNativeInput {
    inner: Mutex<InputState>,
}

#[pymethods]
impl PyNativeInput {
    #[new]
    fn new() -> Self {
        Self {
            inner: Mutex::new(InputState::new()),
        }
    }

    fn begin_frame(&self) -> PyResult<()> {
        self.lock()?.begin_frame();
        Ok(())
    }

    fn set_key(&self, key: u32, is_down: bool) -> PyResult<()> {
        self.lock()?.set_key(key, is_down);
        Ok(())
    }

    fn is_key_down(&self, key: u32) -> PyResult<bool> {
        Ok(self.lock()?.is_key_down(key))
    }

    fn is_key_pressed(&self, key: u32) -> PyResult<bool> {
        Ok(self.lock()?.is_key_pressed(key))
    }

    fn is_key_released(&self, key: u32) -> PyResult<bool> {
        Ok(self.lock()?.is_key_released(key))
    }

    fn set_mouse_button(&self, button: u32, is_down: bool) -> PyResult<()> {
        self.lock()?.set_mouse_button(button, is_down);
        Ok(())
    }

    fn is_mouse_button_down(&self, button: u32) -> PyResult<bool> {
        Ok(self.lock()?.is_mouse_button_down(button))
    }

    fn is_mouse_button_pressed(&self, button: u32) -> PyResult<bool> {
        Ok(self.lock()?.is_mouse_button_pressed(button))
    }

    fn is_mouse_button_released(&self, button: u32) -> PyResult<bool> {
        Ok(self.lock()?.is_mouse_button_released(button))
    }

    fn set_mouse_position(&self, x: f32, y: f32) -> PyResult<()> {
        self.lock()?.set_mouse_position(x, y);
        Ok(())
    }

    fn mouse_position(&self) -> PyResult<(f32, f32)> {
        Ok(self.lock()?.mouse_position())
    }

    fn add_scroll(&self, dx: f32, dy: f32) -> PyResult<()> {
        self.lock()?.add_scroll(dx, dy);
        Ok(())
    }

    fn scroll_delta(&self) -> PyResult<(f32, f32)> {
        Ok(self.lock()?.scroll_delta())
    }

    fn bind_action(&self, action: String, keys: Vec<u32>) -> PyResult<()> {
        self.lock()?.bind_action(action, keys);
        Ok(())
    }

    fn is_action_down(&self, action: &str) -> PyResult<bool> {
        Ok(self.lock()?.is_action_down(action))
    }

    fn is_action_pressed(&self, action: &str) -> PyResult<bool> {
        Ok(self.lock()?.is_action_pressed(action))
    }

    fn clear(&self) -> PyResult<()> {
        self.lock()?.clear();
        Ok(())
    }
}

impl PyNativeInput {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, InputState>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("input lock poisoned"))
    }
}

/// Native 2D orthographic camera mirroring raylib's `Camera2D`.
#[pyclass(name = "NativeCamera2D")]
#[derive(Debug, Clone, Copy)]
struct PyNativeCamera2D {
    inner: Camera2D,
}

#[pymethods]
impl PyNativeCamera2D {
    #[new]
    #[pyo3(signature = (
        target = (0.0, 0.0),
        offset = (0.0, 0.0),
        rotation_deg = 0.0,
        zoom = 1.0
    ))]
    fn new(target: (f32, f32), offset: (f32, f32), rotation_deg: f32, zoom: f32) -> Self {
        Self {
            inner: Camera2D {
                target,
                offset,
                rotation_deg,
                zoom,
            },
        }
    }

    #[getter]
    fn target(&self) -> (f32, f32) {
        self.inner.target
    }

    #[setter]
    fn set_target(&mut self, value: (f32, f32)) {
        self.inner.target = value;
    }

    #[getter]
    fn offset(&self) -> (f32, f32) {
        self.inner.offset
    }

    #[setter]
    fn set_offset(&mut self, value: (f32, f32)) {
        self.inner.offset = value;
    }

    #[getter]
    fn rotation_deg(&self) -> f32 {
        self.inner.rotation_deg
    }

    #[setter]
    fn set_rotation_deg(&mut self, value: f32) {
        self.inner.rotation_deg = value;
    }

    #[getter]
    fn zoom(&self) -> f32 {
        self.inner.zoom
    }

    #[setter]
    fn set_zoom(&mut self, value: f32) {
        self.inner.zoom = value;
    }

    fn world_to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        self.inner.world_to_screen(x, y)
    }

    fn screen_to_world(&self, x: f32, y: f32) -> (f32, f32) {
        self.inner.screen_to_world(x, y)
    }
}

/// Thread-safe batched 2D draw command recorder.
#[pyclass(name = "NativeDrawBatch2D")]
struct PyNativeDrawBatch2D {
    inner: Mutex<DrawBatch2D>,
}

fn color_from_tuple(c: (u8, u8, u8, u8)) -> Color {
    Color::from_rgba8(c.0, c.1, c.2, c.3)
}

#[pymethods]
impl PyNativeDrawBatch2D {
    #[new]
    fn new() -> Self {
        Self {
            inner: Mutex::new(DrawBatch2D::new()),
        }
    }

    fn begin_frame(&self) -> PyResult<()> {
        self.lock()?.begin_frame();
        Ok(())
    }

    fn clear_background(&self, color: (u8, u8, u8, u8)) -> PyResult<()> {
        self.lock()?.set_clear_color(color_from_tuple(color));
        Ok(())
    }

    fn clear_color(&self) -> PyResult<Option<[f32; 4]>> {
        Ok(self.lock()?.clear_color().map(Color::to_array))
    }

    #[pyo3(signature = (x1, y1, x2, y2, color, thickness = 1.0, layer = 0))]
    #[allow(clippy::too_many_arguments)]
    fn draw_line(
        &self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: (u8, u8, u8, u8),
        thickness: f32,
        layer: i32,
    ) -> PyResult<()> {
        self.lock()?.push(
            layer,
            DrawCommand2D::Line {
                x1,
                y1,
                x2,
                y2,
                thickness,
                color: color_from_tuple(color),
            },
        );
        Ok(())
    }

    #[pyo3(signature = (x, y, width, height, color, layer = 0))]
    #[allow(clippy::too_many_arguments)]
    fn draw_rectangle(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: (u8, u8, u8, u8),
        layer: i32,
    ) -> PyResult<()> {
        self.lock()?.push(
            layer,
            DrawCommand2D::Rectangle {
                x,
                y,
                width,
                height,
                color: color_from_tuple(color),
            },
        );
        Ok(())
    }

    #[pyo3(signature = (cx, cy, radius, color, layer = 0))]
    fn draw_circle(
        &self,
        cx: f32,
        cy: f32,
        radius: f32,
        color: (u8, u8, u8, u8),
        layer: i32,
    ) -> PyResult<()> {
        self.lock()?.push(
            layer,
            DrawCommand2D::Circle {
                cx,
                cy,
                radius,
                color: color_from_tuple(color),
            },
        );
        Ok(())
    }

    #[pyo3(signature = (p1, p2, p3, color, layer = 0))]
    fn draw_triangle(
        &self,
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        color: (u8, u8, u8, u8),
        layer: i32,
    ) -> PyResult<()> {
        self.lock()?.push(
            layer,
            DrawCommand2D::Triangle {
                p1,
                p2,
                p3,
                color: color_from_tuple(color),
            },
        );
        Ok(())
    }

    #[pyo3(signature = (text, x, y, font_size, color, layer = 0))]
    fn draw_text(
        &self,
        text: String,
        x: f32,
        y: f32,
        font_size: f32,
        color: (u8, u8, u8, u8),
        layer: i32,
    ) -> PyResult<()> {
        self.lock()?.push(
            layer,
            DrawCommand2D::Text {
                text,
                x,
                y,
                font_size,
                color: color_from_tuple(color),
            },
        );
        Ok(())
    }

    fn sort_by_layer(&self) -> PyResult<()> {
        self.lock()?.sort_by_layer();
        Ok(())
    }

    fn __len__(&self) -> PyResult<usize> {
        Ok(self.lock()?.len())
    }

    fn estimated_vertex_count(&self) -> PyResult<usize> {
        Ok(self.lock()?.estimated_vertex_count())
    }

    fn command_kinds(&self) -> PyResult<Vec<(&'static str, i32)>> {
        let guard = self.lock()?;
        Ok(guard
            .commands()
            .iter()
            .map(|entry| {
                let kind = match entry.command {
                    DrawCommand2D::Line { .. } => "line",
                    DrawCommand2D::Rectangle { .. } => "rectangle",
                    DrawCommand2D::Circle { .. } => "circle",
                    DrawCommand2D::Triangle { .. } => "triangle",
                    DrawCommand2D::Text { .. } => "text",
                };
                (kind, entry.layer)
            })
            .collect())
    }
}

impl PyNativeDrawBatch2D {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, DrawBatch2D>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("draw batch lock poisoned"))
    }
}

/// Native 3D camera supporting perspective and orthographic projections.
#[pyclass(name = "NativeCamera3D")]
#[derive(Debug, Clone, Copy)]
struct PyNativeCamera3D {
    inner: Camera3D,
}

#[pymethods]
impl PyNativeCamera3D {
    #[new]
    #[pyo3(signature = (
        position = (5.0, 5.0, 5.0),
        target = (0.0, 0.0, 0.0),
        up = (0.0, 1.0, 0.0),
        fovy_deg = 60.0,
        aspect = 16.0 / 9.0,
        near = 0.1,
        far = 1000.0,
        projection = "perspective"
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        position: (f32, f32, f32),
        target: (f32, f32, f32),
        up: (f32, f32, f32),
        fovy_deg: f32,
        aspect: f32,
        near: f32,
        far: f32,
        projection: &str,
    ) -> PyResult<Self> {
        let proj = match projection {
            "perspective" => Projection3D::Perspective,
            "orthographic" => Projection3D::Orthographic,
            _ => {
                return Err(InvalidArgumentError::new_err(format!(
                    "unknown projection '{projection}', expected 'perspective' or 'orthographic'"
                )));
            }
        };
        Ok(Self {
            inner: Camera3D {
                position: [position.0, position.1, position.2],
                target: [target.0, target.1, target.2],
                up: [up.0, up.1, up.2],
                fovy_deg,
                aspect,
                near,
                far,
                projection: proj,
            },
        })
    }

    fn view_matrix(&self) -> [f32; 16] {
        self.inner.view_matrix().to_cols_array()
    }

    fn projection_matrix(&self) -> [f32; 16] {
        self.inner.projection_matrix().to_cols_array()
    }

    fn view_projection_matrix(&self) -> [f32; 16] {
        self.inner.view_projection_matrix().to_cols_array()
    }
}

/// Native procedural 3D mesh container.
#[pyclass(name = "NativeMesh3D")]
#[derive(Debug, Clone)]
struct PyNativeMesh3D {
    inner: Mesh3D,
}

#[pymethods]
impl PyNativeMesh3D {
    #[staticmethod]
    #[pyo3(signature = (size = (1.0, 1.0, 1.0)))]
    fn cube(size: (f32, f32, f32)) -> Self {
        Self {
            inner: Mesh3D::cube([size.0, size.1, size.2]),
        }
    }

    #[staticmethod]
    #[pyo3(signature = (width = 1.0, depth = 1.0))]
    fn plane(width: f32, depth: f32) -> Self {
        Self {
            inner: Mesh3D::plane(width, depth),
        }
    }

    #[staticmethod]
    #[pyo3(signature = (radius = 1.0, segments = 16, rings = 8))]
    fn uv_sphere(radius: f32, segments: u32, rings: u32) -> Self {
        Self {
            inner: Mesh3D::uv_sphere(radius, segments, rings),
        }
    }

    #[getter]
    fn vertex_count(&self) -> usize {
        self.inner.vertex_count()
    }

    #[getter]
    fn triangle_count(&self) -> usize {
        self.inner.triangle_count()
    }
}

/// Thread-safe 3D draw command batch recorder.
#[pyclass(name = "NativeDrawBatch3D")]
struct PyNativeDrawBatch3D {
    inner: Mutex<DrawBatch3D>,
}

#[pymethods]
impl PyNativeDrawBatch3D {
    #[new]
    fn new() -> Self {
        Self {
            inner: Mutex::new(DrawBatch3D::new()),
        }
    }

    fn begin(&self, camera: PyNativeCamera3D) -> PyResult<()> {
        self.lock()?.begin(camera.inner);
        Ok(())
    }

    fn end(&self) -> PyResult<()> {
        self.lock()?.end();
        Ok(())
    }

    fn is_active(&self) -> PyResult<bool> {
        Ok(self.lock()?.active_camera().is_some())
    }

    fn draw_cube(
        &self,
        position: (f32, f32, f32),
        size: (f32, f32, f32),
        color: (u8, u8, u8, u8),
    ) -> PyResult<()> {
        self.lock()?.push(DrawCommand3D::Cube {
            position: [position.0, position.1, position.2],
            size: [size.0, size.1, size.2],
            color: color_from_tuple(color),
        });
        Ok(())
    }

    fn draw_grid(&self, slices: u32, spacing: f32) -> PyResult<()> {
        self.lock()?.push(DrawCommand3D::Grid { slices, spacing });
        Ok(())
    }

    fn __len__(&self) -> PyResult<usize> {
        Ok(self.lock()?.len())
    }

    fn command_kinds(&self) -> PyResult<Vec<&'static str>> {
        let guard = self.lock()?;
        Ok(guard
            .commands()
            .iter()
            .map(|cmd| match cmd {
                DrawCommand3D::Cube { .. } => "cube",
                DrawCommand3D::Grid { .. } => "grid",
            })
            .collect())
    }
}

impl PyNativeDrawBatch3D {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, DrawBatch3D>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("3D draw batch lock poisoned"))
    }
}

/// Opaque generational ECS entity handle.
#[pyclass(name = "Entity", frozen, eq, hash)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PyEntity {
    inner: CoreEntity,
}

#[pymethods]
impl PyEntity {
    #[getter]
    fn index(&self) -> u32 {
        self.inner.index
    }

    #[getter]
    fn generation(&self) -> u32 {
        self.inner.generation
    }

    fn __repr__(&self) -> String {
        format!(
            "Entity(index={}, generation={})",
            self.inner.index, self.inner.generation
        )
    }
}

/// Thread-safe native ECS world backing `pyron.Scene`.
#[pyclass(name = "NativeWorld")]
struct PyNativeWorld {
    inner: Mutex<World>,
}

#[pymethods]
impl PyNativeWorld {
    #[new]
    fn new() -> Self {
        Self {
            inner: Mutex::new(World::new()),
        }
    }

    #[pyo3(signature = (tag = None))]
    fn spawn(&self, tag: Option<String>) -> PyResult<PyEntity> {
        let entity = self.lock()?.spawn(tag);
        Ok(PyEntity { inner: entity })
    }

    fn despawn(&self, entity: PyEntity) -> PyResult<()> {
        self.lock()?.despawn(entity.inner).map_err(map_err)
    }

    fn is_alive(&self, entity: PyEntity) -> PyResult<bool> {
        Ok(self.lock()?.is_alive(entity.inner))
    }

    fn entity_count(&self) -> PyResult<usize> {
        Ok(self.lock()?.entity_count())
    }

    fn set_tag(&self, entity: PyEntity, tag: Option<String>) -> PyResult<()> {
        self.lock()?.set_tag(entity.inner, tag).map_err(map_err)
    }

    fn tag(&self, entity: PyEntity) -> PyResult<Option<String>> {
        Ok(self
            .lock()?
            .tag(entity.inner)
            .map_err(map_err)?
            .map(str::to_string))
    }

    fn set_transform(
        &self,
        entity: PyEntity,
        position: (f32, f32, f32),
        rotation: (f32, f32, f32),
        scale: (f32, f32, f32),
    ) -> PyResult<()> {
        self.lock()?
            .set_transform(
                entity.inner,
                Transform {
                    position: [position.0, position.1, position.2],
                    rotation: [rotation.0, rotation.1, rotation.2],
                    scale: [scale.0, scale.1, scale.2],
                },
            )
            .map_err(map_err)
    }

    fn position(&self, entity: PyEntity) -> PyResult<[f32; 3]> {
        Ok(self
            .lock()?
            .transform(entity.inner)
            .map_err(map_err)?
            .position)
    }

    fn world_position(&self, entity: PyEntity) -> PyResult<[f32; 3]> {
        self.lock()?.world_position(entity.inner).map_err(map_err)
    }

    fn set_parent(&self, entity: PyEntity, parent: Option<PyEntity>) -> PyResult<()> {
        self.lock()?
            .set_parent(entity.inner, parent.map(|p| p.inner))
            .map_err(map_err)
    }

    fn set_component(&self, entity: PyEntity, name: String, value: String) -> PyResult<()> {
        self.lock()?
            .set_component(entity.inner, name, value)
            .map_err(map_err)
    }

    fn get_component(&self, entity: PyEntity, name: &str) -> PyResult<Option<String>> {
        Ok(self
            .lock()?
            .get_component(entity.inner, name)
            .map_err(map_err)?
            .map(str::to_string))
    }

    fn find_by_tag(&self, tag: &str) -> PyResult<Vec<PyEntity>> {
        Ok(self
            .lock()?
            .find_by_tag(tag)
            .into_iter()
            .map(|inner| PyEntity { inner })
            .collect())
    }

    fn clear(&self) -> PyResult<()> {
        self.lock()?.clear();
        Ok(())
    }
}

impl PyNativeWorld {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, World>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("ECS world lock poisoned"))
    }
}

/// Thread-safe fixed-timestep 3D physics world.
#[pyclass(name = "NativePhysicsWorld3D")]
struct PyNativePhysicsWorld3D {
    inner: Mutex<PhysicsWorld3D>,
}

#[pymethods]
impl PyNativePhysicsWorld3D {
    #[new]
    #[pyo3(signature = (gravity = (0.0, -9.81, 0.0), floor_y = 0.0))]
    fn new(gravity: (f32, f32, f32), floor_y: Option<f32>) -> Self {
        Self {
            inner: Mutex::new(PhysicsWorld3D::new(
                [gravity.0, gravity.1, gravity.2],
                floor_y,
            )),
        }
    }

    #[pyo3(signature = (position, body_type = "dynamic", radius = 1.0, mass = 1.0, restitution = 0.5))]
    fn add_body(
        &self,
        position: (f32, f32, f32),
        body_type: &str,
        radius: f32,
        mass: f32,
        restitution: f32,
    ) -> PyResult<u64> {
        let bt = match body_type {
            "dynamic" => BodyType::Dynamic,
            "static" => BodyType::Static,
            _ => {
                return Err(InvalidArgumentError::new_err(format!(
                    "unknown body_type '{body_type}', expected 'dynamic' or 'static'"
                )));
            }
        };
        self.lock()?
            .add_body(
                bt,
                [position.0, position.1, position.2],
                radius,
                mass,
                restitution,
            )
            .map_err(map_err)
    }

    fn body_position(&self, id: u64) -> PyResult<[f32; 3]> {
        Ok(self.lock()?.get_body(id).map_err(map_err)?.position)
    }

    fn body_count(&self) -> PyResult<usize> {
        Ok(self.lock()?.body_count())
    }

    fn step(&self, py: Python<'_>, dt: f32) -> PyResult<()> {
        py.allow_threads(|| {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| PyronError::new_err("physics lock poisoned"))?;
            guard.step(dt).map_err(map_err)
        })
    }

    fn raycast(
        &self,
        origin: (f32, f32, f32),
        direction: (f32, f32, f32),
    ) -> PyResult<Option<(u64, f32)>> {
        Ok(self.lock()?.raycast(
            [origin.0, origin.1, origin.2],
            [direction.0, direction.1, direction.2],
        ))
    }
}

impl PyNativePhysicsWorld3D {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, PhysicsWorld3D>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("physics lock poisoned"))
    }
}

/// Thread-safe native audio mixer managing clips, channels, and 3D spatial attenuation.
#[pyclass(name = "NativeAudioMixer")]
struct PyNativeAudioMixer {
    inner: Mutex<AudioMixer>,
}

#[pymethods]
impl PyNativeAudioMixer {
    #[new]
    fn new() -> Self {
        Self {
            inner: Mutex::new(AudioMixer::new()),
        }
    }

    #[getter]
    fn master_volume(&self) -> PyResult<f32> {
        Ok(self.lock()?.master_volume())
    }

    #[setter]
    fn set_master_volume(&self, volume: f32) -> PyResult<()> {
        self.lock()?.set_master_volume(volume);
        Ok(())
    }

    fn set_listener_position(&self, pos: (f32, f32, f32)) -> PyResult<()> {
        self.lock()?.set_listener_position([pos.0, pos.1, pos.2]);
        Ok(())
    }

    #[pyo3(signature = (name, sample_rate = 48000, channels = 2, duration_secs = 0.0))]
    fn register_sound(
        &self,
        name: String,
        sample_rate: u32,
        channels: u16,
        duration_secs: f32,
    ) -> PyResult<u64> {
        self.lock()?
            .register_sound(name, sample_rate, channels, duration_secs)
            .map_err(map_err)
    }

    #[pyo3(signature = (sound_id, volume = 1.0, pitch = 1.0, looping = false, position = None))]
    fn play(
        &self,
        sound_id: u64,
        volume: f32,
        pitch: f32,
        looping: bool,
        position: Option<(f32, f32, f32)>,
    ) -> PyResult<u64> {
        let pos = position.map(|p| [p.0, p.1, p.2]);
        self.lock()?
            .play(sound_id, volume, pitch, looping, pos)
            .map_err(map_err)
    }

    fn stop(&self, channel_id: u64) -> PyResult<()> {
        self.lock()?.stop(channel_id).map_err(map_err)
    }

    fn stop_all(&self) -> PyResult<()> {
        self.lock()?.stop_all();
        Ok(())
    }

    fn active_channel_count(&self) -> PyResult<usize> {
        Ok(self.lock()?.active_channel_count())
    }

    fn spatial_gain(&self, source_pos: (f32, f32, f32), max_distance: f32) -> PyResult<f32> {
        Ok(self
            .lock()?
            .spatial_gain([source_pos.0, source_pos.1, source_pos.2], max_distance))
    }
}

impl PyNativeAudioMixer {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, AudioMixer>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("audio mixer lock poisoned"))
    }
}

/// Native frame-based 2D sprite animation player.
#[pyclass(name = "NativeSpriteAnimation")]
struct PyNativeSpriteAnimation {
    inner: Mutex<SpriteAnimation>,
}

#[pymethods]
impl PyNativeSpriteAnimation {
    #[new]
    #[pyo3(signature = (frames, fps = 12.0, looping = true))]
    fn new(frames: Vec<u32>, fps: f32, looping: bool) -> PyResult<Self> {
        let anim = SpriteAnimation::new(frames, fps, looping).map_err(map_err)?;
        Ok(Self {
            inner: Mutex::new(anim),
        })
    }

    fn update(&self, dt: f32) -> PyResult<()> {
        self.lock()?.update(dt);
        Ok(())
    }

    fn current_frame(&self) -> PyResult<u32> {
        Ok(self.lock()?.current_frame())
    }

    fn is_finished(&self) -> PyResult<bool> {
        Ok(self.lock()?.is_finished())
    }

    fn reset(&self) -> PyResult<()> {
        self.lock()?.reset();
        Ok(())
    }
}

impl PyNativeSpriteAnimation {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, SpriteAnimation>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("sprite animation lock poisoned"))
    }
}

/// Native scalar keyframe track with linear interpolation.
#[pyclass(name = "NativeKeyframeTrack")]
struct PyNativeKeyframeTrack {
    inner: KeyframeTrack,
}

#[pymethods]
impl PyNativeKeyframeTrack {
    #[new]
    fn new(keys: Vec<(f32, f32)>) -> PyResult<Self> {
        Ok(Self {
            inner: KeyframeTrack::new(keys).map_err(map_err)?,
        })
    }

    #[getter]
    fn duration(&self) -> f32 {
        self.inner.duration()
    }

    fn sample(&self, time: f32) -> f32 {
        self.inner.sample(time)
    }
}

/// Thread-safe immediate-mode UI context backed by `pyron-ui`.
#[pyclass(name = "NativeUiContext")]
struct PyNativeUiContext {
    inner: Mutex<UiContext>,
}

#[pymethods]
impl PyNativeUiContext {
    #[new]
    #[pyo3(signature = (theme = "dark"))]
    fn new(theme: &str) -> Self {
        let t = if theme == "light" {
            UiTheme::light()
        } else {
            UiTheme::dark()
        };
        Self {
            inner: Mutex::new(UiContext::new(t)),
        }
    }

    fn set_theme(&self, theme: &str) -> PyResult<()> {
        let t = match theme {
            "dark" => UiTheme::dark(),
            "light" => UiTheme::light(),
            _ => {
                return Err(InvalidArgumentError::new_err(format!(
                    "unknown theme '{theme}', expected 'dark' or 'light'"
                )));
            }
        };
        self.lock()?.set_theme(t);
        Ok(())
    }

    #[getter]
    fn theme_name(&self) -> PyResult<String> {
        Ok(self.lock()?.theme_name().to_string())
    }

    #[pyo3(signature = (mouse_x = 0.0, mouse_y = 0.0, mouse_down = false, mouse_pressed = false, scroll_y = 0.0))]
    fn begin(
        &self,
        mouse_x: f32,
        mouse_y: f32,
        mouse_down: bool,
        mouse_pressed: bool,
        scroll_y: f32,
    ) -> PyResult<()> {
        self.lock()?.begin(UiInput {
            mouse_x,
            mouse_y,
            mouse_down,
            mouse_pressed,
            scroll_y,
        });
        Ok(())
    }

    fn end(&self) -> PyResult<usize> {
        Ok(self.lock()?.end())
    }

    #[getter]
    fn want_capture_mouse(&self) -> PyResult<bool> {
        Ok(self.lock()?.want_capture_mouse())
    }

    #[pyo3(signature = (x = 0.0, y = 0.0, width = 400.0, height = 300.0, horizontal = false))]
    fn push_panel(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        horizontal: bool,
    ) -> PyResult<()> {
        self.lock()?.push_panel(x, y, width, height, horizontal);
        Ok(())
    }

    fn pop_panel(&self) -> PyResult<()> {
        self.lock()?.pop_panel();
        Ok(())
    }

    fn label(&self, text: &str) -> PyResult<()> {
        self.lock()?.label(text);
        Ok(())
    }

    #[pyo3(signature = (label, width = 160.0, height = 32.0))]
    fn button(&self, label: &str, width: f32, height: f32) -> PyResult<bool> {
        Ok(self.lock()?.button(label, width, height))
    }

    fn checkbox(&self, label: &str, checked: bool) -> PyResult<bool> {
        Ok(self.lock()?.checkbox(label, checked))
    }

    #[pyo3(signature = (label, value, min = 0.0, max = 1.0, width = 200.0))]
    fn slider(&self, label: &str, value: f32, min: f32, max: f32, width: f32) -> PyResult<f32> {
        Ok(self.lock()?.slider(label, value, min, max, width))
    }

    fn command_count(&self) -> PyResult<usize> {
        Ok(self.lock()?.commands().len())
    }
}

impl PyNativeUiContext {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, UiContext>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("UI context lock poisoned"))
    }
}

fn net_message_to_dict(
    py: Python<'_>,
    addr: std::net::SocketAddr,
    msg: NetMessage,
) -> PyResult<PyObject> {
    let d = PyDict::new(py);
    d.set_item("addr", addr.to_string())?;
    match msg {
        NetMessage::JoinRequest { player_name } => {
            d.set_item("type", "join_request")?;
            d.set_item("player_name", player_name)?;
        }
        NetMessage::JoinAccept { player_id } => {
            d.set_item("type", "join_accept")?;
            d.set_item("player_id", player_id)?;
        }
        NetMessage::JoinReject { reason } => {
            d.set_item("type", "join_reject")?;
            d.set_item("reason", reason)?;
        }
        NetMessage::Leave { player_id } => {
            d.set_item("type", "leave")?;
            d.set_item("player_id", player_id)?;
        }
        NetMessage::PlayerState { player_id, x, y } => {
            d.set_item("type", "player_state")?;
            d.set_item("player_id", player_id)?;
            d.set_item("x", x)?;
            d.set_item("y", y)?;
        }
        NetMessage::DiscoveryQuery => {
            d.set_item("type", "discovery_query")?;
        }
        NetMessage::DiscoveryResponse {
            session_name,
            player_count,
            max_players,
            port,
        } => {
            d.set_item("type", "discovery_response")?;
            d.set_item("session_name", session_name)?;
            d.set_item("player_count", player_count)?;
            d.set_item("max_players", max_players)?;
            d.set_item("port", port)?;
        }
        NetMessage::Ping { nonce } => {
            d.set_item("type", "ping")?;
            d.set_item("nonce", nonce)?;
        }
        NetMessage::Pong { nonce } => {
            d.set_item("type", "pong")?;
            d.set_item("nonce", nonce)?;
        }
    }
    Ok(d.into_any().unbind())
}

/// Non-blocking UDP LAN host exposed to Python.
#[pyclass(name = "NativeLanHost")]
struct PyNativeLanHost {
    inner: Mutex<LanHost>,
}

#[pymethods]
impl PyNativeLanHost {
    #[new]
    #[pyo3(signature = (addr = "0.0.0.0:7777", session_name = "PYRON LAN", max_players = 8))]
    fn new(addr: &str, session_name: &str, max_players: u8) -> PyResult<Self> {
        let host = LanHost::bind(addr, session_name, max_players).map_err(map_err)?;
        Ok(Self {
            inner: Mutex::new(host),
        })
    }

    #[getter]
    fn port(&self) -> PyResult<u16> {
        Ok(self.lock()?.port())
    }

    #[getter]
    fn player_count(&self) -> PyResult<usize> {
        Ok(self.lock()?.player_count())
    }

    fn poll(&self, py: Python<'_>) -> PyResult<Vec<PyObject>> {
        let events = self.lock()?.poll();
        events
            .into_iter()
            .map(|(addr, msg)| net_message_to_dict(py, addr, msg))
            .collect()
    }

    fn stats<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let s = self.lock()?.stats();
        let d = PyDict::new(py);
        d.set_item("packets_sent", s.packets_sent)?;
        d.set_item("packets_received", s.packets_received)?;
        d.set_item("bytes_sent", s.bytes_sent)?;
        d.set_item("bytes_received", s.bytes_received)?;
        d.set_item("malformed_dropped", s.malformed_dropped)?;
        Ok(d)
    }
}

impl PyNativeLanHost {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, LanHost>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("LAN host lock poisoned"))
    }
}

/// Non-blocking UDP LAN client exposed to Python.
#[pyclass(name = "NativeLanClient")]
struct PyNativeLanClient {
    inner: Mutex<LanClient>,
}

#[pymethods]
impl PyNativeLanClient {
    #[new]
    fn new() -> PyResult<Self> {
        let client = LanClient::new().map_err(map_err)?;
        Ok(Self {
            inner: Mutex::new(client),
        })
    }

    fn send_discovery(&self, addr: &str) -> PyResult<()> {
        self.lock()?
            .send(addr, &NetMessage::DiscoveryQuery)
            .map_err(map_err)
    }

    fn send_join(&self, addr: &str, player_name: &str) -> PyResult<()> {
        self.lock()?
            .send(
                addr,
                &NetMessage::JoinRequest {
                    player_name: player_name.to_string(),
                },
            )
            .map_err(map_err)
    }

    fn send_state(&self, addr: &str, player_id: u32, x: f32, y: f32) -> PyResult<()> {
        self.lock()?
            .send(addr, &NetMessage::PlayerState { player_id, x, y })
            .map_err(map_err)
    }

    fn send_ping(&self, addr: &str, nonce: u64) -> PyResult<()> {
        self.lock()?
            .send(addr, &NetMessage::Ping { nonce })
            .map_err(map_err)
    }

    fn poll(&self, py: Python<'_>) -> PyResult<Vec<PyObject>> {
        let events = self.lock()?.poll();
        events
            .into_iter()
            .map(|(addr, msg)| net_message_to_dict(py, addr, msg))
            .collect()
    }
}

impl PyNativeLanClient {
    fn lock(&self) -> PyResult<std::sync::MutexGuard<'_, LanClient>> {
        self.inner
            .lock()
            .map_err(|_| PyronError::new_err("LAN client lock poisoned"))
    }
}

#[inline]
unsafe fn py_obj_to_f64_fast(obj: *mut pyo3::ffi::PyObject) -> Option<f64> {
    if pyo3::ffi::PyFloat_CheckExact(obj) != 0 {
        Some(pyo3::ffi::PyFloat_AS_DOUBLE(obj))
    } else if pyo3::ffi::PyLong_CheckExact(obj) != 0 {
        let v = pyo3::ffi::PyLong_AsDouble(obj);
        if v == -1.0 && !pyo3::ffi::PyErr_Occurred().is_null() {
            pyo3::ffi::PyErr_Clear();
            None
        } else {
            Some(v)
        }
    } else {
        None
    }
}

#[inline]
unsafe fn extract_rect4_fast(obj: *mut pyo3::ffi::PyObject) -> Option<(f32, f32, f32, f32)> {
    if pyo3::ffi::PyTuple_CheckExact(obj) == 0 || pyo3::ffi::PyTuple_GET_SIZE(obj) != 4 {
        return None;
    }
    let a = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 0))? as f32;
    let b = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 1))? as f32;
    let c = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 2))? as f32;
    let d = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 3))? as f32;
    Some((a, b, c, d))
}

#[inline]
unsafe fn extract_rect8_fast(obj: *mut pyo3::ffi::PyObject) -> Option<pyron_vulkan::Rect2D> {
    if pyo3::ffi::PyTuple_CheckExact(obj) == 0 || pyo3::ffi::PyTuple_GET_SIZE(obj) != 8 {
        return None;
    }
    let x = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 0))? as f32;
    let y = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 1))? as f32;
    let w = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 2))? as f32;
    let h = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 3))? as f32;
    let r = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 4))? as f32;
    let g = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 5))? as f32;
    let b = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 6))? as f32;
    let a = py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, 7))? as f32;
    Some(pyron_vulkan::Rect2D {
        x,
        y,
        w,
        h,
        color: [r, g, b, a],
    })
}

#[inline]
fn extract_rect4_any(obj: &Bound<'_, PyAny>) -> PyResult<(f32, f32, f32, f32)> {
    // SAFETY: `obj.as_ptr()` is a valid borrowed Python object.
    if let Some(r) = unsafe { extract_rect4_fast(obj.as_ptr()) } {
        return Ok(r);
    }
    obj.extract::<(f32, f32, f32, f32)>()
}

#[pyfunction]
fn aabb2d_intersects(a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>) -> PyResult<bool> {
    let ra = extract_rect4_any(a)?;
    let rb = extract_rect4_any(b)?;
    Ok(pyron_physics::aabb2d_intersects(ra, rb))
}

#[pyfunction]
fn aabb2d_intersects_batch(
    py: Python<'_>,
    rects_a: &Bound<'_, PyAny>,
    rects_b: &Bound<'_, PyAny>,
) -> PyResult<PyObject> {
    let a_ptr = rects_a.as_ptr();
    let b_ptr = rects_b.as_ptr();
    // SAFETY: Both pointers are valid borrowed Python objects.
    unsafe {
        if pyo3::ffi::PyList_CheckExact(a_ptr) != 0 && pyo3::ffi::PyList_CheckExact(b_ptr) != 0 {
            let len = pyo3::ffi::PyList_GET_SIZE(a_ptr).min(pyo3::ffi::PyList_GET_SIZE(b_ptr));
            let out_ptr = pyo3::ffi::PyList_New(len);
            if out_ptr.is_null() {
                return Err(PyErr::fetch(py));
            }
            for i in 0..len {
                let ia = pyo3::ffi::PyList_GET_ITEM(a_ptr, i);
                let ib = pyo3::ffi::PyList_GET_ITEM(b_ptr, i);
                let hit = match (extract_rect4_fast(ia), extract_rect4_fast(ib)) {
                    (Some(ra), Some(rb)) => pyron_physics::aabb2d_intersects(ra, rb),
                    _ => {
                        let ra = Borrowed::from_ptr(py, ia).extract::<(f32, f32, f32, f32)>()?;
                        let rb = Borrowed::from_ptr(py, ib).extract::<(f32, f32, f32, f32)>()?;
                        pyron_physics::aabb2d_intersects(ra, rb)
                    }
                };
                let bobj = if hit {
                    pyo3::ffi::Py_True()
                } else {
                    pyo3::ffi::Py_False()
                };
                pyo3::ffi::Py_INCREF(bobj);
                pyo3::ffi::PyList_SET_ITEM(out_ptr, i, bobj);
            }
            return Ok(PyObject::from_owned_ptr(py, out_ptr));
        }
    }
    let va: Vec<(f32, f32, f32, f32)> = rects_a.extract()?;
    let vb: Vec<(f32, f32, f32, f32)> = rects_b.extract()?;
    let hits: Vec<bool> = va
        .iter()
        .zip(vb.iter())
        .map(|(&ra, &rb)| pyron_physics::aabb2d_intersects(ra, rb))
        .collect();
    Ok(hits.into_pyobject(py)?.into_any().unbind())
}

#[pyfunction]
fn count_aabb2d_intersections(
    py: Python<'_>,
    rects_a: &Bound<'_, PyAny>,
    rects_b: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let a_ptr = rects_a.as_ptr();
    let b_ptr = rects_b.as_ptr();
    // SAFETY: Both pointers are valid borrowed Python objects.
    unsafe {
        if pyo3::ffi::PyList_CheckExact(a_ptr) != 0 && pyo3::ffi::PyList_CheckExact(b_ptr) != 0 {
            let len = pyo3::ffi::PyList_GET_SIZE(a_ptr).min(pyo3::ffi::PyList_GET_SIZE(b_ptr));
            let mut count: usize = 0;
            for i in 0..len {
                let ia = pyo3::ffi::PyList_GET_ITEM(a_ptr, i);
                let ib = pyo3::ffi::PyList_GET_ITEM(b_ptr, i);
                let hit = match (extract_rect4_fast(ia), extract_rect4_fast(ib)) {
                    (Some(ra), Some(rb)) => pyron_physics::aabb2d_intersects(ra, rb),
                    _ => {
                        let ra = Borrowed::from_ptr(py, ia).extract::<(f32, f32, f32, f32)>()?;
                        let rb = Borrowed::from_ptr(py, ib).extract::<(f32, f32, f32, f32)>()?;
                        pyron_physics::aabb2d_intersects(ra, rb)
                    }
                };
                count += usize::from(hit);
            }
            return Ok(count);
        }
    }
    let va: Vec<(f32, f32, f32, f32)> = rects_a.extract()?;
    let vb: Vec<(f32, f32, f32, f32)> = rects_b.extract()?;
    Ok(va
        .iter()
        .zip(vb.iter())
        .filter(|(&ra, &rb)| pyron_physics::aabb2d_intersects(ra, rb))
        .count())
}

#[pyfunction]
fn circle2d_intersects(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    pyron_physics::circle2d_intersects(a, b)
}

/// Returns the version string of the compiled native Rust engine.
#[pyfunction]
fn native_version() -> &'static str {
    pyron_core::engine_version()
}

/// Returns the native binding ABI version number.
#[pyfunction]
fn native_abi_version() -> u32 {
    pyron_core::native_abi_version()
}

/// Verifies that the Python package version is compatible with the native engine.
#[pyfunction]
fn check_version_compatibility(python_version: &str) -> PyResult<()> {
    pyron_core::check_version_compatibility(python_version).map_err(map_err)
}

/// Returns a dictionary describing the compiled native backend.
#[pyfunction]
fn get_backend_info(py: Python<'_>) -> PyResult<Bound<'_, PyDict>> {
    let info = pyron_core::backend_info();
    let dict = PyDict::new(py);
    dict.set_item("engine_version", info.engine_version)?;
    dict.set_item("abi_version", info.abi_version)?;
    dict.set_item("target_arch", info.target_arch)?;
    dict.set_item("target_os", info.target_os)?;
    dict.set_item("profile", info.profile)?;
    dict.set_item("is_shutdown", SHUTDOWN_FLAG.load(Ordering::SeqCst))?;
    Ok(dict)
}

/// Probes the host Vulkan 1.3+ GPU capabilities and cleanly shuts down the test context.
#[pyfunction]
#[pyo3(signature = (request_validation = true))]
fn probe_vulkan(py: Python<'_>, request_validation: bool) -> PyResult<Bound<'_, PyDict>> {
    let info = py
        .allow_threads(|| pyron_vulkan::probe_vulkan(request_validation))
        .map_err(map_err)?;
    let dict = PyDict::new(py);
    dict.set_item("device_name", info.device_name)?;
    dict.set_item("device_type", info.device_type)?;
    dict.set_item(
        "api_version",
        format!(
            "{}.{}.{}",
            info.api_version.0, info.api_version.1, info.api_version.2
        ),
    )?;
    dict.set_item("graphics_queue_family", info.graphics_queue_family)?;
    dict.set_item("compute_queue_family", info.compute_queue_family)?;
    dict.set_item("transfer_queue_family", info.transfer_queue_family)?;
    dict.set_item(
        "supports_dynamic_rendering",
        info.supports_dynamic_rendering,
    )?;
    dict.set_item("supports_synchronization2", info.supports_synchronization2)?;
    dict.set_item(
        "supports_timeline_semaphores",
        info.supports_timeline_semaphores,
    )?;
    dict.set_item(
        "supports_descriptor_indexing",
        info.supports_descriptor_indexing,
    )?;
    dict.set_item("validation_enabled", info.validation_enabled)?;
    Ok(dict)
}

/// Allocates a real Vulkan GPU buffer, uploads `payload`, reads it back, and verifies cleanup.
#[pyfunction]
#[pyo3(signature = (payload, request_validation = true))]
fn probe_vulkan_buffers(
    py: Python<'_>,
    payload: Vec<u8>,
    request_validation: bool,
) -> PyResult<Bound<'_, PyDict>> {
    let res = py
        .allow_threads(|| pyron_vulkan::probe_vulkan_buffers(&payload, request_validation))
        .map_err(map_err)?;
    let dict = PyDict::new(py);
    dict.set_item("bytes_verified", res.bytes_verified)?;
    dict.set_item("total_allocations", res.total_allocations)?;
    dict.set_item(
        "live_allocations_after_cleanup",
        res.live_allocations_after_cleanup,
    )?;
    dict.set_item("live_bytes_after_cleanup", res.live_bytes_after_cleanup)?;
    dict.set_item("roundtrip_ok", res.roundtrip_ok)?;
    Ok(dict)
}

fn load_shader_bytes(
    path: Option<&str>,
    embedded: &'static [u8],
    label: &str,
) -> PyResult<Vec<u8>> {
    match path {
        Some(p) => std::fs::read(p).map_err(|e| {
            InvalidArgumentError::new_err(format!("failed to read {label} '{p}': {e}"))
        }),
        None => Ok(embedded.to_vec()),
    }
}

/// Opens a real OS window (`winit`) and renders a live Vulkan triangle via `ash`.
#[pyfunction]
#[pyo3(signature = (
    title = "PYRON Vulkan Demo",
    width = 1280,
    height = 720,
    vert_spirv_path = None,
    frag_spirv_path = None,
    request_validation = true,
    max_frames = None
))]
#[allow(clippy::too_many_arguments)]
fn run_vulkan_triangle<'py>(
    py: Python<'py>,
    title: &str,
    width: u32,
    height: u32,
    vert_spirv_path: Option<&str>,
    frag_spirv_path: Option<&str>,
    request_validation: bool,
    max_frames: Option<u64>,
) -> PyResult<Bound<'py, PyDict>> {
    let vert = load_shader_bytes(
        vert_spirv_path,
        pyron_vulkan::TRIANGLE_VERT_SPV,
        "vertex shader",
    )?;
    let frag = load_shader_bytes(
        frag_spirv_path,
        pyron_vulkan::TRIANGLE_FRAG_SPV,
        "fragment shader",
    )?;

    // winit event loops must run on the main thread.
    let summary = pyron_vulkan::run_triangle_window(
        title,
        width,
        height,
        &vert,
        &frag,
        request_validation,
        max_frames,
    )
    .map_err(map_err)?;

    let dict = PyDict::new(py);
    dict.set_item("frames_presented", summary.frames_presented)?;
    dict.set_item("swapchain_recreations", summary.swapchain_recreations)?;
    dict.set_item("device_name", summary.device_name)?;
    dict.set_item("validation_enabled", summary.validation_enabled)?;
    Ok(dict)
}

type RectTuple = (f32, f32, f32, f32, f32, f32, f32, f32);
type Frame2DTuple = ((f32, f32, f32, f32), Vec<RectTuple>, Option<String>, bool);

/// Opens a native `winit` + Vulkan 2D window calling `on_frame(dt, w, h, keys)` every frame.
///
/// `on_frame` returns `(clear_rgba, rects, title, should_quit)` where each rect is
/// `(x, y, w, h, r, g, b, a)` with normalized `0..1` linear/RGBA floats.
#[pyfunction]
#[pyo3(signature = (
    on_frame,
    title = "PYRON",
    width = 1280,
    height = 720,
    vert_spirv_path = None,
    frag_spirv_path = None,
    request_validation = false,
    max_frames = None
))]
#[allow(clippy::too_many_arguments)]
fn run_vulkan_2d<'py>(
    py: Python<'py>,
    on_frame: PyObject,
    title: &str,
    width: u32,
    height: u32,
    vert_spirv_path: Option<&str>,
    frag_spirv_path: Option<&str>,
    request_validation: bool,
    max_frames: Option<u64>,
) -> PyResult<Bound<'py, PyDict>> {
    let vert = load_shader_bytes(
        vert_spirv_path,
        pyron_vulkan::QUAD_VERT_SPV,
        "vertex shader",
    )?;
    let frag = load_shader_bytes(
        frag_spirv_path,
        pyron_vulkan::QUAD_FRAG_SPV,
        "fragment shader",
    )?;
    let log_on = std::env::var("PYRON_LOG_LEVEL")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .map_or(true, |lvl| lvl <= 3);
    if log_on {
        let info = pyron_core::backend_info();
        println!(
            "INFO: Initializing PYRON {} ({}, {}, {})",
            info.engine_version, info.target_os, info.target_arch, info.profile
        );
        println!(
            "INFO: SHADER: Loaded '{}' ({} bytes)",
            vert_spirv_path.unwrap_or("embedded:quad.vert.spv"),
            vert.len()
        );
        println!(
            "INFO: SHADER: Loaded '{}' ({} bytes)",
            frag_spirv_path.unwrap_or("embedded:quad.frag.spv"),
            frag.len()
        );
    }
    let enable_validation =
        request_validation || std::env::var("PYRON_VULKAN_VALIDATION").as_deref() == Ok("1");

    let summary = pyron_vulkan::run_vulkan_2d_app(
        title,
        width,
        height,
        &vert,
        &frag,
        enable_validation,
        max_frames,
        |dt, w, h, keys| {
            let key_list: Vec<&str> = keys.iter().copied().collect();
            let obj = on_frame
                .call1(py, (dt, w, h, key_list))
                .map_err(|e| pyron_core::PyronError::Internal(format!("on_frame error: {e}")))?;
            let bound = obj.bind(py);
            let tuple_ptr = bound.as_ptr();
            // SAFETY: Fast-path unpacking for exact 4-tuple return `(clear, rects, title, quit)`.
            let out = unsafe {
                if pyo3::ffi::PyTuple_CheckExact(tuple_ptr) != 0
                    && pyo3::ffi::PyTuple_GET_SIZE(tuple_ptr) == 4
                {
                    let clear_ptr = pyo3::ffi::PyTuple_GET_ITEM(tuple_ptr, 0);
                    let rects_ptr = pyo3::ffi::PyTuple_GET_ITEM(tuple_ptr, 1);
                    let title_ptr = pyo3::ffi::PyTuple_GET_ITEM(tuple_ptr, 2);
                    let quit_ptr = pyo3::ffi::PyTuple_GET_ITEM(tuple_ptr, 3);

                    let clear = match extract_rect4_fast(clear_ptr) {
                        Some((r, g, b, a)) => [r, g, b, a],
                        None => {
                            let c: (f32, f32, f32, f32) =
                                Borrowed::from_ptr(py, clear_ptr).extract().map_err(|e| {
                                    pyron_core::PyronError::Internal(format!(
                                        "on_frame clear error: {e}"
                                    ))
                                })?;
                            [c.0, c.1, c.2, c.3]
                        }
                    };

                    let rects = if pyo3::ffi::PyList_CheckExact(rects_ptr) != 0 {
                        let len = pyo3::ffi::PyList_GET_SIZE(rects_ptr);
                        let mut v = Vec::with_capacity(len as usize);
                        for i in 0..len {
                            let item = pyo3::ffi::PyList_GET_ITEM(rects_ptr, i);
                            if let Some(r) = extract_rect8_fast(item) {
                                v.push(r);
                            } else {
                                let (x, y, rw, rh, r, g, b, a): RectTuple =
                                    Borrowed::from_ptr(py, item).extract().map_err(|e| {
                                        pyron_core::PyronError::Internal(format!(
                                            "on_frame rect error: {e}"
                                        ))
                                    })?;
                                v.push(pyron_vulkan::Rect2D {
                                    x,
                                    y,
                                    w: rw,
                                    h: rh,
                                    color: [r, g, b, a],
                                });
                            }
                        }
                        v
                    } else if let Ok(buf) = PyBuffer::<f32>::get(&Borrowed::from_ptr(py, rects_ptr))
                    {
                        if !buf.is_c_contiguous() {
                            return Err(pyron_core::PyronError::InvalidArgument(
                                "rects float32 buffer must be C-contiguous".into(),
                            ));
                        }
                        let floats = buf.item_count();
                        if floats % 8 != 0 {
                            return Err(pyron_core::PyronError::InvalidArgument(format!(
                                "rects float32 buffer length ({floats}) must be a multiple of 8"
                            )));
                        }
                        let n = floats / 8;
                        let mut v: Vec<pyron_vulkan::Rect2D> = Vec::with_capacity(n);
                        if n > 0 {
                            std::ptr::copy_nonoverlapping(
                                buf.buf_ptr().cast::<pyron_vulkan::Rect2D>(),
                                v.as_mut_ptr(),
                                n,
                            );
                            v.set_len(n);
                        }
                        v
                    } else {
                        let rect_tuples: Vec<RectTuple> =
                            Borrowed::from_ptr(py, rects_ptr).extract().map_err(|e| {
                                pyron_core::PyronError::Internal(format!(
                                    "on_frame rects error: {e}"
                                ))
                            })?;
                        rect_tuples
                            .into_iter()
                            .map(|(x, y, rw, rh, r, g, b, a)| pyron_vulkan::Rect2D {
                                x,
                                y,
                                w: rw,
                                h: rh,
                                color: [r, g, b, a],
                            })
                            .collect()
                    };

                    let new_title: Option<String> = if title_ptr == pyo3::ffi::Py_None() {
                        None
                    } else {
                        Borrowed::from_ptr(py, title_ptr).extract().map_err(|e| {
                            pyron_core::PyronError::Internal(format!("on_frame title error: {e}"))
                        })?
                    };
                    let should_quit = if quit_ptr == pyo3::ffi::Py_False() {
                        false
                    } else if quit_ptr == pyo3::ffi::Py_True() {
                        true
                    } else {
                        Borrowed::from_ptr(py, quit_ptr).extract().map_err(|e| {
                            pyron_core::PyronError::Internal(format!("on_frame quit error: {e}"))
                        })?
                    };

                    pyron_vulkan::Frame2DOutput {
                        clear_color: clear,
                        rects,
                        title: new_title,
                        should_quit,
                    }
                } else {
                    let res: Frame2DTuple = bound.extract().map_err(|e| {
                        pyron_core::PyronError::Internal(format!("on_frame error: {e}"))
                    })?;
                    let (clear, rect_tuples, new_title, should_quit) = res;
                    let rects = rect_tuples
                        .into_iter()
                        .map(|(x, y, rw, rh, r, g, b, a)| pyron_vulkan::Rect2D {
                            x,
                            y,
                            w: rw,
                            h: rh,
                            color: [r, g, b, a],
                        })
                        .collect();
                    pyron_vulkan::Frame2DOutput {
                        clear_color: [clear.0, clear.1, clear.2, clear.3],
                        rects,
                        title: new_title,
                        should_quit,
                    }
                }
            };
            Ok(out)
        },
    )
    .map_err(map_err)?;

    let dict = PyDict::new(py);
    dict.set_item("frames_presented", summary.frames_presented)?;
    dict.set_item("device_name", summary.device_name)?;
    dict.set_item("validation_enabled", summary.validation_enabled)?;
    dict.set_item("render_duration_ms", summary.render_duration_ms)?;
    dict.set_item("fps", summary.fps)?;
    Ok(dict)
}

#[inline]
unsafe fn extract_instance3d_fast(
    obj: *mut pyo3::ffi::PyObject,
) -> Option<pyron_vulkan::Instance3D> {
    if pyo3::ffi::PyTuple_CheckExact(obj) == 0 || pyo3::ffi::PyTuple_GET_SIZE(obj) != 13 {
        return None;
    }
    let f = |i: isize| py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(obj, i)).map(|v| v as f32);
    Some(pyron_vulkan::Instance3D::from_trs(
        [f(0)?, f(1)?, f(2)?],
        [f(3)?, f(4)?, f(5)?],
        [f(6)?, f(7)?, f(8)?],
        [f(9)?, f(10)?, f(11)?, f(12)?],
    ))
}

/// Opens a native `winit` + Vulkan 3D window with depth buffer and directional lighting.
///
/// `on_frame(dt, w, h, keys)` returns `(clear_rgba, cam_pos, cam_target, instances, title, should_quit)`
/// where each instance is `(x, y, z, sx, sy, sz, rx, ry, rz, r, g, b, a)`.
#[pyfunction]
#[pyo3(signature = (
    on_frame,
    title = "PYRON 3D",
    width = 1280,
    height = 720,
    vert_spirv_path = None,
    frag_spirv_path = None,
    request_validation = false,
    max_frames = None
))]
#[allow(clippy::too_many_arguments)]
fn run_vulkan_3d<'py>(
    py: Python<'py>,
    on_frame: PyObject,
    title: &str,
    width: u32,
    height: u32,
    vert_spirv_path: Option<&str>,
    frag_spirv_path: Option<&str>,
    request_validation: bool,
    max_frames: Option<u64>,
) -> PyResult<Bound<'py, PyDict>> {
    let vert = load_shader_bytes(
        vert_spirv_path,
        pyron_vulkan::MESH_VERT_SPV,
        "3D vertex shader",
    )?;
    let frag = load_shader_bytes(
        frag_spirv_path,
        pyron_vulkan::MESH_FRAG_SPV,
        "3D fragment shader",
    )?;
    let log_on = std::env::var("PYRON_LOG_LEVEL")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .map_or(true, |lvl| lvl <= 3);
    if log_on {
        let info = pyron_core::backend_info();
        println!(
            "INFO: Initializing PYRON {} 3D ({}, {}, {})",
            info.engine_version, info.target_os, info.target_arch, info.profile
        );
        println!(
            "INFO: SHADER: Loaded '{}' ({} bytes)",
            vert_spirv_path.unwrap_or("embedded:mesh.vert.spv"),
            vert.len()
        );
        println!(
            "INFO: SHADER: Loaded '{}' ({} bytes)",
            frag_spirv_path.unwrap_or("embedded:mesh.frag.spv"),
            frag.len()
        );
    }
    let enable_validation =
        request_validation || std::env::var("PYRON_VULKAN_VALIDATION").as_deref() == Ok("1");

    let summary = pyron_vulkan::run_vulkan_3d_app(
        title,
        width,
        height,
        &vert,
        &frag,
        enable_validation,
        max_frames,
        |dt, w, h, keys| {
            let key_list: Vec<&str> = keys.iter().copied().collect();
            let obj = on_frame
                .call1(py, (dt, w, h, key_list))
                .map_err(|e| pyron_core::PyronError::Internal(format!("on_frame 3D error: {e}")))?;
            let bound = obj.bind(py);
            let tptr = bound.as_ptr();
            // SAFETY: Unpacks exact 6-tuple `(clear, cam_pos, cam_target, instances, title, quit)`.
            let out = unsafe {
                if pyo3::ffi::PyTuple_CheckExact(tptr) == 0
                    || pyo3::ffi::PyTuple_GET_SIZE(tptr) != 6
                {
                    return Err(pyron_core::PyronError::InvalidArgument(
                        "on_frame 3D must return a 6-tuple".into(),
                    ));
                }
                let clear_ptr = pyo3::ffi::PyTuple_GET_ITEM(tptr, 0);
                let pos_ptr = pyo3::ffi::PyTuple_GET_ITEM(tptr, 1);
                let tgt_ptr = pyo3::ffi::PyTuple_GET_ITEM(tptr, 2);
                let inst_ptr = pyo3::ffi::PyTuple_GET_ITEM(tptr, 3);
                let title_ptr = pyo3::ffi::PyTuple_GET_ITEM(tptr, 4);
                let quit_ptr = pyo3::ffi::PyTuple_GET_ITEM(tptr, 5);

                let c: (f32, f32, f32, f32) = match extract_rect4_fast(clear_ptr) {
                    Some(v) => v,
                    None => Borrowed::from_ptr(py, clear_ptr).extract().map_err(|e| {
                        pyron_core::PyronError::Internal(format!("on_frame 3D clear error: {e}"))
                    })?,
                };
                let cp: (f32, f32, f32) =
                    Borrowed::from_ptr(py, pos_ptr).extract().map_err(|e| {
                        pyron_core::PyronError::Internal(format!("on_frame 3D cam_pos error: {e}"))
                    })?;
                let ct: (f32, f32, f32) =
                    Borrowed::from_ptr(py, tgt_ptr).extract().map_err(|e| {
                        pyron_core::PyronError::Internal(format!(
                            "on_frame 3D cam_target error: {e}"
                        ))
                    })?;

                let mut instances = Vec::new();
                if pyo3::ffi::PyList_CheckExact(inst_ptr) != 0 {
                    let len = pyo3::ffi::PyList_GET_SIZE(inst_ptr);
                    instances.reserve(len as usize);
                    for i in 0..len {
                        let item = pyo3::ffi::PyList_GET_ITEM(inst_ptr, i);
                        if let Some(inst) = extract_instance3d_fast(item) {
                            instances.push(inst);
                        } else {
                            let vals: Vec<f32> =
                                Borrowed::from_ptr(py, item).extract().map_err(|e| {
                                    pyron_core::PyronError::Internal(format!(
                                        "on_frame 3D instance error: {e}"
                                    ))
                                })?;
                            if vals.len() != 13 {
                                return Err(pyron_core::PyronError::InvalidArgument(format!(
                                    "3D instance must have 13 floats, got {}",
                                    vals.len()
                                )));
                            }
                            instances.push(pyron_vulkan::Instance3D::from_trs(
                                [vals[0], vals[1], vals[2]],
                                [vals[3], vals[4], vals[5]],
                                [vals[6], vals[7], vals[8]],
                                [vals[9], vals[10], vals[11], vals[12]],
                            ));
                        }
                    }
                } else {
                    return Err(pyron_core::PyronError::InvalidArgument(
                        "on_frame 3D instances must be a list".into(),
                    ));
                }

                let new_title: Option<String> = if title_ptr == pyo3::ffi::Py_None() {
                    None
                } else {
                    Borrowed::from_ptr(py, title_ptr).extract().map_err(|e| {
                        pyron_core::PyronError::Internal(format!("on_frame 3D title error: {e}"))
                    })?
                };
                let should_quit = if quit_ptr == pyo3::ffi::Py_False() {
                    false
                } else if quit_ptr == pyo3::ffi::Py_True() {
                    true
                } else {
                    Borrowed::from_ptr(py, quit_ptr).extract().map_err(|e| {
                        pyron_core::PyronError::Internal(format!("on_frame 3D quit error: {e}"))
                    })?
                };

                pyron_vulkan::Frame3DOutput {
                    clear_color: [c.0, c.1, c.2, c.3],
                    camera_pos: [cp.0, cp.1, cp.2],
                    camera_target: [ct.0, ct.1, ct.2],
                    instances,
                    title: new_title,
                    should_quit,
                }
            };
            Ok(out)
        },
    )
    .map_err(map_err)?;

    let dict = PyDict::new(py);
    dict.set_item("frames_presented", summary.frames_presented)?;
    dict.set_item("device_name", summary.device_name)?;
    dict.set_item("validation_enabled", summary.validation_enabled)?;
    dict.set_item("render_duration_ms", summary.render_duration_ms)?;
    dict.set_item("fps", summary.fps)?;
    Ok(dict)
}

/// Decodes an image file (PNG/JPEG/BMP/TGA/WebP/HDR) via `pyron-assets` and returns metadata.
#[pyfunction]
fn load_image_info<'py>(py: Python<'py>, path: &str) -> PyResult<Bound<'py, PyDict>> {
    let img = pyron_assets::ImageData::from_file(path).map_err(map_err)?;
    let dict = PyDict::new(py);
    dict.set_item("path", path)?;
    dict.set_item("width", img.width)?;
    dict.set_item("height", img.height)?;
    dict.set_item("bytes", img.byte_len())?;
    dict.set_item("format", "RGBA8")?;
    Ok(dict)
}

/// Loads an image file and uploads it to a real Vulkan `VkImage` + `VkSampler`, verifying cleanup.
#[pyfunction]
#[pyo3(signature = (path, request_validation = false))]
fn probe_vulkan_texture<'py>(
    py: Python<'py>,
    path: &str,
    request_validation: bool,
) -> PyResult<Bound<'py, PyDict>> {
    let img = pyron_assets::ImageData::from_file(path).map_err(map_err)?;
    let res = py
        .allow_threads(|| {
            pyron_vulkan::probe_vulkan_texture(
                img.width,
                img.height,
                &img.rgba8,
                request_validation,
            )
        })
        .map_err(map_err)?;
    let dict = PyDict::new(py);
    dict.set_item("width", res.width)?;
    dict.set_item("height", res.height)?;
    dict.set_item("bytes_uploaded", res.bytes_uploaded)?;
    dict.set_item(
        "live_allocations_after_cleanup",
        res.live_allocations_after_cleanup,
    )?;
    dict.set_item("live_bytes_after_cleanup", res.live_bytes_after_cleanup)?;
    dict.set_item("upload_ok", res.upload_ok)?;
    Ok(dict)
}

/// Loads a `.glb`, `.gltf`, or `.obj` 3D model and returns mesh/material metadata.
#[pyfunction]
fn load_model_info<'py>(py: Python<'py>, path: &str) -> PyResult<Bound<'py, PyDict>> {
    let model = pyron_gltf::GltfModel::load_auto(path).map_err(map_err)?;
    let vertex_count: usize = model.meshes.iter().map(|m| m.vertices.len()).sum();
    let index_count: usize = model.meshes.iter().map(|m| m.indices.len()).sum();
    let dict = PyDict::new(py);
    dict.set_item("path", path)?;
    dict.set_item("mesh_count", model.meshes.len())?;
    dict.set_item("vertex_count", vertex_count)?;
    dict.set_item("index_count", index_count)?;
    dict.set_item("triangle_count", index_count / 3)?;
    dict.set_item("material_count", model.materials.len())?;
    dict.set_item("node_count", model.node_count)?;
    dict.set_item("animation_count", model.animation_count)?;
    dict.set_item("texture_count", model.texture_count)?;
    Ok(dict)
}

struct ActiveGpuFont {
    font: pyron_font::PyronFont,
    atlas: pyron_font::FontAtlas,
    text_vert: Vec<u8>,
    text_frag: Vec<u8>,
    atlas_uploaded: bool,
}

thread_local! {
    static EASY_WINDOW: std::cell::RefCell<Option<pyron_vulkan::InteractiveWindow2D>> =
        const { std::cell::RefCell::new(None) };
    static ACTIVE_FONT: std::cell::RefCell<Option<ActiveGpuFont>> =
        const { std::cell::RefCell::new(None) };
}

/// Loads a TTF/OTF font for anti-aliased UTF-8 GPU text rendering (English, Tamil, CJK, etc.).
#[pyfunction]
#[pyo3(signature = (path, size_px = 28.0))]
fn load_font(path: &str, size_px: f32) -> PyResult<()> {
    let font = pyron_font::PyronFont::from_file(path, size_px).map_err(map_err)?;
    let text_vert = pyron_vulkan::TEXT_VERT_SPV.to_vec();
    let text_frag = pyron_vulkan::TEXT_FRAG_SPV.to_vec();
    let log_on = std::env::var("PYRON_LOG_LEVEL")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .map_or(true, |lvl| lvl <= 3);
    if log_on {
        println!("INFO: FONT: Loaded UTF-8 font '{path}' ({size_px:.1} px)");
    }
    ACTIVE_FONT.with(|cell| {
        *cell.borrow_mut() = Some(ActiveGpuFont {
            font,
            atlas: pyron_font::FontAtlas::new(1024, 1024),
            text_vert,
            text_frag,
            atlas_uploaded: false,
        });
    });
    Ok(())
}

/// Clears the loaded TTF/OTF font so `write_text` falls back to the built-in 5x7 ASCII font.
#[pyfunction]
fn unload_font() {
    ACTIVE_FONT.with(|cell| {
        *cell.borrow_mut() = None;
    });
}

/// Converts a color tuple `(r, g, b[, a])` — either `0..255` ints (like `pyron.RED`)
/// or `0.0..1.0` floats — into normalized `[f32; 4]`.
fn extract_color_rgba(obj: &Bound<'_, PyAny>) -> PyResult<[f32; 4]> {
    let ptr = obj.as_ptr();
    // SAFETY: Valid borrowed Python tuple.
    unsafe {
        if pyo3::ffi::PyTuple_CheckExact(ptr) != 0 {
            let n = pyo3::ffi::PyTuple_GET_SIZE(ptr);
            if n == 3 || n == 4 {
                let mut vals = [0.0f32; 4];
                vals[3] = 1.0;
                let mut all_ints = true;
                for (i, slot) in vals.iter_mut().enumerate().take(n as usize) {
                    let item = pyo3::ffi::PyTuple_GET_ITEM(ptr, i as isize);
                    if pyo3::ffi::PyLong_CheckExact(item) != 0 {
                        *slot = pyo3::ffi::PyLong_AsDouble(item) as f32;
                    } else if pyo3::ffi::PyFloat_CheckExact(item) != 0 {
                        all_ints = false;
                        *slot = pyo3::ffi::PyFloat_AS_DOUBLE(item) as f32;
                    } else {
                        all_ints = false;
                        *slot = Borrowed::from_ptr(obj.py(), item).extract::<f32>()?;
                    }
                }
                if all_ints {
                    return Ok([
                        vals[0] / 255.0,
                        vals[1] / 255.0,
                        vals[2] / 255.0,
                        if n == 4 { vals[3] / 255.0 } else { 1.0 },
                    ]);
                }
                return Ok(vals);
            }
        }
    }
    let vals: Vec<f32> = obj.extract()?;
    match vals.as_slice() {
        [r, g, b] => Ok([*r, *g, *b, 1.0]),
        [r, g, b, a] => Ok([*r, *g, *b, *a]),
        _ => Err(InvalidArgumentError::new_err(
            "color must be a 3- or 4-tuple (r, g, b[, a])",
        )),
    }
}

#[pyfunction]
#[pyo3(signature = (width, height, title = "PYRON", target_fps = 0, request_validation = false))]
fn init_window(
    width: u32,
    height: u32,
    title: &str,
    target_fps: u32,
    request_validation: bool,
) -> PyResult<()> {
    let vert = pyron_vulkan::QUAD_VERT_SPV.to_vec();
    let frag = pyron_vulkan::QUAD_FRAG_SPV.to_vec();
    let log_on = std::env::var("PYRON_LOG_LEVEL")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .map_or(true, |lvl| lvl <= 3);
    if log_on {
        let info = pyron_core::backend_info();
        println!(
            "INFO: Initializing PYRON {} ({}, {}, {})",
            info.engine_version, info.target_os, info.target_arch, info.profile
        );
    }
    let enable_validation =
        request_validation || std::env::var("PYRON_VULKAN_VALIDATION").as_deref() == Ok("1");
    let mut win = pyron_vulkan::InteractiveWindow2D::new(
        width,
        height,
        title,
        &vert,
        &frag,
        enable_validation,
    )
    .map_err(map_err)?;
    if target_fps > 0 {
        win.set_target_fps(target_fps);
    }
    EASY_WINDOW.with(|cell| {
        *cell.borrow_mut() = Some(win);
    });
    Ok(())
}

#[pyfunction]
fn set_target_fps(fps: u32) {
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.set_target_fps(fps);
        }
    });
}

#[pyfunction]
fn window_should_close() -> bool {
    EASY_WINDOW.with(|cell| {
        cell.borrow_mut()
            .as_mut()
            .map_or(true, |w| w.window_should_close())
    })
}

#[pyfunction]
fn begin_frame() {
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.begin_frame();
        }
    });
}

#[pyfunction]
fn clear_screen(color: &Bound<'_, PyAny>) -> PyResult<()> {
    let c = extract_color_rgba(color)?;
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.clear_screen(c);
        }
    });
    Ok(())
}

#[pyfunction]
fn fill_rect(x: f32, y: f32, w: f32, h: f32, color: &Bound<'_, PyAny>) -> PyResult<()> {
    let c = extract_color_rgba(color)?;
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.fill_rect(x, y, w, h, c);
        }
    });
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (text, x, y, size = 1.0, color = None))]
fn write_text(
    py: Python<'_>,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Option<&Bound<'_, PyAny>>,
) -> PyResult<()> {
    let c = match color {
        Some(obj) => extract_color_rgba(obj)?,
        None => [1.0, 1.0, 1.0, 1.0],
    };
    let used_ttf = ACTIVE_FONT.with(|fcell| -> PyResult<bool> {
        let mut guard = fcell.borrow_mut();
        let Some(active) = guard.as_mut() else {
            return Ok(false);
        };
        let scale = if size > 0.0 {
            size / active.font.size_px()
        } else {
            1.0
        };
        let aw = active.atlas.width() as f32;
        let ah = active.atlas.height() as f32;
        let baseline = y + active.font.ascent() * scale;
        let before = active.atlas.glyph_count();

        // Ensure all glyphs in `text` are rasterized and cached in the atlas.
        for ch in text.chars() {
            if !ch.is_whitespace() {
                let _ = active.atlas.get_or_insert(&active.font, ch);
            }
        }
        let dirty = !active.atlas_uploaded || active.atlas.glyph_count() != before;
        if dirty {
            let rgba = active.atlas.to_rgba8();
            let w = active.atlas.width();
            let h = active.atlas.height();
            EASY_WINDOW.with(|wcell| -> PyResult<()> {
                if let Some(win) = wcell.borrow_mut().as_mut() {
                    win.update_font_atlas(&active.text_vert, &active.text_frag, w, h, &rgba)
                        .map_err(map_err)?;
                }
                Ok(())
            })?;
            active.atlas_uploaded = true;
        }

        let mut pen_x = x;
        let mut prev: Option<char> = None;
        EASY_WINDOW.with(|wcell| {
            if let Some(win) = wcell.borrow_mut().as_mut() {
                for ch in text.chars() {
                    if let Some(p) = prev {
                        pen_x += active.font.kern(p, ch) * scale;
                    }
                    if let Some(region) = active.atlas.get_or_insert(&active.font, ch) {
                        let gx = pen_x + region.offset_x * scale;
                        let gy = baseline + region.offset_y * scale;
                        let gw = (region.width as f32) * scale;
                        let gh = (region.height as f32) * scale;
                        let u0 = (region.x as f32) / aw;
                        let v0 = (region.y as f32) / ah;
                        let u1 = ((region.x + region.width) as f32) / aw;
                        let v1 = ((region.y + region.height) as f32) / ah;
                        win.push_glyph(gx, gy, gw, gh, u0, v0, u1, v1, c);
                        pen_x += region.advance * scale;
                    } else {
                        pen_x += active.font.h_advance(ch) * scale;
                    }
                    prev = Some(ch);
                }
            }
        });
        let _ = py;
        Ok(true)
    })?;

    if !used_ttf {
        EASY_WINDOW.with(|cell| {
            if let Some(win) = cell.borrow_mut().as_mut() {
                win.write_text(text, x, y, size, c);
            }
        });
    }
    Ok(())
}

#[pyfunction]
fn measure_text(text: &str, size: f32) -> f32 {
    ACTIVE_FONT.with(|fcell| {
        if let Some(active) = fcell.borrow().as_ref() {
            let scale = if size > 0.0 {
                size / active.font.size_px()
            } else {
                1.0
            };
            active.font.measure_text(text).0 * scale
        } else {
            pyron_vulkan::builtin_font::measure_text_5x7(text, size.max(1.0))
        }
    })
}

#[pyfunction]
fn end_frame() -> PyResult<()> {
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.end_frame().map_err(map_err)?;
        }
        Ok(())
    })
}

#[pyfunction]
fn close_window() {
    EASY_WINDOW.with(|cell| {
        if let Some(mut win) = cell.borrow_mut().take() {
            win.close();
        }
    });
}

#[pyfunction]
fn get_fps() -> f32 {
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().map_or(0.0, |w| w.get_fps()))
}

#[pyfunction]
fn get_frame_time() -> f32 {
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().map_or(0.0, |w| w.get_frame_time()))
}

#[pyfunction]
fn get_screen_width() -> u32 {
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().map_or(0, |w| w.get_screen_width()))
}

#[pyfunction]
fn get_screen_height() -> u32 {
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().map_or(0, |w| w.get_screen_height()))
}

#[pyfunction]
fn key_down(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().is_some_and(|w| w.key_down(&k)))
}

#[pyfunction]
fn load_texture(path: &str) -> PyResult<u32> {
    let img = pyron_assets::ImageData::from_file(path).map_err(map_err)?;
    EASY_WINDOW.with(|cell| {
        let mut guard = cell.borrow_mut();
        let win = guard
            .as_mut()
            .ok_or_else(|| EngineStateError::new_err("call init_window() before load_texture()"))?;
        let id = win
            .load_texture_rgba8(img.width, img.height, &img.rgba8)
            .map_err(map_err)?;
        let log_on = std::env::var("PYRON_LOG_LEVEL")
            .ok()
            .and_then(|s| s.parse::<i32>().ok())
            .map_or(true, |lvl| lvl <= 3);
        if log_on {
            println!(
                "INFO: TEXTURE: Loaded '{path}' ({}x{}, id={id})",
                img.width, img.height
            );
        }
        Ok(id)
    })
}

#[pyfunction]
#[pyo3(signature = (tex_id, x, y, w, h, tint = None))]
fn draw_texture(
    tex_id: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    tint: Option<&Bound<'_, PyAny>>,
) -> PyResult<()> {
    let c = match tint {
        Some(obj) => extract_color_rgba(obj)?,
        None => [1.0, 1.0, 1.0, 1.0],
    };
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.draw_sprite(tex_id, x, y, w, h, c);
        }
    });
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (x, y, w, h, color, thickness = 2.0))]
fn draw_rect_outline(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: &Bound<'_, PyAny>,
    thickness: f32,
) -> PyResult<()> {
    let c = extract_color_rgba(color)?;
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.draw_rect_outline(x, y, w, h, thickness, c);
        }
    });
    Ok(())
}

#[pyfunction]
fn fill_circle_2d(cx: f32, cy: f32, radius: f32, color: &Bound<'_, PyAny>) -> PyResult<()> {
    let c = extract_color_rgba(color)?;
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.fill_circle(cx, cy, radius, c);
        }
    });
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (x0, y0, x1, y1, color, thickness = 2.0))]
fn draw_line_2d(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: &Bound<'_, PyAny>,
    thickness: f32,
) -> PyResult<()> {
    let c = extract_color_rgba(color)?;
    EASY_WINDOW.with(|cell| {
        if let Some(win) = cell.borrow_mut().as_mut() {
            win.draw_line(x0, y0, x1, y1, thickness, c);
        }
    });
    Ok(())
}

#[pyfunction]
fn mouse_pos() -> (f32, f32) {
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().map_or((0.0, 0.0), |w| w.mouse_pos()))
}

#[pyfunction]
#[pyo3(signature = (button = "left"))]
fn mouse_down(button: &str) -> bool {
    let b = button.to_ascii_lowercase();
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().is_some_and(|w| w.mouse_down(&b)))
}

#[pyfunction]
#[pyo3(signature = (button = "left"))]
fn mouse_pressed(button: &str) -> bool {
    let b = button.to_ascii_lowercase();
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().is_some_and(|w| w.mouse_pressed(&b)))
}

/// Plays a `.wav`, `.ogg`, or `.flac` sound file asynchronously using `rodio`.
#[pyfunction]
#[pyo3(signature = (path, volume = 1.0))]
fn play_sound(path: &str, volume: f32) -> PyResult<()> {
    pyron_audio::play_sound_file(path, volume).map_err(map_err)
}

/// Parses a PCM `.wav` file header and returns audio metadata (`sample_rate`, `channels`, `duration_secs`).
#[pyfunction]
fn load_wav_info<'py>(py: Python<'py>, path: &str) -> PyResult<Bound<'py, PyDict>> {
    let wav = pyron_audio::load_wav_info(path).map_err(map_err)?;
    let dict = PyDict::new(py);
    dict.set_item("path", path)?;
    dict.set_item("sample_rate", wav.sample_rate)?;
    dict.set_item("channels", wav.channels)?;
    dict.set_item("bits_per_sample", wav.bits_per_sample)?;
    dict.set_item("duration_secs", wav.duration_secs)?;
    dict.set_item("data_bytes", wav.data_bytes)?;
    Ok(dict)
}

#[pyfunction]
fn key_pressed(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    EASY_WINDOW.with(|cell| cell.borrow().as_ref().is_some_and(|w| w.key_pressed(&k)))
}

/// Opens a native Vulkan 3D window viewing any Blender `.glb`, `.gltf`, or `.obj` model.
#[pyfunction]
#[pyo3(signature = (
    path,
    title = None,
    width = 1280,
    height = 720,
    vert_spirv_path = None,
    frag_spirv_path = None,
    request_validation = false,
    max_frames = None,
    color = (0.85, 0.87, 0.92, 1.0)
))]
#[allow(clippy::too_many_arguments)]
fn run_vulkan_model<'py>(
    py: Python<'py>,
    path: &str,
    title: Option<&str>,
    width: u32,
    height: u32,
    vert_spirv_path: Option<&str>,
    frag_spirv_path: Option<&str>,
    request_validation: bool,
    max_frames: Option<u64>,
    color: (f32, f32, f32, f32),
) -> PyResult<Bound<'py, PyDict>> {
    let model = pyron_gltf::GltfModel::load_auto(path).map_err(map_err)?;
    let mut vertices: Vec<pyron_vulkan::Vertex3D> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut min_p = [f32::INFINITY; 3];
    let mut max_p = [f32::NEG_INFINITY; 3];

    for mesh in &model.meshes {
        let base = vertices.len() as u32;
        for v in &mesh.vertices {
            for k in 0..3 {
                min_p[k] = min_p[k].min(v.position[k]);
                max_p[k] = max_p[k].max(v.position[k]);
            }
            vertices.push(pyron_vulkan::Vertex3D {
                pos: v.position,
                normal: v.normal,
            });
        }
        for &idx in &mesh.indices {
            indices.push(base + idx);
        }
    }
    if vertices.is_empty() || indices.is_empty() {
        return Err(InvalidArgumentError::new_err(format!(
            "model '{path}' contains no renderable triangles"
        )));
    }

    let center = [
        (min_p[0] + max_p[0]) * 0.5,
        (min_p[1] + max_p[1]) * 0.5,
        (min_p[2] + max_p[2]) * 0.5,
    ];
    let extent = [
        (max_p[0] - min_p[0]).max(0.1),
        (max_p[1] - min_p[1]).max(0.1),
        (max_p[2] - min_p[2]).max(0.1),
    ];
    let radius = (extent[0] * extent[0] + extent[1] * extent[1] + extent[2] * extent[2]).sqrt();
    let base_color = model
        .materials
        .first()
        .map(|m| m.base_color)
        .unwrap_or([color.0, color.1, color.2, color.3]);

    let vert = load_shader_bytes(
        vert_spirv_path,
        pyron_vulkan::MESH_VERT_SPV,
        "3D vertex shader",
    )?;
    let frag = load_shader_bytes(
        frag_spirv_path,
        pyron_vulkan::MESH_FRAG_SPV,
        "3D fragment shader",
    )?;
    let win_title = title
        .map(str::to_string)
        .unwrap_or_else(|| format!("PYRON Model Viewer — {path}"));
    let log_on = std::env::var("PYRON_LOG_LEVEL")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .map_or(true, |lvl| lvl <= 3);
    if log_on {
        let info = pyron_core::backend_info();
        println!(
            "INFO: Initializing PYRON {} Model Viewer ({}, {}, {})",
            info.engine_version, info.target_os, info.target_arch, info.profile
        );
        println!(
            "INFO: MODEL: Loaded '{}' ({} meshes, {} verts, {} tris)",
            path,
            model.meshes.len(),
            vertices.len(),
            indices.len() / 3
        );
    }

    let enable_validation =
        request_validation || std::env::var("PYRON_VULKAN_VALIDATION").as_deref() == Ok("1");
    let mut yaw: f32 = 0.7;
    let mut cam_y: f32 = center[1] + radius * 0.45;
    let mut dist: f32 = radius * 1.9;
    let mut elapsed: f32 = 0.0;

    let summary = pyron_vulkan::run_vulkan_mesh_app(
        &win_title,
        width,
        height,
        &vert,
        &frag,
        &vertices,
        &indices,
        enable_validation,
        max_frames,
        |dt, _w, _h, keys| {
            let should_quit = keys.contains("escape");
            if keys.contains("a") || keys.contains("left") {
                yaw -= 1.6 * dt;
            }
            if keys.contains("d") || keys.contains("right") {
                yaw += 1.6 * dt;
            }
            if keys.contains("w") || keys.contains("up") {
                cam_y += radius * 0.8 * dt;
            }
            if keys.contains("s") || keys.contains("down") {
                cam_y -= radius * 0.8 * dt;
            }
            if keys.contains("q") {
                dist = (dist - radius * dt).max(radius * 0.6);
            }
            if keys.contains("e") {
                dist = (dist + radius * dt).min(radius * 6.0);
            }
            elapsed += dt;
            let cam_pos = [
                center[0] + yaw.cos() * dist,
                cam_y,
                center[2] + yaw.sin() * dist,
            ];
            let inst = pyron_vulkan::Instance3D::from_trs(
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 1.0],
                [0.0, elapsed * 0.4, 0.0],
                base_color,
            );
            Ok(pyron_vulkan::Frame3DOutput {
                clear_color: [0.06, 0.08, 0.14, 1.0],
                camera_pos: cam_pos,
                camera_target: center,
                instances: vec![inst],
                title: None,
                should_quit,
            })
        },
    )
    .map_err(map_err)?;

    let dict = PyDict::new(py);
    dict.set_item("frames_presented", summary.frames_presented)?;
    dict.set_item("device_name", summary.device_name)?;
    dict.set_item("validation_enabled", summary.validation_enabled)?;
    dict.set_item("render_duration_ms", summary.render_duration_ms)?;
    dict.set_item("fps", summary.fps)?;
    Ok(dict)
}
#[pyfunction]
fn transform_points_2d(
    py: Python<'_>,
    points: &Bound<'_, PyAny>,
    offset: (f64, f64),
    scale: (f64, f64),
) -> PyResult<PyObject> {
    let list_ptr = points.as_ptr();
    let (ox, oy) = offset;
    let (sx, sy) = scale;
    // SAFETY: Valid borrowed Python list; allocates a new owned list of 2-tuples of floats.
    unsafe {
        if pyo3::ffi::PyList_CheckExact(list_ptr) != 0 {
            let len = pyo3::ffi::PyList_GET_SIZE(list_ptr);
            let out_ptr = pyo3::ffi::PyList_New(len);
            if out_ptr.is_null() {
                return Err(PyErr::fetch(py));
            }
            for i in 0..len {
                let item = pyo3::ffi::PyList_GET_ITEM(list_ptr, i);
                let (x, y) = if pyo3::ffi::PyTuple_CheckExact(item) != 0
                    && pyo3::ffi::PyTuple_GET_SIZE(item) == 2
                {
                    match (
                        py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(item, 0)),
                        py_obj_to_f64_fast(pyo3::ffi::PyTuple_GET_ITEM(item, 1)),
                    ) {
                        (Some(x), Some(y)) => (x, y),
                        _ => Borrowed::from_ptr(py, item).extract::<(f64, f64)>()?,
                    }
                } else {
                    Borrowed::from_ptr(py, item).extract::<(f64, f64)>()?
                };
                let tup = pyo3::ffi::PyTuple_New(2);
                if tup.is_null() {
                    pyo3::ffi::Py_DECREF(out_ptr);
                    return Err(PyErr::fetch(py));
                }
                let fx = pyo3::ffi::PyFloat_FromDouble(x * sx + ox);
                let fy = pyo3::ffi::PyFloat_FromDouble(y * sy + oy);
                if fx.is_null() || fy.is_null() {
                    if !fx.is_null() {
                        pyo3::ffi::Py_DECREF(fx);
                    }
                    if !fy.is_null() {
                        pyo3::ffi::Py_DECREF(fy);
                    }
                    pyo3::ffi::Py_DECREF(tup);
                    pyo3::ffi::Py_DECREF(out_ptr);
                    return Err(PyErr::fetch(py));
                }
                pyo3::ffi::PyTuple_SET_ITEM(tup, 0, fx);
                pyo3::ffi::PyTuple_SET_ITEM(tup, 1, fy);
                pyo3::ffi::PyList_SET_ITEM(out_ptr, i, tup);
            }
            return Ok(PyObject::from_owned_ptr(py, out_ptr));
        }
    }
    let pts: Vec<(f32, f32)> = points.extract()?;
    let res = py.allow_threads(|| {
        batch::transform_points_2d(&pts, (ox as f32, oy as f32), (sx as f32, sy as f32))
    });
    Ok(res.into_pyobject(py)?.into_any().unbind())
}

/// Transforms a packed C-contiguous writable `float32` buffer `[x0, y0, x1, y1, ...]` in place.
///
/// Works zero-copy with stdlib `array.array('f')`, `memoryview`, and optional NumPy arrays.
#[pyfunction]
#[pyo3(signature = (buffer, offset = (0.0, 0.0), scale = (1.0, 1.0)))]
fn transform_points_2d_buffer(
    py: Python<'_>,
    buffer: &Bound<'_, PyAny>,
    offset: (f32, f32),
    scale: (f32, f32),
) -> PyResult<usize> {
    let py_buf = PyBuffer::<f32>::get(buffer).map_err(|e| {
        InvalidArgumentError::new_err(format!("expected a float32 buffer object: {e}"))
    })?;
    if py_buf.readonly() {
        return Err(InvalidArgumentError::new_err(
            "expected a writable float32 buffer object",
        ));
    }
    if !py_buf.is_c_contiguous() {
        return Err(InvalidArgumentError::new_err(
            "expected a C-contiguous float32 buffer object",
        ));
    }
    let len = py_buf.item_count();
    if len % 2 != 0 {
        return Err(InvalidArgumentError::new_err(format!(
            "float32 buffer length ({len}) must be even (x, y pairs)"
        )));
    }
    let (ox, oy) = offset;
    let (sx, sy) = scale;
    let ptr = py_buf.buf_ptr().cast::<f32>() as usize;
    let count = len / 2;
    py.allow_threads(move || {
        // SAFETY: `py_buf` holds a live writable buffer lock for the duration of this call;
        // `len` is even and buffer is C-contiguous.
        let slice = unsafe { std::slice::from_raw_parts_mut(ptr as *mut f32, len) };
        if count >= 20_000 {
            use rayon::prelude::*;
            slice.par_chunks_exact_mut(2).for_each(|pair| {
                pair[0] = pair[0] * sx + ox;
                pair[1] = pair[1] * sy + oy;
            });
        } else {
            for pair in slice.chunks_exact_mut(2) {
                pair[0] = pair[0] * sx + ox;
                pair[1] = pair[1] * sy + oy;
            }
        }
    });
    Ok(count)
}

/// Sums any Python buffer-protocol object containing `f32` values, releasing the GIL during math.
#[pyfunction]
fn sum_f32_buffer(py: Python<'_>, buffer: &Bound<'_, PyAny>) -> PyResult<f64> {
    let py_buf = PyBuffer::<f32>::get(buffer).map_err(|e| {
        InvalidArgumentError::new_err(format!("expected a float32 buffer object: {e}"))
    })?;
    let values = py_buf.to_vec(py).map_err(|e| {
        InvalidArgumentError::new_err(format!("failed to read float32 buffer: {e}"))
    })?;
    Ok(py.allow_threads(|| batch::sum_f32_slice(&values)))
}

#[pyfunction]
fn shutdown() {
    SHUTDOWN_FLAG.store(true, Ordering::SeqCst);
}

#[pyfunction]
fn is_shutdown() -> bool {
    SHUTDOWN_FLAG.load(Ordering::SeqCst)
}

#[pyfunction]
fn _reset_shutdown_for_tests() {
    SHUTDOWN_FLAG.store(false, Ordering::SeqCst);
}

#[pymodule]
fn _native(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("PyronError", py.get_type::<PyronError>())?;
    m.add(
        "InvalidArgumentError",
        py.get_type::<InvalidArgumentError>(),
    )?;
    m.add(
        "ResourceNotFoundError",
        py.get_type::<ResourceNotFoundError>(),
    )?;
    m.add(
        "VersionMismatchError",
        py.get_type::<VersionMismatchError>(),
    )?;
    m.add("EngineStateError", py.get_type::<EngineStateError>())?;

    m.add_class::<PyResourceHandle>()?;
    m.add_class::<PyResourceRegistry>()?;
    m.add_class::<PyFrameStep>()?;
    m.add_class::<PyNativeEngine>()?;
    m.add_class::<PyNativeWindow>()?;
    m.add_class::<PyNativeInput>()?;
    m.add_class::<PyNativeCamera2D>()?;
    m.add_class::<PyNativeDrawBatch2D>()?;
    m.add_class::<PyNativeCamera3D>()?;
    m.add_class::<PyNativeMesh3D>()?;
    m.add_class::<PyNativeDrawBatch3D>()?;
    m.add_class::<PyEntity>()?;
    m.add_class::<PyNativeWorld>()?;
    m.add_class::<PyNativePhysicsWorld3D>()?;
    m.add_class::<PyNativeAudioMixer>()?;
    m.add_class::<PyNativeSpriteAnimation>()?;
    m.add_class::<PyNativeKeyframeTrack>()?;
    m.add_class::<PyNativeUiContext>()?;
    m.add_class::<PyNativeLanHost>()?;
    m.add_class::<PyNativeLanClient>()?;

    m.add_function(wrap_pyfunction!(aabb2d_intersects, m)?)?;
    m.add_function(wrap_pyfunction!(aabb2d_intersects_batch, m)?)?;
    m.add_function(wrap_pyfunction!(count_aabb2d_intersections, m)?)?;
    m.add_function(wrap_pyfunction!(circle2d_intersects, m)?)?;

    m.add_function(wrap_pyfunction!(native_version, m)?)?;
    m.add_function(wrap_pyfunction!(native_abi_version, m)?)?;
    m.add_function(wrap_pyfunction!(check_version_compatibility, m)?)?;
    m.add_function(wrap_pyfunction!(get_backend_info, m)?)?;
    m.add_function(wrap_pyfunction!(probe_vulkan, m)?)?;
    m.add_function(wrap_pyfunction!(probe_vulkan_buffers, m)?)?;
    m.add_function(wrap_pyfunction!(run_vulkan_triangle, m)?)?;
    m.add_function(wrap_pyfunction!(init_window, m)?)?;
    m.add_function(wrap_pyfunction!(set_target_fps, m)?)?;
    m.add_function(wrap_pyfunction!(window_should_close, m)?)?;
    m.add_function(wrap_pyfunction!(begin_frame, m)?)?;
    m.add_function(wrap_pyfunction!(clear_screen, m)?)?;
    m.add_function(wrap_pyfunction!(fill_rect, m)?)?;
    m.add_function(wrap_pyfunction!(load_font, m)?)?;
    m.add_function(wrap_pyfunction!(unload_font, m)?)?;
    m.add_function(wrap_pyfunction!(write_text, m)?)?;
    m.add_function(wrap_pyfunction!(measure_text, m)?)?;
    m.add_function(wrap_pyfunction!(end_frame, m)?)?;
    m.add_function(wrap_pyfunction!(close_window, m)?)?;
    m.add_function(wrap_pyfunction!(get_fps, m)?)?;
    m.add_function(wrap_pyfunction!(get_frame_time, m)?)?;
    m.add_function(wrap_pyfunction!(get_screen_width, m)?)?;
    m.add_function(wrap_pyfunction!(get_screen_height, m)?)?;
    m.add_function(wrap_pyfunction!(key_down, m)?)?;
    m.add_function(wrap_pyfunction!(load_texture, m)?)?;
    m.add_function(wrap_pyfunction!(draw_texture, m)?)?;
    m.add_function(wrap_pyfunction!(draw_rect_outline, m)?)?;
    m.add_function(wrap_pyfunction!(fill_circle_2d, m)?)?;
    m.add_function(wrap_pyfunction!(draw_line_2d, m)?)?;
    m.add_function(wrap_pyfunction!(mouse_pos, m)?)?;
    m.add_function(wrap_pyfunction!(mouse_down, m)?)?;
    m.add_function(wrap_pyfunction!(mouse_pressed, m)?)?;
    m.add_function(wrap_pyfunction!(load_wav_info, m)?)?;
    m.add_function(wrap_pyfunction!(play_sound, m)?)?;
    m.add_function(wrap_pyfunction!(key_pressed, m)?)?;
    m.add_function(wrap_pyfunction!(run_vulkan_2d, m)?)?;
    m.add_function(wrap_pyfunction!(run_vulkan_3d, m)?)?;
    m.add_function(wrap_pyfunction!(run_vulkan_model, m)?)?;
    m.add_function(wrap_pyfunction!(load_image_info, m)?)?;
    m.add_function(wrap_pyfunction!(probe_vulkan_texture, m)?)?;
    m.add_function(wrap_pyfunction!(load_model_info, m)?)?;
    m.add_function(wrap_pyfunction!(transform_points_2d, m)?)?;
    m.add_function(wrap_pyfunction!(transform_points_2d_buffer, m)?)?;
    m.add_function(wrap_pyfunction!(sum_f32_buffer, m)?)?;
    m.add_function(wrap_pyfunction!(shutdown, m)?)?;
    m.add_function(wrap_pyfunction!(is_shutdown, m)?)?;
    m.add_function(wrap_pyfunction!(_reset_shutdown_for_tests, m)?)?;
    Ok(())
}
