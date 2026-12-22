"""Reproducible benchmark comparing pure-Python vs native Rust batch operations."""

from __future__ import annotations

import time
from array import array

import pyron


def python_transform_points_2d(
    points: list[tuple[float, float]],
    offset: tuple[float, float],
    scale: tuple[float, float],
) -> list[tuple[float, float]]:
    ox, oy = offset
    sx, sy = scale
    return [(x * sx + ox, y * sy + oy) for x, y in points]


def measure_ms(fn, iterations: int = 10) -> float:
    start = time.perf_counter()
    for _ in range(iterations):
        fn()
    return ((time.perf_counter() - start) * 1000.0) / iterations


def main() -> None:
    count = 100_000
    points = [(float(i), float(i * 2)) for i in range(count)]
    offset = (10.0, -5.0)
    scale = (1.5, 0.75)

    py_ms = measure_ms(lambda: python_transform_points_2d(points, offset, scale), iterations=5)
    rs_ms = measure_ms(lambda: pyron.transform_points_2d(points, offset, scale), iterations=5)
    print(f"transform_points_2d ({count:,} pts): Python={py_ms:.2f} ms | Rust={rs_ms:.2f} ms")

    buf = array("f", [float(i % 100) * 0.25 for i in range(count)])
    py_sum_ms = measure_ms(lambda: sum(buf), iterations=10)
    rs_sum_ms = measure_ms(lambda: pyron.sum_f32_buffer(buf), iterations=10)
    print(f"sum_f32_buffer ({count:,} floats): Python={py_sum_ms:.2f} ms | Rust={rs_sum_ms:.2f} ms")


if __name__ == "__main__":
    main()
