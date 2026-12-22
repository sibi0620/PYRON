# ADR-0002: Python Bindings via PyO3, maturin, and uv

- **Status:** Accepted
- **Date:** 2026-12-22
- **Phase:** 0

## Context
PYRON targets Python 3.11+ users who expect a simple installation and developer experience, while the native engine is written in Rust. The user specifically requested building the library with the help of `uv`.

## Decision
Use:
- **PyO3** for safe Rust↔Python bindings (`pyron-python` crate emitting `pyron._native`).
- **maturin** as the PEP 517 build backend declared in `pyproject.toml`.
- **uv** (`0.11.29` verified) to manage Python environments, dependency locking (`uv.lock`), native dev builds (`uv run maturin develop`), wheel builds (`uv run maturin build --release`), and test execution (`uv run pytest`).

## Consequences
- **Positive:** Reproducible, fast Python builds without manual `pip` juggling or hand-written `setup.py`.
- **Positive:** Safe GIL release (`py.allow_threads`) and explicit exception mapping.
- **Risk (Windows ABI):** The host currently has MSVC-built Python `3.13.17` alongside default Rust target `stable-x86_64-pc-windows-gnu`. Phase 1 must verify linking and either stay cleanly working on GNU or document/configure `x86_64-pc-windows-msvc`.
