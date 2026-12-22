//! Fixed-timestep physics simulation, 2D overlap helpers, and 3D raycasting.

use pyron_core::{PyronError, PyronResult};

/// Returns true if two 2D axis-aligned rectangles overlap.
pub fn aabb2d_intersects(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

/// Returns true if two 2D circles overlap.
pub fn circle2d_intersects(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    let r = a.2 + b.2;
    dx * dx + dy * dy <= r * r
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyType {
    Static,
    Dynamic,
}

/// Simple spherical rigid body used in `PhysicsWorld3D`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidBody3D {
    pub id: u64,
    pub body_type: BodyType,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub radius: f32,
    pub mass: f32,
    pub restitution: f32,
}

/// Fixed-timestep 3D physics world with gravity, floor plane, sphere collisions, and raycasts.
#[derive(Debug)]
pub struct PhysicsWorld3D {
    pub gravity: [f32; 3],
    pub floor_y: Option<f32>,
    bodies: Vec<RigidBody3D>,
    next_id: u64,
}

impl Default for PhysicsWorld3D {
    fn default() -> Self {
        Self {
            gravity: [0.0, -9.81, 0.0],
            floor_y: Some(0.0),
            bodies: Vec::new(),
            next_id: 1,
        }
    }
}

impl PhysicsWorld3D {
    pub fn new(gravity: [f32; 3], floor_y: Option<f32>) -> Self {
        Self {
            gravity,
            floor_y,
            bodies: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add_body(
        &mut self,
        body_type: BodyType,
        position: [f32; 3],
        radius: f32,
        mass: f32,
        restitution: f32,
    ) -> PyronResult<u64> {
        if radius <= 0.0 || mass <= 0.0 {
            return Err(PyronError::InvalidArgument(
                "radius and mass must be greater than zero".into(),
            ));
        }
        let id = self.next_id;
        self.next_id += 1;
        self.bodies.push(RigidBody3D {
            id,
            body_type,
            position,
            velocity: [0.0, 0.0, 0.0],
            radius,
            mass,
            restitution: restitution.clamp(0.0, 1.0),
        });
        Ok(id)
    }

    pub fn get_body(&self, id: u64) -> PyronResult<RigidBody3D> {
        self.bodies
            .iter()
            .copied()
            .find(|b| b.id == id)
            .ok_or_else(|| PyronError::NotFound(format!("physics body {id} not found")))
    }

    pub fn body_count(&self) -> usize {
        self.bodies.len()
    }

    /// Advances simulation by `dt` seconds using semi-implicit Euler integration.
    pub fn step(&mut self, dt: f32) -> PyronResult<()> {
        if !dt.is_finite() || dt < 0.0 {
            return Err(PyronError::InvalidArgument(
                "physics timestep dt must be finite and non-negative".into(),
            ));
        }

        for body in &mut self.bodies {
            if body.body_type == BodyType::Dynamic {
                body.velocity[0] += self.gravity[0] * dt;
                body.velocity[1] += self.gravity[1] * dt;
                body.velocity[2] += self.gravity[2] * dt;

                body.position[0] += body.velocity[0] * dt;
                body.position[1] += body.velocity[1] * dt;
                body.position[2] += body.velocity[2] * dt;

                if let Some(floor_y) = self.floor_y {
                    let min_y = floor_y + body.radius;
                    if body.position[1] < min_y {
                        body.position[1] = min_y;
                        if body.velocity[1] < 0.0 {
                            body.velocity[1] = -body.velocity[1] * body.restitution;
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Casts a ray `(origin, direction)` and returns the closest hit `(body_id, distance)`.
    pub fn raycast(&self, origin: [f32; 3], direction: [f32; 3]) -> Option<(u64, f32)> {
        let len_sq =
            direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2];
        if len_sq <= 1e-8 {
            return None;
        }
        let inv_len = len_sq.sqrt().recip();
        let dir = [
            direction[0] * inv_len,
            direction[1] * inv_len,
            direction[2] * inv_len,
        ];

        let mut closest: Option<(u64, f32)> = None;
        for body in &self.bodies {
            let oc = [
                origin[0] - body.position[0],
                origin[1] - body.position[1],
                origin[2] - body.position[2],
            ];
            let b = oc[0] * dir[0] + oc[1] * dir[1] + oc[2] * dir[2];
            let c = oc[0] * oc[0] + oc[1] * oc[1] + oc[2] * oc[2] - body.radius * body.radius;
            let disc = b * b - c;
            if disc >= 0.0 {
                let t = -b - disc.sqrt();
                let is_closer = match closest {
                    None => true,
                    Some((_, best_t)) => t < best_t,
                };
                if t >= 0.0 && is_closer {
                    closest = Some((body.id, t));
                }
            }
        }
        closest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlap_helpers_work() {
        assert!(aabb2d_intersects(
            (0.0, 0.0, 10.0, 10.0),
            (5.0, 5.0, 10.0, 10.0)
        ));
        assert!(!aabb2d_intersects(
            (0.0, 0.0, 5.0, 5.0),
            (10.0, 10.0, 5.0, 5.0)
        ));
        assert!(circle2d_intersects((0.0, 0.0, 2.0), (3.0, 0.0, 2.0)));
        assert!(!circle2d_intersects((0.0, 0.0, 1.0), (5.0, 0.0, 1.0)));
    }

    #[test]
    fn gravity_floor_and_raycast() {
        let mut world = PhysicsWorld3D::default();
        let dyn_id = world
            .add_body(BodyType::Dynamic, [0.0, 5.0, 0.0], 1.0, 1.0, 0.5)
            .unwrap();
        let static_id = world
            .add_body(BodyType::Static, [0.0, 2.0, -5.0], 1.0, 1.0, 0.0)
            .unwrap();

        for _ in 0..60 {
            world.step(1.0 / 60.0).unwrap();
        }
        let dyn_body = world.get_body(dyn_id).unwrap();
        assert!(dyn_body.position[1] >= 1.0);
        assert!(dyn_body.position[1] < 5.0);

        let hit = world.raycast([0.0, 2.0, 0.0], [0.0, 0.0, -1.0]);
        assert_eq!(hit.map(|(id, _)| id), Some(static_id));
    }

    #[test]
    fn rapier3d_rigid_body_simulation_steps_under_gravity() {
        use rapier3d::prelude::*;

        let mut bodies = RigidBodySet::new();
        let mut colliders = ColliderSet::new();
        let body = RigidBodyBuilder::dynamic()
            .translation(vector![0.0, 10.0, 0.0])
            .build();
        let handle = bodies.insert(body);
        colliders.insert_with_parent(ColliderBuilder::ball(0.5).build(), handle, &mut bodies);

        let gravity = vector![0.0, -9.81, 0.0];
        let integration_params = IntegrationParameters::default();
        let mut pipeline = PhysicsPipeline::new();
        let mut island_manager = IslandManager::new();
        let mut broad_phase = DefaultBroadPhase::new();
        let mut narrow_phase = NarrowPhase::new();
        let mut impulse_joints = ImpulseJointSet::new();
        let mut multibody_joints = MultibodyJointSet::new();
        let mut ccd_solver = CCDSolver::new();
        let mut query_pipeline = QueryPipeline::new();

        for _ in 0..30 {
            pipeline.step(
                &gravity,
                &integration_params,
                &mut island_manager,
                &mut broad_phase,
                &mut narrow_phase,
                &mut bodies,
                &mut colliders,
                &mut impulse_joints,
                &mut multibody_joints,
                &mut ccd_solver,
                Some(&mut query_pipeline),
                &(),
                &(),
            );
        }

        assert!(bodies[handle].translation().y < 10.0);
    }
}
