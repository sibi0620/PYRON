//! glTF 2.0 and GLB model loading built on `gltf-rs`.

use std::path::Path;

use pyron_3d::{Mesh3D, Vertex3D};
use pyron_core::{PyronError, PyronResult};

/// Loaded glTF material metallic-roughness parameters.
#[derive(Debug, Clone)]
pub struct GltfMaterial {
    pub name: Option<String>,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
}

/// Extracted glTF/GLB image converted to RGBA8 pixels ready for GPU texture upload.
#[derive(Debug, Clone)]
pub struct GltfTexture {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

/// Loaded glTF scene summary containing decoded meshes and materials.
#[derive(Debug, Clone)]
pub struct GltfModel {
    pub meshes: Vec<Mesh3D>,
    pub materials: Vec<GltfMaterial>,
    pub node_count: usize,
    pub animation_count: usize,
    pub texture_count: usize,
}

impl GltfModel {
    /// Parses a `.gltf` or `.glb` file from disk, extracting geometry, materials, and metadata.
    pub fn load(path: impl AsRef<Path>) -> PyronResult<Self> {
        let (document, buffers, _images) = gltf::import(path.as_ref()).map_err(|e| {
            PyronError::InvalidArgument(format!(
                "failed to import glTF '{}': {e}",
                path.as_ref().display()
            ))
        })?;

        let materials = document
            .materials()
            .map(|mat| {
                let pbr = mat.pbr_metallic_roughness();
                GltfMaterial {
                    name: mat.name().map(str::to_string),
                    base_color: pbr.base_color_factor(),
                    metallic: pbr.metallic_factor(),
                    roughness: pbr.roughness_factor(),
                }
            })
            .collect();

        let mut meshes = Vec::new();
        for mesh in document.meshes() {
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
                let positions: Vec<[f32; 3]> = reader
                    .read_positions()
                    .map(|it| it.collect())
                    .unwrap_or_default();
                let normals: Vec<[f32; 3]> = reader
                    .read_normals()
                    .map(|it| it.collect())
                    .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);
                let uvs: Vec<[f32; 2]> = reader
                    .read_tex_coords(0)
                    .map(|tc| tc.into_f32().collect())
                    .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);
                let indices: Vec<u32> = reader
                    .read_indices()
                    .map(|it| it.into_u32().collect())
                    .unwrap_or_else(|| (0..positions.len() as u32).collect());

                let vertices = positions
                    .into_iter()
                    .enumerate()
                    .map(|(i, pos)| Vertex3D {
                        position: pos,
                        normal: normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]),
                        uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
                    })
                    .collect();

                meshes.push(Mesh3D { vertices, indices });
            }
        }

        Ok(Self {
            meshes,
            materials,
            node_count: document.nodes().count(),
            animation_count: document.animations().count(),
            texture_count: _images.len(),
        })
    }
    /// Auto-detects `.gltf`/`.glb` vs `.obj` by file extension and loads the 3D model.
    pub fn load_auto(path: impl AsRef<Path>) -> PyronResult<Self> {
        let p = path.as_ref();
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "gltf" | "glb" => Self::load(p),
            "obj" => Self::load_obj(p),
            other => Err(PyronError::InvalidArgument(format!(
                "unsupported 3D model format '.{other}' (expected .glb, .gltf, or .obj)"
            ))),
        }
    }

    /// Lightweight Wavefront `.obj` parser supporting `v`, `vt`, `vn`, and triangular/polygon `f`.
    pub fn load_obj(path: impl AsRef<Path>) -> PyronResult<Self> {
        let text = std::fs::read_to_string(path.as_ref()).map_err(|e| {
            PyronError::NotFound(format!(
                "failed to read OBJ '{}': {e}",
                path.as_ref().display()
            ))
        })?;

        let mut positions: Vec<[f32; 3]> = Vec::new();
        let mut normals: Vec<[f32; 3]> = Vec::new();
        let mut uvs: Vec<[f32; 2]> = Vec::new();
        let mut vertices: Vec<Vertex3D> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        for raw_line in text.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut parts = line.split_whitespace();
            let kind = match parts.next() {
                Some(k) => k,
                None => continue,
            };
            match kind {
                "v" => {
                    let nums: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                    if nums.len() >= 3 {
                        positions.push([nums[0], nums[1], nums[2]]);
                    }
                }
                "vn" => {
                    let nums: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                    if nums.len() >= 3 {
                        normals.push([nums[0], nums[1], nums[2]]);
                    }
                }
                "vt" => {
                    let nums: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                    if nums.len() >= 2 {
                        uvs.push([nums[0], nums[1]]);
                    }
                }
                "f" => {
                    let face_tokens: Vec<&str> = parts.collect();
                    if face_tokens.len() < 3 {
                        continue;
                    }
                    let resolve = |tok: &str| -> Option<Vertex3D> {
                        let mut segs = tok.split('/');
                        let vi: isize = segs.next()?.parse().ok()?;
                        let pi = if vi > 0 {
                            (vi - 1) as usize
                        } else {
                            positions.len().checked_sub((-vi) as usize)?
                        };
                        let position = *positions.get(pi)?;

                        let uv = segs
                            .next()
                            .filter(|s| !s.is_empty())
                            .and_then(|s| s.parse::<isize>().ok())
                            .and_then(|ti| {
                                let ui = if ti > 0 {
                                    (ti - 1) as usize
                                } else {
                                    uvs.len().checked_sub((-ti) as usize)?
                                };
                                uvs.get(ui).copied()
                            })
                            .unwrap_or([0.0, 0.0]);

                        let normal = segs
                            .next()
                            .filter(|s| !s.is_empty())
                            .and_then(|s| s.parse::<isize>().ok())
                            .and_then(|ni| {
                                let ui = if ni > 0 {
                                    (ni - 1) as usize
                                } else {
                                    normals.len().checked_sub((-ni) as usize)?
                                };
                                normals.get(ui).copied()
                            })
                            .unwrap_or([0.0, 0.0, 0.0]);

                        Some(Vertex3D {
                            position,
                            normal,
                            uv,
                        })
                    };

                    let face_verts: Vec<Vertex3D> =
                        face_tokens.iter().filter_map(|t| resolve(t)).collect();
                    if face_verts.len() < 3 {
                        continue;
                    }
                    // Triangulate polygon via fan around vertex 0.
                    for i in 1..(face_verts.len() - 1) {
                        let mut v0 = face_verts[0];
                        let mut v1 = face_verts[i];
                        let mut v2 = face_verts[i + 1];
                        if v0.normal == [0.0, 0.0, 0.0]
                            && v1.normal == [0.0, 0.0, 0.0]
                            && v2.normal == [0.0, 0.0, 0.0]
                        {
                            let e1 = [
                                v1.position[0] - v0.position[0],
                                v1.position[1] - v0.position[1],
                                v1.position[2] - v0.position[2],
                            ];
                            let e2 = [
                                v2.position[0] - v0.position[0],
                                v2.position[1] - v0.position[1],
                                v2.position[2] - v0.position[2],
                            ];
                            let nx = e1[1] * e2[2] - e1[2] * e2[1];
                            let ny = e1[2] * e2[0] - e1[0] * e2[2];
                            let nz = e1[0] * e2[1] - e1[1] * e2[0];
                            let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
                            let n = [nx / len, ny / len, nz / len];
                            v0.normal = n;
                            v1.normal = n;
                            v2.normal = n;
                        }
                        let base = vertices.len() as u32;
                        vertices.push(v0);
                        vertices.push(v1);
                        vertices.push(v2);
                        indices.push(base);
                        indices.push(base + 1);
                        indices.push(base + 2);
                    }
                }
                _ => {}
            }
        }

        if vertices.is_empty() {
            return Err(PyronError::InvalidArgument(format!(
                "OBJ '{}' contains no valid triangle geometry",
                path.as_ref().display()
            )));
        }

        Ok(Self {
            meshes: vec![Mesh3D { vertices, indices }],
            materials: vec![GltfMaterial {
                name: None,
                base_color: [0.82, 0.84, 0.90, 1.0],
                metallic: 0.0,
                roughness: 0.7,
            }],
            node_count: 1,
            animation_count: 0,
            texture_count: 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_gltf_returns_error() {
        assert!(GltfModel::load("does_not_exist.glb").is_err());
    }

    #[test]
    fn load_obj_parses_quad_into_two_triangles() {
        let dir = std::env::temp_dir();
        let path = dir.join("pyron_test_quad.obj");
        std::fs::write(&path, "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
        let model = GltfModel::load_auto(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(model.meshes.len(), 1);
        assert_eq!(model.meshes[0].indices.len(), 6);
        assert_eq!(model.meshes[0].vertices.len(), 6);
    }
}
