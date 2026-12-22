# PYRON UI System (Milestone C)

PYRON's UI system is implemented in Rust (`native/rust/crates/pyron-ui`) and exposed via `pyron.UI`.

## Features
- **Immediate-mode context:** `ui.begin(...)` / `with ui.panel(...):` / `ui.end()`.
- **Layout:** Vertical and horizontal stacking with padding and spacing.
- **Widgets:** `label`, `button`, `checkbox`, `slider`.
- **Input priority:** `ui.want_capture_mouse` prevents UI clicks from leaking into gameplay.
- **Theming:** Built-in `dark` and `light` themes switchable at runtime via `ui.set_theme(...)`.
- **Draw command list:** Emits GPU-ready `Rect`, `Border`, and `Text` commands for batched rendering.

## Example
```powershell
uv run --no-sync python examples/ui/ui_demo.py
```
