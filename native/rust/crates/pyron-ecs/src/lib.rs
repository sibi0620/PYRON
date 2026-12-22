//! Data-oriented generational ECS with transform hierarchy and tag queries.

use std::collections::HashMap;

use pyron_core::{PyronError, PyronResult};

/// Opaque generational entity identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    pub index: u32,
    pub generation: u32,
}

/// Local 3D transform component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        }
    }
}

#[derive(Debug)]
struct EntitySlot {
    generation: u32,
    alive: bool,
    tag: Option<String>,
    transform: Transform,
    parent: Option<Entity>,
    components: HashMap<String, String>,
}

/// Native ECS world managing entities, transforms, hierarchy, and simple components.
#[derive(Debug, Default)]
pub struct World {
    slots: Vec<EntitySlot>,
    free_list: Vec<u32>,
    alive_count: usize,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawns a new alive entity with a default transform.
    pub fn spawn(&mut self, tag: Option<String>) -> Entity {
        if let Some(index) = self.free_list.pop() {
            let slot = &mut self.slots[index as usize];
            slot.alive = true;
            slot.tag = tag;
            slot.transform = Transform::default();
            slot.parent = None;
            slot.components.clear();
            self.alive_count += 1;
            return Entity {
                index,
                generation: slot.generation,
            };
        }

        let index = self.slots.len() as u32;
        let generation = 1;
        self.slots.push(EntitySlot {
            generation,
            alive: true,
            tag,
            transform: Transform::default(),
            parent: None,
            components: HashMap::new(),
        });
        self.alive_count += 1;
        Entity { index, generation }
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.slots
            .get(entity.index as usize)
            .is_some_and(|s| s.alive && s.generation == entity.generation)
    }

    /// Destroys `entity` and bumps its slot generation so stale handles are rejected.
    pub fn despawn(&mut self, entity: Entity) -> PyronResult<()> {
        let slot = self.slot_mut(entity)?;
        slot.alive = false;
        slot.tag = None;
        slot.parent = None;
        slot.components.clear();
        slot.generation = slot.generation.wrapping_add(1).max(1);
        self.free_list.push(entity.index);
        self.alive_count -= 1;
        Ok(())
    }

    pub fn entity_count(&self) -> usize {
        self.alive_count
    }

    pub fn set_tag(&mut self, entity: Entity, tag: Option<String>) -> PyronResult<()> {
        self.slot_mut(entity)?.tag = tag;
        Ok(())
    }

    pub fn tag(&self, entity: Entity) -> PyronResult<Option<&str>> {
        Ok(self.slot(entity)?.tag.as_deref())
    }

    pub fn set_transform(&mut self, entity: Entity, transform: Transform) -> PyronResult<()> {
        self.slot_mut(entity)?.transform = transform;
        Ok(())
    }

    pub fn transform(&self, entity: Entity) -> PyronResult<Transform> {
        Ok(self.slot(entity)?.transform)
    }

    pub fn set_parent(&mut self, entity: Entity, parent: Option<Entity>) -> PyronResult<()> {
        if let Some(p) = parent {
            if p == entity {
                return Err(PyronError::InvalidArgument(
                    "entity cannot be its own parent".into(),
                ));
            }
            if !self.is_alive(p) {
                return Err(PyronError::NotFound("parent entity is not alive".into()));
            }
        }
        self.slot_mut(entity)?.parent = parent;
        Ok(())
    }

    /// Computes world-space position by walking up the parent transform chain (with cycle guard).
    pub fn world_position(&self, entity: Entity) -> PyronResult<[f32; 3]> {
        let mut current = Some(entity);
        let mut total = [0.0_f32; 3];
        let mut depth = 0usize;
        while let Some(e) = current {
            if depth > self.slots.len() {
                return Err(PyronError::InvalidArgument(
                    "cycle detected in entity transform hierarchy".into(),
                ));
            }
            let slot = self.slot(e)?;
            total[0] += slot.transform.position[0];
            total[1] += slot.transform.position[1];
            total[2] += slot.transform.position[2];
            current = slot.parent;
            depth += 1;
        }
        Ok(total)
    }

    pub fn set_component(
        &mut self,
        entity: Entity,
        name: String,
        value: String,
    ) -> PyronResult<()> {
        self.slot_mut(entity)?.components.insert(name, value);
        Ok(())
    }

    pub fn get_component(&self, entity: Entity, name: &str) -> PyronResult<Option<&str>> {
        Ok(self.slot(entity)?.components.get(name).map(String::as_str))
    }

    pub fn find_by_tag(&self, tag: &str) -> Vec<Entity> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                if s.alive && s.tag.as_deref() == Some(tag) {
                    Some(Entity {
                        index: i as u32,
                        generation: s.generation,
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.free_list.clear();
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.alive {
                slot.alive = false;
                slot.generation = slot.generation.wrapping_add(1).max(1);
            }
            slot.tag = None;
            slot.parent = None;
            slot.components.clear();
            self.free_list.push(i as u32);
        }
        self.alive_count = 0;
    }

    fn slot(&self, entity: Entity) -> PyronResult<&EntitySlot> {
        let slot = self
            .slots
            .get(entity.index as usize)
            .ok_or_else(|| PyronError::NotFound("invalid entity index".into()))?;
        if !slot.alive || slot.generation != entity.generation {
            return Err(PyronError::NotFound("stale or dead entity handle".into()));
        }
        Ok(slot)
    }

    fn slot_mut(&mut self, entity: Entity) -> PyronResult<&mut EntitySlot> {
        let slot = self
            .slots
            .get_mut(entity.index as usize)
            .ok_or_else(|| PyronError::NotFound("invalid entity index".into()))?;
        if !slot.alive || slot.generation != entity.generation {
            return Err(PyronError::NotFound("stale or dead entity handle".into()));
        }
        Ok(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_lifecycle_hierarchy_and_queries() {
        let mut world = World::new();
        let parent = world.spawn(Some("player".into()));
        let child = world.spawn(Some("weapon".into()));

        world
            .set_transform(
                parent,
                Transform {
                    position: [10.0, 2.0, 0.0],
                    ..Default::default()
                },
            )
            .unwrap();
        world
            .set_transform(
                child,
                Transform {
                    position: [1.0, 0.5, 0.0],
                    ..Default::default()
                },
            )
            .unwrap();
        world.set_parent(child, Some(parent)).unwrap();
        assert_eq!(world.world_position(child).unwrap(), [11.0, 2.5, 0.0]);

        world
            .set_component(parent, "health".into(), "100".into())
            .unwrap();
        assert_eq!(world.get_component(parent, "health").unwrap(), Some("100"));
        assert_eq!(world.find_by_tag("player"), vec![parent]);

        world.despawn(parent).unwrap();
        assert!(!world.is_alive(parent));
        assert!(world.transform(parent).is_err());
        assert_eq!(world.entity_count(), 1);
    }
}
