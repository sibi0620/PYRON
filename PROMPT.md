\# PYRON

\## Complete Game Development Framework – Master Engineering Specification



\*\*Tagline:\*\* Create Worlds. Simply.



\*\*Project type:\*\* Open-source, high-performance, Python game development framework.



\*\*Primary graphics backend:\*\* Vulkan 1.3+



\*\*Public programming language:\*\* Python 3.11+



\*\*Native implementation:\*\* Rust + C++20



\*\*Target:\*\* Complete 2D and 3D game development.



\*\*API inspiration:\*\* raylib simplicity, with a more extensive native engine architecture.



\---



\# PART 1 — PROJECT VISION



\## 1.1 Mission



Build PYRON as a modern, beginner-friendly, high-performance game development framework that allows developers to create complete 2D and 3D games using Python.



PYRON must combine:



\- The simplicity of raylib.

\- The performance of native Rust and C++.

\- The graphics capabilities of Vulkan.

\- The flexibility of Python.

\- The extensibility of a professional game framework.



PYRON must not be just a Vulkan wrapper.



It must provide a complete game development environment with rendering, input, physics, audio, animation, asset management, cameras, scenes, materials, debugging and other essential game development systems.



\## 1.2 Main objectives



1\. Beginner-friendly Python API.

2\. High-performance native engine.

3\. Full 2D rendering.

4\. Full 3D rendering.

5\. Vulkan-powered GPU architecture.

6\. Multithreaded processing.

7\. Efficient memory management.

8\. Modular architecture.

9\. Cross-platform support.

10\. Professional documentation.

11\. Reproducible builds.

12\. Extensive testing and benchmarks.



\## 1.3 Development philosophy



Follow these principles:



\- Python for simplicity.

\- Rust for the primary engine implementation.

\- C++ for specialized native modules.

\- Vulkan for GPU rendering.

\- Native code for performance-critical operations.

\- Data-oriented design for performance.

\- Modular architecture for extensibility.

\- Clear abstractions for beginners.



Never sacrifice correctness for simplicity or performance.



\---



\# PART 2 — TECHNOLOGY STACK



\## 2.1 Programming languages



| Technology | Purpose |

|---|---|

| Python 3.11+ | Public API and gameplay scripting |

| Rust | Primary native engine |

| C++20 | Specialized native modules |

| GLSL | Shader development |

| SPIR-V | Compiled shader representation |

| CMake | C++ build system |

| Cargo | Rust build system |



\## 2.2 Python integration



Use:



\- PyO3 for Rust-Python bindings.

\- Maturin for Python extension building.

\- NumPy interoperability where useful.

\- Python typing and dataclasses for public APIs.

\- C ABI for communication with independent native C++ modules.

\- pybind11 only when direct C++ Python bindings are justified.



The public Python API must not depend on the internal implementation language.



\## 2.3 Rust ecosystem



Evaluate and use appropriate libraries:



| Library | Responsibility |

|---|---|

| ash | Low-level Vulkan bindings |

| winit | Window and event management, if selected |

| glam | Vector and matrix mathematics |

| rayon | Parallel processing |

| crossbeam | Concurrency utilities |

| image | Image loading |

| gltf | glTF asset loading |

| naga or shaderc | Shader compilation options |

| PyO3 | Python bindings |

| tracing | Logging and diagnostics |



Select dependencies based on actual compatibility and maintenance status.



Avoid introducing unnecessary dependencies.



\## 2.4 C++ ecosystem



Use C++20 for specialized modules.



Potential components:



\- Native third-party library integration.

\- High-performance geometry processing.

\- Specialized asset importers.

\- Optional native utilities.

\- Existing C++ ecosystem integrations.



C++ modules must communicate through well-defined interfaces.



Do not duplicate Rust engine functionality without measurable justification.



\## 2.5 Graphics



Primary API: Vulkan 1.3.



Support:



\- Vulkan device capability detection.

\- Validation layers.

\- Dynamic rendering where supported.

\- Synchronization2 where supported.

\- Descriptor indexing where supported.

\- Timeline semaphores where supported.

\- Compute shaders.

\- Graphics and transfer queues.

\- GPU memory management.



Treat optional Vulkan features as capability-dependent, not guaranteed.



Use GLSL initially and compile to SPIR-V.



\## 2.6 External libraries



Evaluate suitable mature libraries for:



\- Windowing.

\- Physics.

\- Audio.

\- Font rendering.

\- Image decoding.

\- Model import.

\- Compression.



Prefer integrating proven libraries over unnecessarily implementing complex subsystems from scratch.



\---



\# PART 3 — HIGH-LEVEL ARCHITECTURE



Create a layered architecture.



\## 3.1 Python API layer



Responsibilities:



\- Application creation.

\- Game loop interface.

\- Drawing functions.

\- Input functions.

\- Camera interfaces.

\- Scene management interfaces.

\- Asset interfaces.

\- Audio interfaces.

\- Physics interfaces.

\- Developer-facing tools.



\## 3.2 Binding layer



Responsibilities:



\- Python/native communication.

\- Resource handles.

\- Error conversion.

\- Object lifetime management.

\- Batch operations.

\- Efficient data transfer.

\- GIL management.



Use safe abstractions and avoid exposing raw pointers to ordinary users.



\## 3.3 Rust engine layer



Responsibilities:



\- Engine runtime.

\- ECS.

\- Job system.

\- Resource manager.

\- Renderer orchestration.

\- Vulkan backend.

\- Scene systems.

\- Math.

\- Animation.

\- Asset processing.

\- Performance-critical calculations.



\## 3.4 C++ native layer



Responsibilities:



\- Specialized native integrations.

\- Selected performance-critical algorithms.

\- External native library bridges.

\- Optional advanced processing modules.



\## 3.5 GPU layer



Responsibilities:



\- Rendering.

\- Compute operations.

\- GPU buffers.

\- Textures.

\- Render targets.

\- Shader execution.

\- Synchronization.

\- Resource lifetime.



\---



\# PART 4 — COMPLETE REPOSITORY FILE STRUCTURE



Create the following repository structure as the initial architectural target.



```text

PYRON/

│

├── README.md

├── LICENSE

├── CONTRIBUTING.md

├── CODE\_OF\_CONDUCT.md

├── SECURITY.md

├── CHANGELOG.md

├── ROADMAP.md

├── AUTHORS.md

├── .gitignore

├── .editorconfig

├── .gitattributes

│

├── pyproject.toml

├── Cargo.toml

├── Cargo.lock

├── CMakeLists.txt

├── Makefile

│

├── .github/

│   ├── workflows/

│   │   ├── rust.yml

│   │   ├── cpp.yml

│   │   ├── python.yml

│   │   ├── integration.yml

│   │   ├── benchmarks.yml

│   │   └── release.yml

│   ├── ISSUE\_TEMPLATE/

│   └── PULL\_REQUEST\_TEMPLATE.md

│

├── python/

│   └── src/

│       └── pyron/

│           ├── \_\_init\_\_.py

│           ├── app.py

│           ├── config.py

│           ├── errors.py

│           ├── constants.py

│           ├── colors.py

│           ├── math.py

│           ├── window.py

│           ├── input.py

│           ├── timing.py

│           ├── resources.py

│           ├── assets.py

│           ├── audio.py

│           ├── physics.py

│           ├── scene.py

│           ├── camera.py

│           │

│           ├── graphics/

│           │   ├── \_\_init\_\_.py

│           │   ├── renderer.py

│           │   ├── drawing.py

│           │   ├── texture.py

│           │   ├── sprite.py

│           │   ├── mesh.py

│           │   ├── material.py

│           │   ├── lighting.py

│           │   ├── shader.py

│           │   ├── camera2d.py

│           │   ├── camera3d.py

│           │   ├── render\_target.py

│           │   └── postprocess.py

│           │

│           ├── animation/

│           │   ├── \_\_init\_\_.py

│           │   ├── sprite\_animation.py

│           │   ├── skeletal.py

│           │   └── animator.py

│           │

│           ├── debug/

│           │   ├── \_\_init\_\_.py

│           │   ├── overlay.py

│           │   ├── profiler.py

│           │   └── statistics.py

│           │

│           ├── native/

│           │   ├── \_\_init\_\_.py

│           │   └── loader.py

│           │

│           └── types/

│               ├── \_\_init\_\_.py

│               └── pyron.pyi

│

├── native/

│   │

│   ├── rust/

│   │   ├── Cargo.toml

│   │   └── crates/

│   │       │

│   │       ├── pyron-core/

│   │       │   ├── Cargo.toml

│   │       │   └── src/

│   │       │       ├── lib.rs

│   │       │       ├── engine.rs

│   │       │       ├── lifecycle.rs

│   │       │       ├── config.rs

│   │       │       ├── error.rs

│   │       │       └── logging.rs

│   │       │

│   │       ├── pyron-renderer/

│   │       │   ├── Cargo.toml

│   │       │   └── src/

│   │       │       ├── lib.rs

│   │       │       ├── renderer.rs

│   │       │       ├── frame.rs

│   │       │       ├── render\_graph.rs

│   │       │       ├── pipeline.rs

│   │       │       ├── material.rs

│   │       │       ├── resources.rs

│   │       │       ├── camera.rs

│   │       │       ├── batching.rs

│   │       │       └── culling.rs

│   │       │

│   │       ├── pyron-vulkan/

│   │       │   ├── Cargo.toml

│   │       │   └── src/

│   │       │       ├── lib.rs

│   │       │       ├── instance.rs

│   │       │       ├── device.rs

│   │       │       ├── surface.rs

│   │       │       ├── swapchain.rs

│   │       │       ├── command.rs

│   │       │       ├── sync.rs

│   │       │       ├── descriptor.rs

│   │       │       ├── buffer.rs

│   │       │       ├── texture.rs

│   │       │       ├── pipeline.rs

│   │       │       ├── memory.rs

│   │       │       └── validation.rs

│   │       │

│   │       ├── pyron-2d/

│   │       │   ├── Cargo.toml

│   │       │   └── src/

│   │       │       ├── lib.rs

│   │       │       ├── primitives.rs

│   │       │       ├── sprites.rs

│   │       │       ├── text.rs

│   │       │       ├── camera.rs

│   │       │       ├── batching.rs

│   │       │       └── animation.rs

│   │       │

│   │       ├── pyron-3d/

│   │       │   ├── Cargo.toml

│   │       │   └── src/

│   │       │       ├── lib.rs

│   │       │       ├── mesh.rs

│   │       │       ├── model.rs

│   │       │       ├── camera.rs

│   │       │       ├── material.rs

│   │       │       ├── lighting.rs

│   │       │       ├── shadows.rs

│   │       │       └── environment.rs

│   │       │

│   │       ├── pyron-ecs/

│   │       ├── pyron-assets/

│   │       ├── pyron-physics/

│   │       ├── pyron-audio/

│   │       ├── pyron-animation/

│   │       ├── pyron-input/

│   │       ├── pyron-window/

│   │       ├── pyron-math/

│   │       ├── pyron-jobs/

│   │       ├── pyron-debug/

│   │       └── pyron-python/

│   │

│   └── cpp/

│       ├── CMakeLists.txt

│       ├── include/

│       │   └── pyron/

│       │       ├── pyron\_abi.h

│       │       ├── geometry.h

│       │       ├── native\_utils.h

│       │       └── asset\_processing.h

│       ├── src/

│       │   ├── geometry.cpp

│       │   ├── native\_utils.cpp

│       │   └── asset\_processing.cpp

│       └── tests/

│

├── shaders/

│   ├── common/

│   ├── 2d/

│   │   ├── sprite.vert

│   │   ├── sprite.frag

│   │   ├── primitive.vert

│   │   └── primitive.frag

│   │

│   ├── 3d/

│   │   ├── mesh.vert

│   │   ├── mesh.frag

│   │   ├── pbr.vert

│   │   ├── pbr.frag

│   │   ├── shadow.vert

│   │   └── shadow.frag

│   │

│   ├── compute/

│   ├── postprocess/

│   └── compiled/

│

├── examples/

│   ├── getting\_started/

│   ├── 2d/

│   ├── 3d/

│   ├── physics/

│   ├── audio/

│   ├── animation/

│   ├── shaders/

│   └── advanced/

│

├── tests/

│   ├── python/

│   ├── rust/

│   ├── cpp/

│   ├── integration/

│   ├── rendering/

│   └── assets/

│

├── benchmarks/

│   ├── python/

│   ├── native/

│   ├── rendering/

│   ├── memory/

│   └── results/

│

├── docs/

│   ├── index.md

│   ├── installation/

│   ├── getting\_started/

│   ├── architecture/

│   ├── api/

│   ├── tutorials/

│   ├── graphics/

│   ├── native/

│   ├── performance/

│   └── contributing/

│

├── tools/

│   ├── build.py

│   ├── compile\_shaders.py

│   ├── package.py

│   ├── generate\_docs.py

│   └── benchmark.py

│

└── build/

```



This is the target structure, not a requirement to create hundreds of empty files immediately. Create modules when their phases begin.



\---



\# PART 5 — ENGINE DEVELOPMENT PHASES



Every phase must have:



1\. Architecture inspection.

2\. Implementation plan.

3\. Implementation.

4\. Automated tests.

5\. Manual verification where necessary.

6\. Documentation.

7\. Performance measurements where applicable.

8\. Completion report.



Never mark a phase complete merely because code compiles.



\## PHASE 0 — Research and technical architecture



Goal: Establish a technically sound foundation.



Tasks:



\- Research Vulkan 1.3 architecture.

\- Evaluate Rust Vulkan bindings.

\- Evaluate C++ integration requirements.

\- Evaluate Python binding architecture.

\- Choose windowing and event libraries.

\- Evaluate physics and audio libraries.

\- Define ownership and memory models.

\- Design module dependencies.

\- Design cross-platform architecture.

\- Define public API conventions.

\- Create architecture decision records.



Deliverables:



\- `docs/architecture/overview.md`

\- `docs/architecture/native-design.md`

\- `docs/architecture/rendering.md`

\- `docs/architecture/decisions/`

\- `ROADMAP.md`



Exit criteria: All core technology choices and module boundaries are documented.



\## PHASE 1 — Repository and build infrastructure



Implement:



\- Python package configuration.

\- Rust workspace.

\- C++ CMake project.

\- Maturin configuration.

\- Native extension loading.

\- Build profiles.

\- Debug and release configurations.

\- Dependency management.

\- Formatting tools.

\- Static analysis.

\- Continuous integration foundation.



Required commands:



```bash

cargo check --workspace

cargo test --workspace

cargo build --release

```



```bash

cmake -S native/cpp -B build/cpp

cmake --build build/cpp

```



```bash

python -m pip install maturin

maturin develop

```



Exit criteria: Python can import PYRON and call a real native function.



\## PHASE 2 — Native Python binding system



Implement:



\- PyO3 module.

\- Native resource handles.

\- Rust/Python type conversions.

\- Error propagation.

\- GIL release for safe native operations.

\- Buffer interoperability.

\- Batch argument transfer.

\- Native module version checking.

\- Resource ownership.

\- Safe shutdown.



Create an initial native module:



```python

import pyron



print(pyron.native\_version())

print(pyron.get\_backend\_info())

```



Exit criteria: Native extension functions are callable and tested from Python.



\## PHASE 3 — Core engine runtime



Implement in Rust:



\- Engine lifecycle.

\- Application state.

\- Game loop.

\- Frame timing.

\- Delta time.

\- Fixed timestep support.

\- Variable timestep support.

\- Event processing.

\- Logging.

\- Configuration.

\- Error management.

\- Resource registry.

\- Shutdown and cleanup.



Provide:



```python

import pyron



app = pyron.App(

&#x20;   title="PYRON",

&#x20;   width=1280,

&#x20;   height=720

)



app.run()

```



Exit criteria: A native-powered application runs reliably without a rendering dependency being falsely claimed as complete.



\## PHASE 4 — Window and input system



Implement:



\- Window creation.

\- Window destruction.

\- Resizing.

\- Fullscreen.

\- Window position.

\- Window title.

\- VSync settings.

\- High-DPI handling.

\- Keyboard events.

\- Mouse events.

\- Mouse wheel.

\- Gamepad input.

\- Input state.

\- Input mapping.

\- Event callbacks.



Provide:



```python

if pyron.is\_key\_down(pyron.KEY\_SPACE):

&#x20;   print("Jump")

```



Exit criteria: Input and window operations work through the public Python API.



\## PHASE 5 — Vulkan foundation



Implement the native Vulkan backend.



Submodules:



\- Instance creation.

\- Validation layers.

\- Debug messenger.

\- Physical device selection.

\- Queue family selection.

\- Logical device.

\- Surface creation.

\- Swapchain.

\- Swapchain recreation.

\- Image views.

\- Command pools.

\- Command buffers.

\- Semaphores.

\- Fences.

\- Frame synchronization.

\- Memory allocation.

\- Render pass or dynamic rendering architecture.

\- Graphics pipeline.

\- Shader loading.

\- Buffer allocation.



Use validation layers in development builds.



Implement correct resource destruction and synchronization.



First rendering milestone:



1\. Create a window.

2\. Initialize Vulkan.

3\. Create a swapchain.

4\. Render a triangle.

5\. Render a colored rectangle.

6\. Handle resizing.

7\. Shut down without validation errors.



Exit criteria: The triangle application works on supported Vulkan hardware and has a tested lifecycle.



\## PHASE 6 — GPU resource management



Implement:



\- GPU buffer abstraction.

\- Vertex buffers.

\- Index buffers.

\- Uniform buffers.

\- Storage buffers.

\- Texture allocation.

\- Image layouts.

\- Samplers.

\- Descriptor sets.

\- Descriptor pools.

\- Pipeline layouts.

\- Shader modules.

\- GPU memory allocation.

\- Staging buffers.

\- Resource caching.

\- Deferred destruction.

\- Resource lifetime tracking.



Optimize allocation and synchronization.



Exit criteria: Upload, use and safely release GPU resources.



\## PHASE 7 — Complete 2D rendering



Build the complete 2D API.



\### Primitives



\- Pixels.

\- Lines.

\- Rectangles.

\- Rounded rectangles.

\- Circles.

\- Ellipses.

\- Triangles.

\- Polygons.

\- Arcs.

\- Bezier curves.

\- Gradients.



\### Textures



\- Load textures.

\- Unload textures.

\- Draw textures.

\- Texture filtering.

\- Texture wrapping.

\- Alpha blending.

\- Texture modulation.

\- Render targets.

\- Texture atlases.



\### Sprites



\- Sprite rendering.

\- Sprite sheets.

\- Sprite animation.

\- Sprite flipping.

\- Sprite rotation.

\- Sprite scaling.

\- Sprite batching.

\- Sprite origins.



\### Cameras



\- Camera2D.

\- Camera movement.

\- Camera rotation.

\- Zoom.

\- Screen/world conversion.

\- Viewports.



\### Text



\- Font loading.

\- Font rendering.

\- Font sizing.

\- Text alignment.

\- Text measurement.

\- Font atlases.

\- Unicode support.



\### Additional features



\- Scissor clipping.

\- Layers.

\- Draw ordering.

\- Debug drawing.

\- Particle rendering.



Provide a consistent API:



```python

import pyron



game = pyron.App("PYRON 2D", 1280, 720)



player = pyron.load\_texture("assets/player.png")



@game.draw

def draw():

&#x20;   pyron.clear\_background(pyron.DARK\_GRAY)



&#x20;   pyron.draw\_rectangle(

&#x20;       50, 50, 200, 100, pyron.RED

&#x20;   )



&#x20;   pyron.draw\_circle(

&#x20;       400, 200, 50, pyron.BLUE

&#x20;   )



&#x20;   pyron.draw\_texture(player, 500, 100)



game.run()

```



Exit criteria: Build and run a complete small 2D game without directly using Vulkan.



\## PHASE 8 — Complete 3D rendering



\### Cameras



\- Perspective camera.

\- Orthographic camera.

\- Free camera.

\- First-person camera.

\- Third-person camera.

\- Camera controllers.

\- View and projection matrices.



\### Geometry



\- Mesh abstraction.

\- Vertex formats.

\- Index buffers.

\- Primitive generation.

\- Cubes.

\- Spheres.

\- Planes.

\- Cylinders.

\- Capsules.

\- Custom mesh creation.

\- Mesh transformations.

\- Mesh optimization.



\### Models



\- OBJ loading.

\- glTF 2.0 loading.

\- GLB loading.

\- Mesh hierarchy.

\- Model materials.

\- Model animation data.

\- Resource caching.



\### Materials



\- Basic materials.

\- Textures.

\- Material properties.

\- Normal maps.

\- Metallic maps.

\- Roughness maps.

\- Alpha materials.



\### Lighting



\- Directional lights.

\- Point lights.

\- Spotlights.

\- Ambient lighting.

\- Basic shadow mapping.

\- Normal mapping.



\### Environment



\- Skyboxes.

\- Cubemaps.

\- Environment maps.

\- Fog.

\- Depth testing.

\- Face culling.



Example:



```python

import pyron



game = pyron.App("PYRON 3D", 1280, 720)



camera = pyron.Camera3D(

&#x20;   position=(5, 5, 5),

&#x20;   target=(0, 0, 0)

)



@game.draw

def draw():

&#x20;   pyron.clear\_background(pyron.BLACK)



&#x20;   with pyron.begin\_3d(camera):

&#x20;       pyron.draw\_cube(

&#x20;           position=(0, 0, 0),

&#x20;           size=(2, 2, 2),

&#x20;           color=pyron.RED

&#x20;       )



&#x20;       pyron.draw\_grid(10, 1)



game.run()

```



Exit criteria: Create and run a functioning 3D scene with models, materials, camera and lighting.



\## PHASE 9 — ECS and scene management



Implement a native ECS.



Features:



\- Entity creation.

\- Entity destruction.

\- Component registration.

\- Component storage.

\- Component queries.

\- Systems.

\- Entity hierarchy.

\- Transform hierarchy.

\- Scene creation.

\- Scene switching.

\- Scene serialization.

\- Scene loading.

\- Scene unloading.

\- Event systems.

\- Prefabs.



Use data-oriented storage and efficient iteration.



Expose simple Python interfaces without forcing beginners to understand ECS internals.



Exit criteria: Create a scene containing multiple entities and systems with tested lifecycle management.



\## PHASE 10 — Physics and collision



Integrate a suitable mature physics backend.



\### 2D physics



\- Rigid bodies.

\- Static bodies.

\- Dynamic bodies.

\- Collision shapes.

\- Collision detection.

\- Triggers.

\- Joints.

\- Raycasting.

\- Collision callbacks.



\### 3D physics



\- Rigid bodies.

\- Box colliders.

\- Sphere colliders.

\- Capsule colliders.

\- Mesh colliders.

\- Raycasting.

\- Character controllers.

\- Collision events.

\- Triggers.

\- Constraints.



Keep physics updates in a predictable fixed timestep.



Exit criteria: Functional 2D and 3D physics demos.



\## PHASE 11 — Audio system



Implement:



\- Audio device management.

\- Sound loading.

\- Sound playback.

\- Sound stopping.

\- Sound looping.

\- Volume control.

\- Pitch control.

\- Spatial audio.

\- 3D positioning.

\- Audio channels.

\- Music streaming.

\- Audio resource management.



Use native audio processing.



Exit criteria: A complete game can play sound effects and background music.



\## PHASE 12 — Animation system



Implement:



\- Sprite animation.

\- Animation clips.

\- Animation timelines.

\- Skeletal animation.

\- Bone hierarchies.

\- Keyframes.

\- Interpolation.

\- Animation blending.

\- Animation states.

\- glTF animation support.

\- Animation events.



Exit criteria: Demonstrate animated 2D sprites and animated 3D characters.



\## PHASE 13 — Advanced Vulkan rendering



Introduce advanced features progressively.



\### Rendering architecture



\- Render graph.

\- Multiple render targets.

\- Forward rendering.

\- Deferred rendering.

\- Render passes.

\- GPU resource barriers.

\- Compute pipelines.



\### Advanced graphics



\- Physically based rendering.

\- Metallic-roughness workflow.

\- Shadow mapping.

\- Cascaded shadow maps.

\- HDR.

\- Tone mapping.

\- Bloom.

\- SSAO.

\- Screen-space effects.

\- MSAA.

\- TAA where practical.

\- GPU instancing.

\- GPU particle systems.

\- Indirect rendering.

\- GPU culling.

\- Bindless resources where supported.



Advanced rendering features must be optional and capability-dependent.



Do not enable expensive rendering features by default.



Exit criteria: Advanced graphics demonstrations with validation and performance measurements.



\## PHASE 14 — Developer tools and profiling



Implement:



\- Debug overlay.

\- FPS counter.

\- Frame-time display.

\- CPU profiler.

\- GPU timing.

\- Memory profiler.

\- Resource inspector.

\- Entity inspector.

\- Draw-call counter.

\- Debug rendering.

\- Shader hot reloading.

\- Asset hot reloading.

\- Logging console.

\- Performance statistics.



Exit criteria: Developers can inspect and diagnose common engine performance problems.



\## PHASE 15 — Testing and optimization



Implement:



\- Python unit tests.

\- Rust unit tests.

\- C++ unit tests.

\- Native binding tests.

\- Integration tests.

\- Rendering tests.

\- GPU resource tests.

\- Memory safety tests.

\- Resource lifetime tests.

\- Cross-platform tests.

\- Performance regression tests.



Benchmark:



\- Python versus native computation.

\- Binding overhead.

\- Draw-call throughput.

\- Sprite batching.

\- Mesh rendering.

\- Asset loading.

\- Memory usage.

\- Multithreaded execution.

\- CPU frame time.

\- GPU frame time.



Do not publish performance claims without reproducible measurements.



Exit criteria: All core functionality is tested and documented.



\## PHASE 16 — Documentation and example projects



Build complete documentation.



Include:



\- Installation.

\- Quick start.

\- Python API.

\- Native architecture.

\- Vulkan architecture.

\- 2D development.

\- 3D development.

\- Physics.

\- Audio.

\- Animation.

\- ECS.

\- Asset pipeline.

\- Shaders.

\- Advanced rendering.

\- Profiling.

\- Deployment.

\- Troubleshooting.



Create example projects:



1\. Hello PYRON.

2\. Basic drawing.

3\. Pong.

4\. 2D platformer.

5\. Top-down shooter.

6\. Sprite animation.

7\. 2D particle system.

8\. 3D rotating cube.

9\. 3D model viewer.

10\. First-person controller.

11\. 3D lighting demo.

12\. 3D terrain demo.

13\. Physics playground.

14\. Audio demo.

15\. Small complete game.



Every example must be executable.



\## PHASE 17 — Packaging and release



Implement:



\- Python wheel building.

\- PyPI packaging.

\- Linux wheel builds.

\- Windows wheel builds.

\- macOS wheel builds where supported.

\- Native library packaging.

\- Platform detection.

\- Dependency checks.

\- Version compatibility.

\- Release automation.

\- Documentation publishing.

\- Changelog generation.



Provide source builds as well as precompiled wheels.



Prepare a stable release only after core functionality and compatibility testing.



\---



\# PART 6 — PUBLIC PYTHON API DESIGN



The public API should be consistent and beginner-friendly.



\## 6.1 Application API



```python

import pyron



game = pyron.App(

&#x20;   title="My Game",

&#x20;   width=1280,

&#x20;   height=720,

&#x20;   vsync=True

)



@game.update

def update(dt):

&#x20;   pass



@game.draw

def draw():

&#x20;   pass



game.run()

```



\## 6.2 Input API



```python

pyron.is\_key\_down(pyron.KEY\_W)

pyron.is\_key\_pressed(pyron.KEY\_SPACE)

pyron.is\_key\_released(pyron.KEY\_ESCAPE)



pyron.get\_mouse\_position()

pyron.is\_mouse\_button\_down(pyron.MOUSE\_LEFT)

```



\## 6.3 2D API



```python

pyron.draw\_rectangle(10, 10, 100, 100, pyron.RED)

pyron.draw\_circle(200, 200, 50, pyron.BLUE)

pyron.draw\_line(0, 0, 300, 300, pyron.WHITE)

pyron.draw\_text("Hello PYRON", 20, 20, 24, pyron.WHITE)

```



\## 6.4 3D API



```python

camera = pyron.Camera3D(

&#x20;   position=(5, 5, 5),

&#x20;   target=(0, 0, 0)

)



with pyron.begin\_3d(camera):

&#x20;   pyron.draw\_cube(

&#x20;       (0, 0, 0),

&#x20;       (1, 1, 1),

&#x20;       pyron.RED

&#x20;   )

```



\## 6.5 Resource API



```python

texture = pyron.load\_texture("player.png")

model = pyron.load\_model("character.glb")

font = pyron.load\_font("font.ttf")

sound = pyron.load\_sound("jump.wav")

```



\## 6.6 Advanced native API



Provide optional advanced access to:



\- Native ECS.

\- GPU resources.

\- Custom shaders.

\- Compute pipelines.

\- Native extensions.

\- Performance profiler.

\- Custom renderer modules.



Never require advanced users to bypass engine safety without a documented reason.



These API examples define the desired interface; implement and validate them as the relevant phases progress.



\---



\# PART 7 — PERFORMANCE ENGINEERING



Performance is a core architectural requirement.



\## 7.1 Native-first processing



Move suitable workloads into native code:



\- Rendering command preparation.

\- ECS iteration.

\- Physics calculations.

\- Animation calculations.

\- Asset decoding.

\- Geometry processing.

\- Resource management.

\- Multithreaded jobs.



Python should not perform per-vertex or per-pixel loops in performance-critical paths.



\## 7.2 Memory management



Implement:



\- Resource handles.

\- Explicit ownership.

\- RAII in C++.

\- Rust ownership and borrowing.

\- GPU allocation tracking.

\- Resource pooling where beneficial.

\- Deferred GPU destruction.

\- Avoid unnecessary allocations.

\- Efficient buffer layouts.



\## 7.3 Multithreading



Implement:



\- Native worker threads.

\- Job scheduler.

\- Task dependencies.

\- Parallel asset loading.

\- Parallel ECS systems where safe.

\- Render preparation.

\- Main-thread ownership for APIs that require it.



Do not call Python callbacks from arbitrary native worker threads without a carefully designed GIL and thread-safety strategy.



\## 7.4 Python/native boundary optimization



\- Batch commands.

\- Avoid excessive function calls.

\- Use contiguous arrays.

\- Avoid repeated conversions.

\- Reuse native resource handles.

\- Release the GIL for suitable native workloads.

\- Measure binding overhead.



\## 7.5 GPU optimization



\- Minimize unnecessary draw calls.

\- Use instancing.

\- Batch sprites.

\- Reuse pipelines.

\- Manage descriptors efficiently.

\- Avoid unnecessary synchronization.

\- Avoid GPU readbacks.

\- Use asynchronous uploads.

\- Measure CPU and GPU time independently.



\---



\# PART 8 — CROSS-PLATFORM SUPPORT



Initial targets:



\### Linux

\- x86\_64.

\- Vulkan-capable GPUs.

\- Common desktop Linux distributions.



\### Windows

\- Windows 10 and 11.

\- x86\_64.

\- Vulkan-capable GPUs.



\### macOS

\- Investigate Vulkan through MoltenVK.

\- Support only after a dedicated compatibility and testing phase.



Architecture must not assume a specific operating system.



Build native artifacts independently for each supported platform.



\---



\# PART 9 — QUALITY AND SECURITY RULES



1\. No fake implementations.

2\. No placeholder code presented as finished features.

3\. No silent exception suppression.

4\. No undefined resource ownership.

5\. No unvalidated Vulkan synchronization.

6\. No unnecessary unsafe Rust.

7\. No undocumented C++ ABI.

8\. No uncontrolled native memory exposure.

9\. No unnecessary dependencies.

10\. No untested public API changes.

11\. No performance claims without benchmarks.

12\. No large-scale implementation before architecture validation.



Use:



\- `cargo fmt`

\- `cargo clippy`

\- `cargo test`

\- C++ compiler warnings.

\- C++ static analysis.

\- `pytest`

\- Type checking.

\- Vulkan validation layers.



Maintain separate debug and release configurations.



\---



\# PART 10 — AI CODING AGENT EXECUTION RULES



You are responsible for implementing PYRON incrementally.



\## Before modifying files



1\. Inspect the repository.

2\. Read existing documentation.

3\. Inspect current implementations.

4\. Identify completed phases.

5\. Identify missing components.

6\. Check existing dependencies.

7\. Prepare a phase-specific plan.



\## During development



1\. Implement only the current phase.

2\. Follow established architecture.

3\. Keep modules focused.

4\. Avoid unnecessary rewrites.

5\. Write tests alongside implementations.

6\. Update documentation.

7\. Run relevant builds and tests.

8\. Fix errors before declaring completion.



\## At the end of every phase



Produce a report containing:



\- Phase name.

\- Implemented functionality.

\- Files created.

\- Files modified.

\- Dependencies added.

\- Build commands executed.

\- Tests executed.

\- Test results.

\- Known limitations.

\- Remaining tasks.

\- Next phase recommendation.



Maintain:



`ROADMAP.md`



`CHANGELOG.md`



`docs/architecture/`



Update the roadmap as real functionality is completed.



Never claim a feature is complete if it has not been implemented and verified.



If a technical problem blocks progress, explain the cause, investigate alternatives, and choose the most maintainable solution.



Do not silently skip difficult tasks.



\---



\# PART 11 — INITIAL EXECUTION COMMAND



Your first task is NOT to implement the complete game engine.



Start with PHASE 0.



Perform the following:



1\. Inspect the existing repository.

2\. Research the proposed technology stack.

3\. Select a Rust-first native architecture.

4\. Define the C++ integration boundary.

5\. Define Python binding architecture.

6\. Design Vulkan backend architecture.

7\. Finalize the initial directory structure.

8\. Create architecture documentation.

9\. Create a realistic development roadmap.

10\. Define Phase 1 acceptance criteria.



Do not prematurely implement every subsystem.



After completing Phase 0, provide the implementation report and wait for explicit approval before beginning Phase 1.



The long-term objective is to deliver a complete, reliable, high-performance, beginner-friendly Python game development framework.



\# FINAL PROJECT IDENTITY



\*\*PYRON\*\*



Create Worlds. Simply.



Python simplicity. Native performance. Vulkan graphics.



A complete 2D and 3D game development framework.

