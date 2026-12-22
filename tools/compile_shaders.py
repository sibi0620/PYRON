"""Compiles GLSL shaders under `shaders/` to SPIR-V under `shaders/compiled/` using `glslc`."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHADERS_DIR = ROOT / "shaders"
COMPILED_DIR = SHADERS_DIR / "compiled"
SHADER_EXTS = {".vert", ".frag", ".comp", ".geom", ".tesc", ".tese"}


def find_glslc() -> str | None:
    glslc = shutil.which("glslc")
    if glslc is not None:
        return glslc
    sdk = os.environ.get("VULKAN_SDK")
    if sdk:
        candidate = Path(sdk) / "Bin" / ("glslc.exe" if os.name == "nt" else "glslc")
        if candidate.is_file():
            return str(candidate)
    return None


def main() -> int:
    glslc = find_glslc()
    if glslc is None:
        print("Error: 'glslc' not found on PATH. Install the LunarG Vulkan SDK.", file=sys.stderr)
        return 1

    COMPILED_DIR.mkdir(parents=True, exist_ok=True)
    sources = sorted(
        p for p in SHADERS_DIR.rglob("*") if p.is_file() and p.suffix in SHADER_EXTS
    )
    if not sources:
        print("No GLSL shaders found.")
        return 0

    for src in sources:
        out = COMPILED_DIR / f"{src.name}.spv"
        print(f"Compiling {src.relative_to(ROOT)} -> {out.relative_to(ROOT)}")
        subprocess.run([glslc, str(src), "-o", str(out)], check=True)

    print(f"Compiled {len(sources)} shader(s).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
