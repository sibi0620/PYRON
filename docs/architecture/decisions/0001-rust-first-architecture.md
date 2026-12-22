# ADR-0001: Rust-First Native Engine Architecture

- **Status:** Accepted
- **Date:** 2026-12-22
- **Phase:** 0

## Context
PYRON needs high native performance, safe multithreading, low-level Vulkan 1.3+ control, and maintainable modularity across 16+ planned subsystems (core, renderer, Vulkan, 2D, 3D, ECS, physics, audio, animation, assets, input, window, math, jobs, debug, Python bindings).

## Decision
Implement the **primary native engine in Rust** as a Cargo workspace under `native/rust/crates/`, reserving **C++20** solely for specialized opt-in modules behind a documented C ABI.

## Consequences
- **Positive:** Memory safety and fearless concurrency reduce whole classes of use-after-free and data-race bugs; Cargo provides unified dependency management, formatting (`cargo fmt`), linting (`cargo clippy`), and testing (`cargo test`).
- **Positive:** `PyO3` integrates directly with Rust ownership and error handling.
- **Negative:** Rust compile times grow with crate count; mitigated by a clean acyclic crate graph and phased crate creation.
- **Negative:** `ash` requires isolated `unsafe` blocks for Vulkan FFI; mitigated by encapsulating them strictly inside `pyron-vulkan`.
