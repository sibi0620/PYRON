//! Engine lifecycle state machine.

use crate::error::{PyronError, PyronResult};

/// Explicit runtime lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    Created,
    Running,
    Stopped,
    Shutdown,
}

impl LifecycleState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Running => "running",
            Self::Stopped => "stopped",
            Self::Shutdown => "shutdown",
        }
    }

    pub fn transition_to(self, next: Self) -> PyronResult<Self> {
        let valid = matches!(
            (self, next),
            (Self::Created, Self::Running)
                | (Self::Stopped, Self::Running)
                | (Self::Running, Self::Stopped)
                | (Self::Created, Self::Shutdown)
                | (Self::Running, Self::Shutdown)
                | (Self::Stopped, Self::Shutdown)
                | (Self::Shutdown, Self::Shutdown)
        );

        if valid {
            Ok(next)
        } else {
            Err(PyronError::InvalidArgument(format!(
                "invalid lifecycle transition: {} -> {}",
                self.as_str(),
                next.as_str()
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_transitions_succeed() {
        let s = LifecycleState::Created;
        let s = s.transition_to(LifecycleState::Running).unwrap();
        let s = s.transition_to(LifecycleState::Stopped).unwrap();
        let s = s.transition_to(LifecycleState::Running).unwrap();
        let s = s.transition_to(LifecycleState::Shutdown).unwrap();
        // Shutdown is idempotent
        assert_eq!(
            s.transition_to(LifecycleState::Shutdown).unwrap(),
            LifecycleState::Shutdown
        );
    }

    #[test]
    fn cannot_restart_after_shutdown() {
        let err = LifecycleState::Shutdown.transition_to(LifecycleState::Running);
        assert!(matches!(err, Err(PyronError::InvalidArgument(_))));
    }
}
