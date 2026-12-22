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

# PYRON — Multiplayer, Networking & Advanced Engine Upgrade

You are the principal engine architect and senior systems programmer responsible for expanding PYRON into a production-oriented, Python-first 2D and 3D game engine.

## 1. Project identity

**Name:** PYRON  
**Tagline:** Create Worlds. Simply.

PYRON is a high-performance game development framework with:
- Python 3.11+ public API.
- Rust-first native engine architecture.
- Optional C++20 modules only when technically justified.
- Vulkan 1.3+ graphics backend.
- GLSL shaders compiled to SPIR-V.
- PyO3 and Maturin for Python bindings.
- winit and ash for windowing and Vulkan.
- Rapier for physics.
- cpal or an appropriate maintained backend for audio.

The goal of this upgrade is to add a complete multiplayer architecture while expanding the engine's gameplay, simulation, input and developer tooling systems.

**Critical requirement:** Support three gameplay configurations:

1. Local offline multiplayer on one computer.
2. LAN multiplayer between computers on a local network.
3. Online multiplayer over the internet.

These must share a coherent gameplay and session API wherever practical.

---

# 2. Architecture principles

Follow these rules:

- Rust handles performance-critical systems.
- Python handles game logic, configuration and scripting.
- C++ is optional, not mandatory.
- Avoid unnecessary duplication between languages.
- Minimize Python/native boundary crossings.
- Batch operations and release the GIL during safe native operations.
- Never expose raw native pointers in the beginner-facing API.
- Networking must not block the rendering or main game loop.
- Avoid unnecessary memory allocation in high-frequency networking and audio paths.
- Use clear ownership, resource lifetimes and thread-safety guarantees.
- Use fixed-timestep simulation where required.
- Use asynchronous loading and background processing where appropriate.
- Never claim a subsystem is complete without working tests and examples.

Do not rewrite existing functioning systems unnecessarily.

---

# 3. Multiplayer system — highest priority

Create a complete multiplayer framework.

## A. Local offline multiplayer

Support multiple players on one computer without requiring network sockets, internet access or a server.

Features:
- Multiple local player instances.
- Player joining and leaving.
- Keyboard and mouse assignment.
- Multiple gamepad/controller support.
- Independent input mappings per player.
- Player-specific actions and states.
- Player identification and player slots.
- Player spawning and despawning.
- Split-screen camera support.
- Shared-screen camera support.
- Configurable screen layouts.
- Player-specific HUD/UI.
- Local co-op gameplay.
- Local versus gameplay.
- Local multiplayer session management.

Support:
- Two-player split screen.
- Four-player split screen.
- Horizontal and vertical splits.
- Four-quadrant layouts.
- Shared camera following multiple players.
- Configurable viewport per player.

Do not assume that every player needs a separate keyboard. Support mixed keyboard/controller configurations.

Example API:

```python
import pyron

game = pyron.App("PYRON Local Multiplayer", 1280, 720)

session = pyron.LocalSession(max_players=4)

@session.on_player_join
def player_joined(player):
    print("Player joined:", player.id)

@session.on_player_leave
def player_left(player):
    print("Player left:", player.id)

@game.update
def update(dt):
    for player in session.players:
        movement = player.input.get_vector(
            "move_left",
            "move_right",
            "move_up",
            "move_down"
        )

        player.character.move(movement, dt)

game.run()
```

The API is illustrative. Validate the actual API design before stabilizing it.

## B. LAN multiplayer

Implement multiplayer over local Wi-Fi and Ethernet.

Features:
- Host a local multiplayer session.
- Join a session using IP and port.
- Automatic LAN server discovery.
- Broadcast discovery packets.
- Server advertisements.
- Session names.
- Player counts.
- Maximum player limits.
- Join requests.
- Password-protected sessions.
- Player identity.
- Connection status.
- Disconnect and reconnect.
- Host migration architecture where practical.
- Ping and latency monitoring.
- Connection timeout handling.
- Network error reporting.

Example:

```python
import pyron

game = pyron.App("PYRON LAN Game")

session = pyron.NetworkSession()

server = session.host(
    port=7777,
    max_players=8
)

@session.on_player_join
def on_join(player):
    print(player.name, "joined")

@session.on_player_leave
def on_leave(player):
    print(player.name, "left")

game.run()
```

Client:

```python
import pyron

game = pyron.App("PYRON LAN Client")

session = pyron.NetworkSession()

session.join(
    address="192.168.1.10",
    port=7777,
    player_name="Player 2"
)

game.run()
```

Create a separate server browser example.

## C. Online multiplayer

Design the architecture to support internet multiplayer.

Features:
- Dedicated server mode.
- Client/server architecture.
- Secure connection establishment.
- Connection authentication.
- Player identity and permissions.
- Server-side player limits.
- Reconnection.
- Session management.
- Server discovery through an optional backend.
- Matchmaking integration points.
- NAT traversal and relay integration points.
- Server browser integration.
- Region and latency information.
- Server configuration.
- Graceful shutdown.
- Server logs and diagnostics.

Do not require an external account or cloud service to use PYRON's core networking.

Online matchmaking and cloud services should be optional integrations.

Do not implement a fragile custom authentication or encryption system. Use established, maintained cryptographic and networking implementations.

---

# 4. Networking architecture

Build networking as a native Rust subsystem.

Suggested Rust crate:

`native/rust/crates/pyron-network/`

Suggested modules:

```text
pyron-network/
├── src/
│   ├── lib.rs
│   ├── transport/
│   ├── protocol/
│   ├── connection/
│   ├── session/
│   ├── discovery/
│   ├── client/
│   ├── server/
│   ├── replication/
│   ├── synchronization/
│   ├── prediction/
│   ├── interpolation/
│   ├── rollback/
│   ├── serialization/
│   ├── security/
│   ├── bandwidth/
│   ├── metrics/
│   └── error.rs
└── tests/
```

This is a proposed organization, not a requirement to create empty modules.

## Transport selection

Evaluate maintained options such as:

- ENet-compatible reliable UDP.
- A suitable Rust ENet implementation.
- netcode.io-compatible secure UDP.
- Other maintained game networking transports if they provide a clear technical advantage.

Official references:
- ENet Rust bindings: https://docs.rs/enet/
- Rusty ENet: https://docs.rs/rusty_enet/
- Netcode: https://docs.rs/netcode-official/

Before choosing:
1. Inspect maintenance activity.
2. Check license compatibility.
3. Check platform support.
4. Check security history.
5. Check interoperability.
6. Benchmark performance.
7. Check whether the library is suitable for PyO3 integration.

Do not select a dependency just because it is popular.

Prefer a transport abstraction so PYRON can change its underlying transport without changing the Python game API.

## Packet delivery

Support multiple delivery semantics:

- Reliable ordered messages.
- Reliable unordered messages where supported.
- Unreliable messages.
- Unreliable sequenced messages.
- Independent communication channels.

Examples:
- Player movement: unreliable sequenced.
- Chat: reliable ordered.
- Match state changes: reliable.
- Frequent snapshots: unreliable sequenced.
- Inventory transactions: reliable.

Use packet sequence numbers, acknowledgements, timeouts and congestion controls appropriate to the selected transport.

Do not use TCP for every real-time gameplay message by default.

## Serialization

Implement an efficient, versioned binary serialization system.

Requirements:
- Compact packet representation.
- Explicit protocol version.
- Message type identifiers.
- Bounds checking.
- Validation of untrusted packet input.
- Safe handling of malformed data.
- Configurable size limits.
- Efficient batch serialization.
- Backward-compatibility strategy.

Do not deserialize arbitrary untrusted data into unrestricted Python objects.

Provide a Python-friendly message API without exposing raw packet buffers as the default interface.

---

# 5. Multiplayer gameplay synchronization

Implement reusable game networking primitives.

## Entity replication

Support:
- Network entity IDs.
- Entity ownership.
- Spawn messages.
- Despawn messages.
- Component replication.
- Replication filters.
- Network relevancy.
- Interest management.
- Visibility-based replication.
- State snapshots.
- Delta compression where beneficial.
- Network authority.
- Replication frequency controls.

Example target:

```python
player = world.spawn(
    pyron.NetworkIdentity(owner="server"),
    pyron.Transform(),
    pyron.NetworkTransform()
)
```

## Authority models

Support:
- Server-authoritative simulation.
- Client-owned entities with server validation.
- Host-authoritative LAN games.
- Shared local simulation for offline multiplayer.

Default online gameplay should be server-authoritative.

Never trust client-provided movement, inventory, damage, currency or score as authoritative.

## Prediction and interpolation

Implement:
- Client-side prediction architecture.
- Server reconciliation.
- Snapshot interpolation.
- Remote entity interpolation.
- Configurable interpolation delay.
- Fixed simulation ticks.
- Input buffering.
- Sequence-numbered inputs.
- Prediction error metrics.

## Rollback-ready architecture

Design systems to allow future rollback networking.

Consider:
- Deterministic simulation requirements.
- Input history.
- State snapshots.
- State restoration.
- Replayable inputs.
- Stable entity IDs.
- Physics determinism limitations.

Do not claim Rapier or arbitrary Python gameplay code is deterministic across platforms without proof.

Rollback support should be introduced incrementally and documented with limitations.

---

# 6. ECS and game simulation integration

Expand the existing ECS architecture to support networking.

Features:
- Network entity identity.
- Replicated components.
- Local-only components.
- Server-only components.
- Client-only components.
- Ownership.
- Authority.
- Entity lifecycle synchronization.
- System execution groups.
- Fixed-timestep simulation.
- Deterministic update ordering where required.

Ensure offline multiplayer and network multiplayer can use the same gameplay systems.

A local game should not need a fake network connection simply to support multiple local players.

---

# 7. Unified player and input system

Create a unified player abstraction.

Support:
- Local player.
- Remote player.
- Server-controlled player.
- Spectator.
- Player controller.
- Gamepad assignment.
- Input action maps.
- Input contexts.
- Player-specific bindings.
- Input buffering.
- Input recording and replay.
- Input synchronization.

Example:

```python
player = pyron.Player.create(
    name="Player 1",
    controller=0
)

player.bind("jump", pyron.Key.SPACE)
player.bind("attack", pyron.Mouse.LEFT)
```

Remote players should receive replicated state and should not be assigned local physical input devices.

---

# 8. Multiplayer physics

Integrate Rapier with the networking architecture.

Features:
- 2D and 3D rigid bodies.
- Networked rigid-body state.
- Server-authoritative physics.
- Collision synchronization.
- Ownership rules.
- Physics snapshots.
- Interpolation.
- Prediction architecture.
- Server-side collision validation.
- Character controllers.
- Raycasts.
- Joints and constraints.
- Physics debug visualization.

Do not continuously replicate every physics property if a more efficient state representation is possible.

Use a fixed simulation timestep and clearly document synchronization limitations.

---

# 9. Multiplayer UI

Integrate multiplayer functionality with PYRON's UI system.

Build reusable widgets:

- Host Game.
- Join Game.
- LAN Server Browser.
- Player List.
- Player Name Input.
- Lobby.
- Ready Button.
- Connection Status.
- Ping Indicator.
- Network Error Dialog.
- Reconnect Button.
- Chat Window.
- Server Browser.
- Session Password Input.
- Player Count.
- Match Status.

Example target:

```python
ui.begin()

with ui.panel(width=500):
    ui.label("Multiplayer")

    if ui.button("Host LAN Game"):
        multiplayer.host(port=7777)

    if ui.button("Find LAN Games"):
        multiplayer.discover()

    for server in multiplayer.servers:
        if ui.button(f"Join {server.name}"):
            multiplayer.join(server)

ui.end()
```

UI must correctly consume input before gameplay so a UI click does not accidentally trigger gameplay.

---

# 10. Chat and lobby system

Implement optional multiplayer conveniences:

- Lobby creation.
- Lobby joining.
- Lobby member list.
- Ready states.
- Player name and color.
- Chat messages.
- Host controls.
- Session configuration.
- Game-start event.
- Player disconnect notifications.
- Lobby state synchronization.

Keep matchmaking and online lobby services independent from the basic LAN lobby implementation.

---

# 11. Multiplayer security

Treat all network input as untrusted.

Implement:
- Packet validation.
- Connection limits.
- Message size limits.
- Authentication hooks.
- Replay protection where supported.
- Secure transport integration.
- Rate limiting.
- Malformed packet handling.
- Server-side gameplay validation.
- Resource exhaustion protection.
- Safe disconnect handling.

Never expose private keys or server secrets to client-side Python scripts.

Do not invent cryptographic primitives.

Document the difference between transport encryption, authentication and gameplay authority.

---

# 12. Networking diagnostics

Create a dedicated network profiler.

Display:
- Ping / RTT.
- Jitter.
- Packet loss.
- Incoming bandwidth.
- Outgoing bandwidth.
- Packets per second.
- Bytes per second.
- Connection state.
- Server tick rate.
- Snapshot rate.
- Interpolation delay.
- Prediction corrections.
- Reliable message queue.
- Active players.
- Replicated entities.

Provide:

```python
stats = session.network_stats

print(stats.ping)
print(stats.packet_loss)
print(stats.upload_rate)
print(stats.download_rate)
```

Integrate diagnostics with PYRON's developer overlay.

---

# 13. Other recommended engine systems

Use this upgrade to establish additional foundational game systems.

## A. Save and serialization

- Save game state.
- Load game state.
- Versioned save files.
- Player profiles.
- Configuration persistence.
- Scene serialization.
- Entity serialization.
- Async save/load.
- Safe error handling.

## B. Replay and recording

- Record local gameplay inputs.
- Replay recorded sessions.
- Store deterministic simulation inputs where possible.
- Capture game events.
- Debug desynchronization.
- Export replay files.

Do not promise deterministic replays for arbitrary Python gameplay until verified.

## C. Localization

- Translation files.
- String identifiers.
- Runtime language switching.
- Unicode.
- Font fallback.
- UTF-8.
- Right-to-left text architecture.
- Pluralization.
- Locale-aware formatting.

Ensure Tamil text rendering and measurement work correctly through the font and UI systems.

## D. Animation and character systems

- Animation state machines.
- Animation blending.
- Skeletal animation.
- 2D animation.
- 3D animation.
- Character controllers.
- Root motion where supported.
- Networked animation state.

## E. Particles and effects

- 2D and 3D particle systems.
- GPU particles where justified.
- Emitters.
- Lifetimes.
- Forces.
- Collision options.
- Networked effect events.

Do not replicate every particle individually. Replicate suitable effect events and parameters.

## F. Game services

Create integration points for:
- Achievements.
- Leaderboards.
- Player profiles.
- Matchmaking.
- Server lists.
- Cloud saves.
- Statistics.

Keep third-party services optional.

---

# 14. Suggested repository additions

Integrate these into the existing repository instead of duplicating existing modules.

```text
native/rust/crates/
├── pyron-network/
├── pyron-netcode/
├── pyron-replication/
├── pyron-session/
├── pyron-replay/
├── pyron-serialization/
└── pyron-save/

python/src/pyron/
├── multiplayer/
│   ├── __init__.py
│   ├── local.py
│   ├── network.py
│   ├── session.py
│   ├── player.py
│   ├── lobby.py
│   ├── discovery.py
│   ├── replication.py
│   ├── chat.py
│   └── stats.py
├── replay/
├── save/
├── localization/
└── services/

examples/
├── multiplayer/
│   ├── local_two_player.py
│   ├── local_four_player.py
│   ├── split_screen.py
│   ├── shared_camera.py
│   ├── lan_host.py
│   ├── lan_client.py
│   ├── lan_discovery.py
│   ├── online_client.py
│   ├── dedicated_server.py
│   ├── lobby.py
│   ├── chat.py
│   └── network_debug.py

tests/
├── multiplayer/
├── networking/
├── replication/
├── synchronization/
├── serialization/
├── security/
├── replay/
└── integration/
```

Only create modules when implementing them.

---

# 15. Required demonstration projects

Build complete runnable examples, not just API stubs.

### Demo 1: Local two-player game
- Two players.
- One keyboard and one gamepad.
- Separate controls.
- Shared-screen camera.
- No network connection.

### Demo 2: Four-player split-screen
- Four independent players.
- Four viewports.
- Independent cameras.
- Controller assignment.
- Player-specific UI.

### Demo 3: LAN multiplayer
- One computer hosts.
- Another computer joins.
- Players move in a shared world.
- Player positions synchronize.
- Disconnect handling works.

### Demo 4: LAN discovery
- Automatically discover local servers.
- Display available sessions.
- Join selected server.
- Handle failed connections.

### Demo 5: Dedicated server
- Run server without a graphics window.
- Connect multiple clients.
- Server controls authoritative simulation.
- Clients receive snapshots.

### Demo 6: Networked physics
- Multiple players.
- Rigid bodies and collision.
- Server-authoritative physics.
- Remote interpolation.

### Demo 7: Multiplayer lobby
- Player list.
- Ready status.
- Chat.
- Host controls.
- Start game.

---

# 16. Testing and benchmarking

Create tests for:

- Multiple local players.
- Controller assignment.
- Split-screen rendering.
- LAN host and client.
- LAN discovery.
- Connection failure.
- Connection timeout.
- Disconnect and reconnect.
- Packet loss.
- Packet reordering.
- High latency.
- Jitter.
- Malformed packets.
- Serialization limits.
- Authentication failures.
- Entity spawning and despawning.
- Replication correctness.
- Prediction correction.
- Server shutdown.
- Client shutdown.
- Dedicated server operation.

Build a network simulation test harness that can introduce configurable latency, packet loss, jitter, duplication and reordering.

Benchmark:
- CPU time per network tick.
- Memory per connection.
- Bandwidth per player.
- Replication cost.
- Packet processing throughput.
- Python/native boundary overhead.

Do not use localhost-only tests as proof that LAN or internet multiplayer works.

---

# 17. Development order

Implement in this order:

1. Inspect current repository and architecture.
2. Identify existing player, input, ECS, physics and UI implementations.
3. Implement unified player identity and local-player management.
4. Implement local two-player offline multiplayer.
5. Implement gamepad assignment and multiple controllers.
6. Implement split-screen and shared-camera support.
7. Design transport abstraction and select a maintained networking backend.
8. Implement basic LAN host/client communication.
9. Implement LAN discovery and server browser.
10. Implement sessions and player lifecycle.
11. Implement message serialization and validation.
12. Implement ECS entity replication.
13. Implement server authority and snapshots.
14. Implement interpolation and prediction foundations.
15. Integrate Rapier networking.
16. Implement dedicated server mode.
17. Add security and networking diagnostics.
18. Implement lobby, chat and UI integration.
19. Add replay, save and localization systems.
20. Benchmark, test, document and package.

Do not skip the local multiplayer milestones to jump straight into online multiplayer.

---

# 18. Python API quality

Keep the API simple enough for beginners.

Target example:

```python
import pyron

game = pyron.App(
    title="PYRON Multiplayer",
    width=1280,
    height=720
)

session = pyron.multiplayer.local(
    max_players=2
)

player1 = session.add_player(
    name="Player 1",
    controller="keyboard"
)

player2 = session.add_player(
    name="Player 2",
    controller=0
)

@game.update
def update(dt):
    for player in session.players:
        player.update(dt)

@game.draw
def draw():
    for player in session.players:
        player.draw()

game.run()
```

This is a design target, not an instruction to copy an unverified API.

Keep advanced features discoverable without making the beginner API complicated.

---

# 19. Coding agent execution rules

Before writing code:

1. Inspect the repository.
2. Read its existing architecture and documentation.
3. Identify completed and incomplete systems.
4. Check existing dependency versions and licenses.
5. Identify architectural conflicts.
6. Produce a concise implementation plan.
7. Explain any necessary architecture changes.

For every milestone:

1. Implement working native functionality.
2. Add Python bindings.
3. Add unit tests.
4. Add integration tests.
5. Run the relevant example.
6. Benchmark when performance matters.
7. Update documentation.
8. Update the roadmap.
9. Report actual results and known limitations.

Do not:
- Generate hundreds of empty files.
- Add fake or placeholder networking implementations.
- Use blocking network calls in the render loop.
- Claim online multiplayer works after only testing localhost.
- Trust client-side game state.
- Implement cryptography from scratch.
- Rewrite the existing renderer unnecessarily.
- Break the existing 2D or 3D APIs.

## First execution task

Start by auditing the current PYRON repository.

Determine:
- Whether player identity already exists.
- Whether the input system supports multiple controllers.
- Whether ECS supports entity ownership.
- Whether split-screen rendering is possible.
- Whether fixed-timestep simulation exists.
- Whether Rapier is integrated.
- Whether networking dependencies already exist.
- Whether the Python bindings can safely expose asynchronous session operations.

Then implement **Milestone 1: two-player offline multiplayer**.

The first successful demonstration must show two independently controlled characters in the same running game, with separate player inputs and no network connection.

After that works, implement four-player support, then LAN host/client networking.

Do not proceed to the next major milestone without reporting the completed work and waiting for approval.

**Final objective:** PYRON should let a beginner create a local co-op game with a few Python lines, while advanced developers can build LAN and online multiplayer games using native high-performance networking systems.