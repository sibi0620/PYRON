# ADR-0004: C++20 Integration via Versioned C ABI

- **Status:** Accepted
- **Date:** 2026-12-22
- **Phase:** 0

## Context
The specification allows C++20 for specialized native modules (third-party C++ libraries, geometry processing, specialized importers) while keeping Rust as the primary engine.

## Decision
- Isolate all C++20 code under `native/cpp/` built via standalone `CMakeLists.txt` (C++20 standard, warnings enabled).
- Expose C++ functionality exclusively through a documented, versioned **C ABI** header: `native/cpp/include/pyron/pyron_abi.h`.
- Prohibit C++ exceptions, STL types, and undocumented ownership rules from crossing the ABI boundary.
- Require matching C++ and Rust target ABIs when linking on Windows (do not mix GNU and MSVC object files).
- Do not duplicate Rust engine subsystems in C++ without measurable benchmark justification.

## Consequences
- **Positive:** Stable, debuggable interoperability with existing C/C++ game ecosystems.
- **Positive:** C++ remains strictly optional and decoupled from core Rust development velocity.
- **Negative:** Slight boilerplate for C ABI wrappers, accepted for safety and maintainability.
