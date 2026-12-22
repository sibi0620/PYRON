//! Multi-frame-in-flight scheduler tracking active slots and retirement watermarks.

/// Coordinates frame-in-flight slots so GPU resources are never overwritten while in use.
#[derive(Debug)]
pub struct FrameScheduler {
    max_frames_in_flight: usize,
    frame_index: u64,
    slot_index: usize,
}

impl FrameScheduler {
    pub fn new(max_frames_in_flight: usize) -> Self {
        Self {
            max_frames_in_flight: max_frames_in_flight.max(1),
            frame_index: 0,
            slot_index: 0,
        }
    }

    pub fn max_frames_in_flight(&self) -> usize {
        self.max_frames_in_flight
    }

    pub fn current_frame(&self) -> u64 {
        self.frame_index
    }

    pub fn current_slot(&self) -> usize {
        self.slot_index
    }

    /// Returns the newest frame index guaranteed complete before reusing the current slot.
    pub fn safe_completed_frame(&self) -> Option<u64> {
        let lag = self.max_frames_in_flight as u64;
        self.frame_index.checked_sub(lag)
    }

    /// Advances to the next frame slot.
    pub fn advance(&mut self) -> (u64, usize) {
        self.frame_index += 1;
        self.slot_index = (self.slot_index + 1) % self.max_frames_in_flight;
        (self.frame_index, self.slot_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_slots_and_computes_safe_retirement_frame() {
        let mut sched = FrameScheduler::new(2);
        assert_eq!(sched.current_frame(), 0);
        assert_eq!(sched.current_slot(), 0);
        assert_eq!(sched.safe_completed_frame(), None);

        assert_eq!(sched.advance(), (1, 1));
        assert_eq!(sched.safe_completed_frame(), None);

        assert_eq!(sched.advance(), (2, 0));
        assert_eq!(sched.safe_completed_frame(), Some(0));

        assert_eq!(sched.advance(), (3, 1));
        assert_eq!(sched.safe_completed_frame(), Some(1));
    }
}
