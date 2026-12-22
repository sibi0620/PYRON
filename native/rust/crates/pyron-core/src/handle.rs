//! Generational opaque resource handles and arena storage.

use crate::error::{PyronError, PyronResult};

/// Opaque generational handle referencing a native engine resource.
///
/// The combination of `slot`, `generation`, and `kind` prevents use-after-free
/// and accidental cross-type handle confusion without exposing raw pointers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ResourceHandle {
    slot: u32,
    generation: u32,
    kind: u16,
}

impl ResourceHandle {
    /// Creates a new handle from raw components.
    pub const fn new(slot: u32, generation: u32, kind: u16) -> Self {
        Self {
            slot,
            generation,
            kind,
        }
    }

    pub const fn slot(self) -> u32 {
        self.slot
    }

    pub const fn generation(self) -> u32 {
        self.generation
    }

    pub const fn kind(self) -> u16 {
        self.kind
    }
}

#[derive(Debug)]
struct SlotEntry<T> {
    generation: u32,
    value: Option<T>,
}

/// Safe generational arena storing engine-owned native resources.
#[derive(Debug)]
pub struct HandleArena<T> {
    kind: u16,
    slots: Vec<SlotEntry<T>>,
    free_list: Vec<u32>,
    active_count: usize,
}

impl<T> HandleArena<T> {
    /// Creates an empty arena tagged with a resource `kind`.
    pub fn new(kind: u16) -> Self {
        Self {
            kind,
            slots: Vec::new(),
            free_list: Vec::new(),
            active_count: 0,
        }
    }

    /// Inserts `value` and returns its opaque generational handle.
    pub fn insert(&mut self, value: T) -> PyronResult<ResourceHandle> {
        if let Some(slot) = self.free_list.pop() {
            let entry = &mut self.slots[slot as usize];
            entry.value = Some(value);
            self.active_count += 1;
            return Ok(ResourceHandle::new(slot, entry.generation, self.kind));
        }

        let slot = u32::try_from(self.slots.len())
            .map_err(|_| PyronError::Internal("handle arena capacity exhausted".into()))?;
        let generation = 1;
        self.slots.push(SlotEntry {
            generation,
            value: Some(value),
        });
        self.active_count += 1;
        Ok(ResourceHandle::new(slot, generation, self.kind))
    }

    /// Looks up an immutable reference by handle, rejecting stale or mismatched handles.
    pub fn get(&self, handle: ResourceHandle) -> PyronResult<&T> {
        if handle.kind != self.kind {
            return Err(PyronError::InvalidArgument(format!(
                "handle kind mismatch: expected {}, got {}",
                self.kind, handle.kind
            )));
        }

        let entry = self
            .slots
            .get(handle.slot as usize)
            .ok_or_else(|| PyronError::NotFound(format!("invalid slot {}", handle.slot)))?;

        if entry.generation != handle.generation {
            return Err(PyronError::NotFound(format!(
                "stale handle for slot {} (generation {} != {})",
                handle.slot, handle.generation, entry.generation
            )));
        }

        entry
            .value
            .as_ref()
            .ok_or_else(|| PyronError::NotFound(format!("empty slot {}", handle.slot)))
    }

    /// Removes and returns the value referenced by `handle`, bumping its generation.
    pub fn remove(&mut self, handle: ResourceHandle) -> PyronResult<T> {
        if handle.kind != self.kind {
            return Err(PyronError::InvalidArgument(format!(
                "handle kind mismatch: expected {}, got {}",
                self.kind, handle.kind
            )));
        }

        let entry = self
            .slots
            .get_mut(handle.slot as usize)
            .ok_or_else(|| PyronError::NotFound(format!("invalid slot {}", handle.slot)))?;

        if entry.generation != handle.generation {
            return Err(PyronError::NotFound(format!(
                "stale handle for slot {} (generation {} != {})",
                handle.slot, handle.generation, entry.generation
            )));
        }

        let value = entry
            .value
            .take()
            .ok_or_else(|| PyronError::NotFound(format!("empty slot {}", handle.slot)))?;

        entry.generation = entry.generation.wrapping_add(1).max(1);
        self.free_list.push(handle.slot);
        self.active_count -= 1;
        Ok(value)
    }

    pub fn len(&self) -> usize {
        self.active_count
    }

    pub fn is_empty(&self) -> bool {
        self.active_count == 0
    }

    /// Removes all active values and invalidates all outstanding handles.
    pub fn clear(&mut self) {
        self.free_list.clear();
        for (idx, entry) in self.slots.iter_mut().enumerate() {
            if entry.value.take().is_some() {
                entry.generation = entry.generation.wrapping_add(1).max(1);
            }
            self.free_list.push(idx as u32);
        }
        self.active_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_remove_and_reject_stale_handle() {
        let mut arena = HandleArena::new(7);
        let h1 = arena.insert("player".to_string()).unwrap();
        assert_eq!(arena.len(), 1);
        assert_eq!(arena.get(h1).unwrap(), "player");

        let removed = arena.remove(h1).unwrap();
        assert_eq!(removed, "player");
        assert!(arena.is_empty());

        // Stale handle must fail after removal
        assert!(matches!(arena.get(h1), Err(PyronError::NotFound(_))));
        assert!(matches!(arena.remove(h1), Err(PyronError::NotFound(_))));

        // Slot is reused with a bumped generation
        let h2 = arena.insert("enemy".to_string()).unwrap();
        assert_eq!(h2.slot(), h1.slot());
        assert_ne!(h2.generation(), h1.generation());
        assert_eq!(arena.get(h2).unwrap(), "enemy");
        assert!(matches!(arena.get(h1), Err(PyronError::NotFound(_))));
    }

    #[test]
    fn rejects_mismatched_kind() {
        let arena: HandleArena<u32> = HandleArena::new(1);
        let wrong = ResourceHandle::new(0, 1, 2);
        assert!(matches!(
            arena.get(wrong),
            Err(PyronError::InvalidArgument(_))
        ));
    }

    #[test]
    fn clear_invalidates_all_handles() {
        let mut arena = HandleArena::new(3);
        let h1 = arena.insert(10).unwrap();
        let h2 = arena.insert(20).unwrap();
        arena.clear();
        assert!(arena.is_empty());
        assert!(matches!(arena.get(h1), Err(PyronError::NotFound(_))));
        assert!(matches!(arena.get(h2), Err(PyronError::NotFound(_))));
    }
}
