//! Engine event queue for main-thread event processing.

use std::collections::VecDeque;

/// Core engine events processed on the main thread each frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    Quit,
    Resized { width: u32, height: u32 },
    Custom(String),
}

/// FIFO queue storing pending engine events.
#[derive(Debug, Default)]
pub struct EventQueue {
    events: VecDeque<EngineEvent>,
}

impl EventQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, event: EngineEvent) {
        self.events.push_back(event);
    }

    pub fn drain_all(&mut self) -> Vec<EngineEvent> {
        self.events.drain(..).collect()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifo_push_and_drain() {
        let mut q = EventQueue::new();
        q.push(EngineEvent::Resized {
            width: 800,
            height: 600,
        });
        q.push(EngineEvent::Custom("ping".into()));
        assert_eq!(q.len(), 2);

        let drained = q.drain_all();
        assert_eq!(drained.len(), 2);
        assert!(q.is_empty());
        assert_eq!(drained[1], EngineEvent::Custom("ping".into()));
    }
}
