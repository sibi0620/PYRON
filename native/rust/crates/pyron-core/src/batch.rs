//! Native batch operations designed to minimize Python/Rust boundary overhead.

/// Transforms a batch of 2D points using `(x * sx + ox, y * sy + oy)`.
pub fn transform_points_2d(
    points: &[(f32, f32)],
    offset: (f32, f32),
    scale: (f32, f32),
) -> Vec<(f32, f32)> {
    let (ox, oy) = offset;
    let (sx, sy) = scale;
    points
        .iter()
        .map(|&(x, y)| (x * sx + ox, y * sy + oy))
        .collect()
}

/// Computes the sum of a contiguous slice of `f32` values using `f64` accumulation.
pub fn sum_f32_slice(values: &[f32]) -> f64 {
    values.iter().map(|&v| f64::from(v)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_points_correctly() {
        let input = [(1.0, 2.0), (-3.0, 4.0)];
        let out = transform_points_2d(&input, (10.0, -5.0), (2.0, 3.0));
        assert_eq!(out, vec![(12.0, 1.0), (4.0, 7.0)]);
    }

    #[test]
    fn sums_f32_values_accurately() {
        let values = [1.5_f32, 2.25_f32, -0.75_f32];
        assert!((sum_f32_slice(&values) - 3.0).abs() < 1e-6);
    }
}
