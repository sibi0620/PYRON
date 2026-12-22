//! 3D vertex format and procedural mesh generators.

use std::f32::consts::{PI, TAU};

/// Standard interleaved 3D vertex attribute layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex3D {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

/// Indexed triangle mesh in CPU memory ready for GPU upload.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh3D {
    pub vertices: Vec<Vertex3D>,
    pub indices: Vec<u32>,
}

impl Mesh3D {
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Generates an axis-aligned box centered at the origin with outward face normals.
    pub fn cube(size: [f32; 3]) -> Self {
        let (hx, hy, hz) = (size[0] * 0.5, size[1] * 0.5, size[2] * 0.5);
        let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
            (
                [0.0, 0.0, 1.0],
                [[-hx, -hy, hz], [hx, -hy, hz], [hx, hy, hz], [-hx, hy, hz]],
            ),
            (
                [0.0, 0.0, -1.0],
                [
                    [hx, -hy, -hz],
                    [-hx, -hy, -hz],
                    [-hx, hy, -hz],
                    [hx, hy, -hz],
                ],
            ),
            (
                [1.0, 0.0, 0.0],
                [[hx, -hy, hz], [hx, -hy, -hz], [hx, hy, -hz], [hx, hy, hz]],
            ),
            (
                [-1.0, 0.0, 0.0],
                [
                    [-hx, -hy, -hz],
                    [-hx, -hy, hz],
                    [-hx, hy, hz],
                    [-hx, hy, -hz],
                ],
            ),
            (
                [0.0, 1.0, 0.0],
                [[-hx, hy, hz], [hx, hy, hz], [hx, hy, -hz], [-hx, hy, -hz]],
            ),
            (
                [0.0, -1.0, 0.0],
                [
                    [-hx, -hy, -hz],
                    [hx, -hy, -hz],
                    [hx, -hy, hz],
                    [-hx, -hy, hz],
                ],
            ),
        ];
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

        let mut vertices = Vec::with_capacity(24);
        let mut indices = Vec::with_capacity(36);
        for (face_idx, (normal, corners)) in faces.iter().enumerate() {
            let base = (face_idx * 4) as u32;
            for i in 0..4 {
                vertices.push(Vertex3D {
                    position: corners[i],
                    normal: *normal,
                    uv: uvs[i],
                });
            }
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        Self { vertices, indices }
    }

    /// Generates a flat XZ ground plane centered at the origin with `+Y` normal.
    pub fn plane(width: f32, depth: f32) -> Self {
        let (hx, hz) = (width * 0.5, depth * 0.5);
        let vertices = vec![
            Vertex3D {
                position: [-hx, 0.0, hz],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 1.0],
            },
            Vertex3D {
                position: [hx, 0.0, hz],
                normal: [0.0, 1.0, 0.0],
                uv: [1.0, 1.0],
            },
            Vertex3D {
                position: [hx, 0.0, -hz],
                normal: [0.0, 1.0, 0.0],
                uv: [1.0, 0.0],
            },
            Vertex3D {
                position: [-hx, 0.0, -hz],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 0.0],
            },
        ];
        Self {
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
        }
    }

    /// Generates a UV sphere centered at the origin.
    pub fn uv_sphere(radius: f32, segments: u32, rings: u32) -> Self {
        let segs = segments.max(3);
        let rgs = rings.max(2);
        let mut vertices = Vec::with_capacity(((rgs + 1) * (segs + 1)) as usize);
        let mut indices = Vec::with_capacity((rgs * segs * 6) as usize);

        for r in 0..=rgs {
            let v = r as f32 / rgs as f32;
            let phi = v * PI;
            for s in 0..=segs {
                let u = s as f32 / segs as f32;
                let theta = u * TAU;
                let nx = phi.sin() * theta.cos();
                let ny = phi.cos();
                let nz = phi.sin() * theta.sin();
                vertices.push(Vertex3D {
                    position: [nx * radius, ny * radius, nz * radius],
                    normal: [nx, ny, nz],
                    uv: [u, v],
                });
            }
        }

        let stride = segs + 1;
        for r in 0..rgs {
            for s in 0..segs {
                let a = r * stride + s;
                let b = a + stride;
                indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
            }
        }

        Self { vertices, indices }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedural_meshes_have_expected_topology() {
        let cube = Mesh3D::cube([2.0, 2.0, 2.0]);
        assert_eq!(cube.vertex_count(), 24);
        assert_eq!(cube.triangle_count(), 12);

        let plane = Mesh3D::plane(10.0, 10.0);
        assert_eq!(plane.vertex_count(), 4);
        assert_eq!(plane.triangle_count(), 2);

        let sphere = Mesh3D::uv_sphere(1.0, 16, 8);
        assert_eq!(sphere.triangle_count(), 16 * 8 * 2);
    }
}
