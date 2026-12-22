//! Core PYRON engine runtime combining lifecycle, timing, events, and resource registry.

use crate::config::EngineConfig;
use crate::error::{PyronError, PyronResult};
use crate::events::{EngineEvent, EventQueue};
use crate::handle::{HandleArena, ResourceHandle};
use crate::lifecycle::LifecycleState;
use crate::timing::{FrameStep, FrameTimer};

/// Native core runtime (windowing and Vulkan rendering attach in Phases 4–5).
#[derive(Debug)]
pub struct Engine {
    config: EngineConfig,
    state: LifecycleState,
    timer: FrameTimer,
    events: EventQueue,
    resources: HandleArena<String>,
    should_close: bool,
}

impl Engine {
    /// Creates and validates a new engine runtime instance.
    pub fn new(config: EngineConfig) -> PyronResult<Self> {
        config.validate()?;
        let timer = FrameTimer::new(config.fixed_timestep, config.max_delta_time);
        Ok(Self {
            config,
            state: LifecycleState::Created,
            timer,
            events: EventQueue::new(),
            resources: HandleArena::new(1),
            should_close: false,
        })
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    pub fn state(&self) -> LifecycleState {
        self.state
    }

    pub fn should_close(&self) -> bool {
        self.should_close
    }

    pub fn frame_count(&self) -> u64 {
        self.timer.frame_count()
    }

    pub fn elapsed_time(&self) -> f64 {
        self.timer.elapsed_time()
    }

    pub fn delta_time(&self) -> f64 {
        self.timer.delta_time()
    }

    pub fn fps(&self) -> f64 {
        self.timer.fps()
    }

    /// Transitions the engine into `Running`.
    pub fn start(&mut self) -> PyronResult<()> {
        self.state = self.state.transition_to(LifecycleState::Running)?;
        self.should_close = false;
        Ok(())
    }

    /// Requests the engine loop to stop cleanly on the next check.
    pub fn request_close(&mut self) {
        self.should_close = true;
        self.events.push(EngineEvent::Quit);
    }

    /// Transitions the engine from `Running` to `Stopped`.
    pub fn stop(&mut self) -> PyronResult<()> {
        self.state = self.state.transition_to(LifecycleState::Stopped)?;
        Ok(())
    }

    /// Queues an event to be drained on the main thread.
    pub fn push_event(&mut self, event: EngineEvent) {
        if matches!(event, EngineEvent::Quit) {
            self.should_close = true;
        }
        if let EngineEvent::Resized { width, height } = event {
            if width > 0 && height > 0 {
                self.config.width = width;
                self.config.height = height;
            }
        }
        self.events.push(event);
    }

    /// Drains all queued events in FIFO order.
    pub fn drain_events(&mut self) -> Vec<EngineEvent> {
        self.events.drain_all()
    }

    /// Advances one frame tick using wall-clock time.
    pub fn tick(&mut self) -> PyronResult<FrameStep> {
        if self.state != LifecycleState::Running {
            return Err(PyronError::InvalidArgument(format!(
                "cannot tick engine while in '{}' state",
                self.state.as_str()
            )));
        }
        Ok(self.timer.tick())
    }

    /// Advances one frame tick using an explicit delta time (deterministic tests).
    pub fn tick_with_dt(&mut self, dt: f64) -> PyronResult<FrameStep> {
        if self.state != LifecycleState::Running {
            return Err(PyronError::InvalidArgument(format!(
                "cannot tick engine while in '{}' state",
                self.state.as_str()
            )));
        }
        Ok(self.timer.advance_with_dt(dt))
    }

    pub fn register_resource(&mut self, label: String) -> PyronResult<ResourceHandle> {
        if self.state == LifecycleState::Shutdown {
            return Err(PyronError::AlreadyShutdown);
        }
        self.resources.insert(label)
    }

    pub fn get_resource(&self, handle: ResourceHandle) -> PyronResult<&str> {
        if self.state == LifecycleState::Shutdown {
            return Err(PyronError::AlreadyShutdown);
        }
        self.resources.get(handle).map(String::as_str)
    }

    pub fn resource_count(&self) -> usize {
        self.resources.len()
    }

    /// Idempotently shuts down the engine and clears all managed resources.
    pub fn shutdown(&mut self) {
        self.state = LifecycleState::Shutdown;
        self.should_close = true;
        self.resources.clear();
        let _ = self.events.drain_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_lifecycle_events_and_resources() {
        let mut engine = Engine::new(EngineConfig::default()).unwrap();
        assert_eq!(engine.state(), LifecycleState::Created);

        // Cannot tick before starting
        assert!(engine.tick_with_dt(0.016).is_err());

        engine.start().unwrap();
        let h = engine.register_resource("player".into()).unwrap();
        assert_eq!(engine.get_resource(h).unwrap(), "player");

        let step = engine.tick_with_dt(1.0 / 60.0).unwrap();
        assert_eq!(step.frame_index, 1);

        engine.push_event(EngineEvent::Resized {
            width: 1920,
            height: 1080,
        });
        assert_eq!(engine.config().width, 1920);
        assert_eq!(engine.config().height, 1080);

        engine.request_close();
        assert!(engine.should_close());
        let events = engine.drain_events();
        assert_eq!(events.len(), 2);

        engine.shutdown();
        assert_eq!(engine.state(), LifecycleState::Shutdown);
        assert_eq!(engine.resource_count(), 0);
        assert!(matches!(
            engine.register_resource("late".into()),
            Err(PyronError::AlreadyShutdown)
        ));
    }
}
