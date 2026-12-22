# PYRON ADVANCED ENGINE EXPANSION
## Windowed Vulkan Presentation, UI Framework, Font Engine and Complete Subsystems

Act as a senior Vulkan graphics engineer, Rust systems programmer, C++ developer, Python binding architect and game engine developer.

You are continuing development of the existing PYRON repository.

Your task is to upgrade the existing engine into a fully functional, native-powered, beginner-friendly 2D and 3D game development framework.

This is an incremental development task.

IMPORTANT:
- Inspect the existing repository before making changes.
- Preserve working implementations.
- Do not rewrite existing systems unnecessarily.
- Reuse established Rust, C++, Python and Vulkan architecture.
- Do not create duplicate implementations.
- Never claim incomplete features as working.
- Implement and verify each milestone separately.

The public API must remain Python-friendly while performance-critical operations run in compiled native code.

---

# 1. CORE TECHNOLOGY

Use the following architecture:

### Python
- Python 3.11+
- PyO3
- Maturin
- Type hints
- NumPy interoperability where useful

### Rust
- Rust stable
- ash for Vulkan
- winit for windowing
- glam for mathematics
- rayon for parallel processing
- tracing for diagnostics
- image for image processing
- gltf for glTF loading
- cpal for audio output where appropriate
- rapier2d and rapier3d for physics

### C++
- C++20
- CMake
- C ABI interoperability
- Optional pybind11

### Graphics
- Vulkan 1.3+
- GLSL
- SPIR-V
- Vulkan validation layers
- Capability-based optional features

Keep Rust as the primary native implementation. Use C++ only for specialized modules where justified.

---

# 2. MILESTONE A — WINDOWED VULKAN PRESENTATION

Priority: CRITICAL

Objective:

Connect the existing Vulkan renderer to an actual operating system window and present rendered frames continuously.

Use winit for window management and ash for Vulkan integration.

## A1. Window creation

Implement:

- Window creation.
- Window destruction.
- Resizing.
- Fullscreen.
- Windowed mode.
- Window title.
- Resolution management.
- High-DPI handling.
- Minimize and restore.
- Close events.
- Focus events.
- Resize events.

## A2. Vulkan surface

Implement:

- Required instance extensions.
- Platform surface creation.
- Surface ownership.
- Surface capabilities.
- Surface formats.
- Present modes.
- Present queue selection.
- Graphics and present queue compatibility.

Ensure the chosen Vulkan backend is compatible with the actual windowing platform.

## A3. Swapchain

Implement:

- Swapchain creation.
- Swapchain recreation.
- Image acquisition.
- Image views.
- Presentation.
- Out-of-date handling.
- Suboptimal handling.
- Window resize handling.
- Zero-sized window handling.
- Present mode selection.
- Framebuffer extent selection.

Support FIFO presentation as the guaranteed baseline and optional low-latency modes when available.

## A4. Frame synchronization

Implement:

- Command buffers.
- Command pools.
- Image-available semaphores.
- Render-finished semaphores.
- In-flight fences.
- Frame-in-flight management.
- Per-image synchronization.
- Correct image ownership handling.
- Correct synchronization between graphics and presentation.

Use modern Vulkan synchronization practices.

Do not reuse synchronization objects while they are still in use.

Avoid unnecessary device-wide waits.

## A5. Live triangle rendering

Create an actual window displaying a Vulkan triangle.

Requirements:

- Triangle is visible on screen.
- Application remains interactive.
- Rendering happens continuously.
- Window can resize.
- Swapchain recreates correctly.
- No Vulkan validation errors.
- Clean application shutdown.

Provide:

```python
import pyron

game = pyron.App(
    title="PYRON Vulkan Demo",
    width=1280,
    height=720
)

game.run()
```

The application must display a real Vulkan-rendered triangle.

Do not substitute a software-rendered triangle or placeholder window.

## A6. Verification

Test:

- Initial window creation.
- Rendering.
- Resizing.
- Minimize and restore.
- Close event.
- Repeated swapchain recreation.
- GPU resource cleanup.
- Validation-layer output.

Deliver:

`examples/graphics/vulkan_triangle.py`

`docs/graphics/windowed-vulkan.md`

---

# 3. MILESTONE B — RENDERER FOUNDATION EXPANSION

Priority: CRITICAL

Build the reusable rendering architecture on top of the working presentation system.

Implement:

- Render device abstraction.
- Frame scheduler.
- Resource manager.
- Buffer manager.
- Texture manager.
- Shader manager.
- Pipeline cache.
- Descriptor management.
- GPU memory allocation.
- Render target manager.
- Render graph.
- Command recording architecture.

Support:

- Multiple render passes.
- Depth buffers.
- Stencil buffers.
- Multiple frame resources.
- Offscreen rendering.
- GPU resource lifetime tracking.

Create clear renderer interfaces.

Keep rendering operations in native code.

Expose high-level drawing commands to Python.

---

# 4. MILESTONE C — COMPLETE UI SYSTEM

Priority: HIGH

Build a native-powered, immediate-mode and retained-mode UI system.

The UI framework must be useful for:

1. In-game HUDs.
2. Menus.
3. Settings screens.
4. Inventory systems.
5. Dialogue interfaces.
6. Developer debug overlays.
7. Future editor interfaces.

Do not implement UI as a collection of hardcoded drawing functions.

Create a reusable UI architecture.

## C1. UI core

Implement:

- UI context.
- UI nodes.
- Widget tree.
- UI layout system.
- UI renderer.
- UI event routing.
- Widget state.
- UI resource management.
- UI styling.
- UI themes.

Support both:

- Immediate-mode UI for simple interfaces and debugging.
- Retained-mode UI for complex application interfaces.

Both modes should share the underlying rendering and input infrastructure.

## C2. Layout system

Implement:

- Horizontal layout.
- Vertical layout.
- Absolute positioning.
- Anchoring.
- Alignment.
- Padding.
- Margins.
- Spacing.
- Minimum size.
- Maximum size.
- Flexible sizing.
- Percentage sizing.
- Responsive layouts.
- Nested layouts.
- Clipping.
- Scrolling.

Use a consistent coordinate system and support high-DPI scaling.

## C3. Essential widgets

Implement:

### Basic widgets
- Label.
- Button.
- Icon.
- Image.
- Panel.
- Container.
- Separator.
- Tooltip.

### Input widgets
- Text input.
- Multiline text input.
- Checkbox.
- Radio button.
- Toggle switch.
- Slider.
- Progress bar.
- Dropdown.
- Select box.
- Color picker.

### Advanced widgets
- Tabs.
- Tab panels.
- Scroll view.
- List view.
- Tree view.
- Table.
- Modal dialog.
- Popup.
- Context menu.
- Menu bar.
- Dockable panel.
- Collapsible section.

## C4. UI interaction

Implement:

- Mouse hover.
- Mouse click.
- Mouse drag.
- Keyboard focus.
- Tab navigation.
- Text input.
- Keyboard shortcuts.
- Scroll events.
- Touch-friendly input architecture.
- UI event propagation.
- Event consumption.
- Focus management.

## C5. Styling system

Implement:

- Colors.
- Backgrounds.
- Borders.
- Border radius.
- Shadows.
- Opacity.
- Font sizes.
- Font weights.
- Text alignment.
- Widget states.
- Hover styling.
- Active styling.
- Disabled styling.
- Theme inheritance.

Support:

- Light theme.
- Dark theme.
- Custom themes.
- Runtime theme switching.

## C6. UI rendering

Render the UI through the Vulkan backend.

Implement:

- UI vertex buffers.
- Index buffers.
- Texture batching.
- Font atlas rendering.
- Alpha blending.
- Scissor clipping.
- Rounded rectangles.
- Borders.
- Gradients.
- Image rendering.
- Layer ordering.

Minimize draw calls using batching.

Do not use CPU rasterization for ordinary UI rendering.

## C7. Python API

Target API:

```python
import pyron

game = pyron.App("PYRON UI", 1280, 720)

ui = pyron.UI()

@game.draw
def draw():
    ui.begin()

    with ui.panel(width=400, height=300):
        ui.label("Welcome to PYRON")

        if ui.button("Start Game"):
            print("Start")

        if ui.checkbox("Fullscreen"):
            print("Fullscreen enabled")

        ui.slider(
            "Volume",
            value=0.5,
            min=0.0,
            max=1.0
        )

    ui.end()

game.run()
```

This is the target interface. Validate actual widget semantics, state handling and event routing before documenting it as stable.

Deliver:

`examples/ui/`

`docs/ui/`

---

# 5. MILESTONE D — FONT AND TEXT RENDERING ENGINE

Priority: HIGH

Create a reusable font management and text rendering subsystem.

It must support both 2D graphics and UI.

## D1. Font loading

Support:

- TrueType fonts.
- OpenType fonts.
- TTF.
- OTF.
- Font collections where practical.

Evaluate suitable native font libraries such as FreeType or rustybuzz.

## D2. Font processing

Implement:

- Font loading.
- Font unloading.
- Font caching.
- Glyph lookup.
- Glyph rasterization.
- Glyph metrics.
- Kerning.
- Line height.
- Baseline calculation.
- Character spacing.
- Word wrapping.
- Text measurement.
- Text alignment.

## D3. Unicode

Support:

- UTF-8.
- Unicode characters.
- Multilingual text.
- Basic bidirectional text architecture.
- Text shaping.
- Fallback fonts.
- Missing glyph handling.

Evaluate rustybuzz for shaping and FreeType for rasterization.

Support complex scripts through proper shaping and layout rather than assuming one character equals one glyph.

## D4. Font atlas

Implement:

- Dynamic glyph atlas.
- Atlas allocation.
- Glyph caching.
- Atlas updates.
- Multiple atlas pages.
- GPU texture upload.
- Eviction or controlled growth.
- Resource lifetime management.

## D5. Rendering

Implement:

- Regular text.
- Large text.
- Small text.
- Multiline text.
- Centered text.
- Right-aligned text.
- Rotated text.
- Colored text.
- Text shadows.
- Text outlines.
- UI text.
- Font scaling.

Evaluate grayscale, subpixel-independent coverage and signed distance field rendering for suitable use cases.

## D6. Python API

```python
font = pyron.load_font("assets/fonts/Roboto.ttf", size=32)

pyron.draw_text(
    "Hello PYRON",
    x=100,
    y=100,
    font=font,
    color=pyron.WHITE
)

width = pyron.measure_text(
    "Hello PYRON",
    font=font
)
```

Verify text rendering and measurement against actual rendered output.

Deliver:

`examples/fonts/`

`docs/graphics/fonts.md`

---

# 6. MILESTONE E — IMAGE AND ASSET SYSTEM

Priority: HIGH

Implement a unified native asset pipeline.

## E1. Image loading

Support:

- PNG.
- JPEG.
- BMP.
- TGA.
- WebP.
- HDR.
- Other formats through optional decoders.

Implement:

- Image decoding.
- Texture creation.
- Mipmap generation.
- Texture filtering.
- Texture wrapping.
- Texture compression where supported.
- Async loading.
- Resource caching.
- Resource unloading.

## E2. Asset manager

Implement:

- Asset handles.
- Asset registry.
- Resource references.
- Dependency tracking.
- Asset caching.
- Background loading.
- Reloading.
- Error handling.
- Memory tracking.

## E3. Python API

```python
assets = pyron.AssetManager()

texture = assets.load_texture("assets/player.png")
model = assets.load_model("assets/character.glb")
font = assets.load_font("assets/fonts/main.ttf")
```

Ensure asynchronous loading does not access Python objects unsafely from worker threads.

---

# 7. MILESTONE F — GLTF AND 3D MODEL SYSTEM

Priority: HIGH

Use gltf-rs or an equivalent maintained library.

Support:

- glTF 2.0.
- GLB.
- Meshes.
- Materials.
- Textures.
- Nodes.
- Scene hierarchy.
- Cameras.
- Skins.
- Skeletal data.
- Animation clips.
- Morph targets where feasible.

Implement:

- Model loading.
- GPU upload.
- Mesh caching.
- Material creation.
- Texture references.
- Model unloading.
- Error reporting.

Do not claim full glTF support until required features are implemented and tested.

Provide a model viewer example.

---

# 8. MILESTONE G — PHYSICS ENGINE

Priority: HIGH

Integrate Rapier.

Use:
- rapier2d.
- rapier3d.

Implement:

- World management.
- Rigid bodies.
- Collision shapes.
- Collision detection.
- Contact events.
- Sensors.
- Raycasting.
- Character controllers.
- Joints.
- Constraints.
- Fixed timestep simulation.

Expose clean Python wrappers.

Physics must be implemented in native code.

Provide:
- 2D physics playground.
- 3D physics playground.
- Collision debugging.
- Debug drawing.

---

# 9. MILESTONE H — AUDIO ENGINE

Priority: HIGH

Use cpal or another appropriate maintained audio backend.

Implement:

- Audio device selection.
- Output stream.
- Audio playback.
- Sound effects.
- Music streaming.
- Volume control.
- Pitch.
- Looping.
- Playback control.
- Spatial audio.
- Audio channels.
- Audio resource management.

Implement a native audio mixer.

Audio callbacks must avoid allocations, blocking operations, and unsafe cross-thread interactions.

Provide:

```python
sound = pyron.load_sound("assets/jump.wav")

sound.play()
sound.set_volume(0.8)
```

Deliver a working live audio output example.

---

# 10. MILESTONE I — INPUT AND UI INTEGRATION

Improve input handling for games and UI.

Implement:

- Keyboard mapping.
- Mouse mapping.
- Gamepad mapping.
- Input actions.
- Input contexts.
- UI input priority.
- Focus handling.
- Drag-and-drop.
- Text entry.
- Scroll handling.

UI should consume relevant events before gameplay receives them.

Do not allow UI clicks to accidentally activate gameplay controls underneath.

---

# 11. MILESTONE J — ADVANCED GAME SYSTEMS

Implement:

- ECS improvements.
- Scene management.
- Entity hierarchy.
- Transform systems.
- Animation.
- Particle systems.
- Timers.
- Serialization.
- Save/load.
- Localization.
- Scripting utilities.
- Debug tools.

Keep subsystems independently testable.

---

# 12. MILESTONE K — DEVELOPER UI AND DEBUG TOOLS

Create an optional built-in developer interface.

Implement:

- Performance overlay.
- FPS counter.
- CPU frame-time graph.
- GPU frame-time graph.
- Draw-call statistics.
- Memory statistics.
- Entity inspector.
- Resource inspector.
- Console.
- Log viewer.
- Debug rendering.
- Physics visualization.
- UI inspection.
- Render target inspection.

Use the PYRON UI system instead of creating a separate rendering implementation.

---

# 13. UPDATED REPOSITORY STRUCTURE

Extend the existing repository using this structure.

```text
PYRON/
│
├── python/
│   └── src/pyron/
│       ├── __init__.py
│       ├── app.py
│       ├── window.py
│       ├── input.py
│       ├── timing.py
│       ├── assets.py
│       ├── audio.py
│       ├── physics.py
│       ├── scene.py
│       ├── camera.py
│       │
│       ├── graphics/
│       │   ├── renderer.py
│       │   ├── drawing.py
│       │   ├── texture.py
│       │   ├── mesh.py
│       │   ├── material.py
│       │   ├── shader.py
│       │   ├── font.py
│       │   └── render_target.py
│       │
│       ├── ui/
│       │   ├── __init__.py
│       │   ├── context.py
│       │   ├── widget.py
│       │   ├── layout.py
│       │   ├── style.py
│       │   ├── theme.py
│       │   ├── events.py
│       │   ├── state.py
│       │   ├── renderer.py
│       │   └── widgets/
│       │       ├── button.py
│       │       ├── label.py
│       │       ├── panel.py
│       │       ├── checkbox.py
│       │       ├── slider.py
│       │       ├── text_input.py
│       │       ├── dropdown.py
│       │       ├── scroll_view.py
│       │       ├── tabs.py
│       │       └── dialog.py
│       │
│       ├── animation/
│       ├── debug/
│       ├── native/
│       └── types/
│
├── native/
│   ├── rust/
│   │   └── crates/
│   │       ├── pyron-core/
│   │       ├── pyron-python/
│   │       ├── pyron-window/
│   │       ├── pyron-vulkan/
│   │       ├── pyron-renderer/
│   │       ├── pyron-2d/
│   │       ├── pyron-3d/
│   │       ├── pyron-ui/
│   │       ├── pyron-font/
│   │       ├── pyron-assets/
│   │       ├── pyron-gltf/
│   │       ├── pyron-physics/
│   │       ├── pyron-audio/
│   │       ├── pyron-ecs/
│   │       ├── pyron-input/
│   │       ├── pyron-animation/
│   │       ├── pyron-jobs/
│   │       └── pyron-debug/
│   │
│   └── cpp/
│       ├── include/
│       ├── src/
│       ├── tests/
│       └── CMakeLists.txt
│
├── shaders/
│   ├── common/
│   ├── 2d/
│   ├── 3d/
│   ├── ui/
│   ├── fonts/
│   ├── compute/
│   └── postprocess/
│
├── examples/
│   ├── vulkan/
│   ├── 2d/
│   ├── 3d/
│   ├── ui/
│   ├── fonts/
│   ├── assets/
│   ├── gltf/
│   ├── physics/
│   ├── audio/
│   └── advanced/
│
├── tests/
│   ├── python/
│   ├── rust/
│   ├── cpp/
│   ├── integration/
│   ├── rendering/
│   ├── ui/
│   ├── fonts/
│   ├── physics/
│   └── audio/
│
├── benchmarks/
├── docs/
└── tools/
```

Do not create empty placeholder modules merely to match this tree. Implement modules as their milestones begin.

---

# 14. MILESTONE EXECUTION ORDER

Follow this dependency-aware order:

1. Windowed Vulkan presentation.
2. Renderer resource and frame architecture.
3. Texture and image system.
4. Font and text engine.
5. UI rendering foundation.
6. UI layout and widgets.
7. Asset manager.
8. glTF model loading.
9. Rapier physics.
10. cpal audio.
11. Input/UI integration.
12. Advanced game systems.
13. Debug and profiling tools.
14. Testing, optimization and release.

Do not start dependent systems before their required foundations exist.

Independent subsystems may be developed in parallel only when module boundaries and interfaces are established.

---

# 15. ACCEPTANCE CRITERIA

The expansion is successful only when the following are demonstrated:

### Vulkan
- Actual OS window.
- Real Vulkan surface.
- Real swapchain.
- Live triangle.
- Resize handling.
- Correct presentation synchronization.

### UI
- Working buttons.
- Working sliders.
- Working text inputs.
- Layout.
- Keyboard navigation.
- Mouse interaction.
- Vulkan-based UI rendering.

### Fonts
- Real TTF/OTF loading.
- Glyph rendering.
- Unicode handling.
- Text measurement.
- Font caching.

### Assets
- Image loading.
- Texture upload.
- Resource lifetime.
- Asset caching.

### 3D
- glTF model loading.
- Textures and materials.
- Model rendering.

### Physics
- Actual Rapier simulation.
- Collision events.
- Raycasting.

### Audio
- Actual audio output.
- Sound playback.
- Volume control.

Every feature must have an executable example and relevant tests.

---

# 16. ENGINEERING RULES

- Maintain Rust as the primary native core.
- Keep C++ optional and justified.
- Keep Python as the public API.
- Avoid excessive Python/native calls.
- Use explicit resource ownership.
- Avoid unnecessary unsafe Rust.
- Validate Vulkan synchronization.
- Handle device and surface failures.
- Avoid blocking audio callbacks.
- Avoid UI input conflicts.
- Support high-DPI scaling.
- Test Unicode and multilingual fonts.
- Document unsupported hardware features.
- Keep debug and release builds separate.
- Never compromise correctness for benchmark numbers.

---

# 17. AI AGENT WORKFLOW

For every milestone:

1. Inspect repository.
2. Read current architecture.
3. Check implementation status.
4. Identify dependencies.
5. Produce a detailed plan.
6. Implement the milestone.
7. Compile native modules.
8. Build Python extensions.
9. Run unit tests.
10. Run integration tests.
11. Run real application examples.
12. Check Vulkan validation output when applicable.
13. Update documentation.
14. Update ROADMAP.md.
15. Report completed and incomplete functionality.

Preserve existing code unless a change is necessary and justified.

Do not silently change public APIs.

Do not report success based solely on compilation.

---

# 18. FIRST EXECUTION TASK

Start by inspecting the existing PYRON repository.

Determine:

- Whether a Vulkan instance already exists.
- Whether a windowing layer exists.
- Whether the current renderer can record commands.
- Whether the triangle currently renders only offscreen.
- Whether the native Python bindings work.
- Whether the swapchain and presentation infrastructure exist.
- Which modules can be reused.

Then prioritize MILESTONE A.

The immediate goal is:

**Open a real window using winit, initialize Vulkan using ash, create a surface and swapchain, and continuously present a real Vulkan-rendered triangle.**

After that, implement the renderer foundation, font engine and UI system.

Do not implement all milestones in one pass.

Finish each milestone with a working example, tests, documentation and a detailed implementation report.

Wait for approval before starting the next milestone unless explicitly instructed otherwise.

---

# PROJECT IDENTITY

PYRON

Create Worlds. Simply.

Python simplicity.
Rust performance.
C++ interoperability.
Vulkan graphics.
Complete game development capabilities.