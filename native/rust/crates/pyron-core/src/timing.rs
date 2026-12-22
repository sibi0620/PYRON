//! Frame timing, delta-time clamping, and fixed-timestep accumulation.

use std::time::Instant;

/// Result of advancing the frame timer for one frame tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameStep {
    pub frame_index: u64,
    pub delta_time: f64,
    pub elapsed_time: f64,
    pub fixed_steps: u32,
    pub fixed_dt: f64,
    pub alpha: f64,
    pub fps: f64,
}

/// Manages frame timing with clamped variable delta time and fixed-timestep accumulator.
#[derive(Debug)]
pub struct FrameTimer {
    start_instant: Instant,
    last_tick: Instant,
    fixed_timestep: f64,
    max_delta_time: f64,
    accumulator: f64,
    elapsed_time: f64,
    frame_count: u64,
    last_delta: f64,
    fps_estimate: f64,
}

impl FrameTimer {
    pub fn new(fixed_timestep: f64, max_delta_time: f64) -> Self {
        let now = Instant::now();
        Self {
            start_instant: now,
            last_tick: now,
            fixed_timestep,
            max_delta_time,
            accumulator: 0.0,
            elapsed_time: 0.0,
            frame_count: 0,
            last_delta: 0.0,
            fps_estimate: 0.0,
        }
    }

    /// Advances the timer using wall-clock time since the previous tick.
    pub fn tick(&mut self) -> FrameStep {
        let now = Instant::now();
        let raw_dt = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;
        self.advance_with_dt(raw_dt)
    }

    /// Advances the timer using an explicit delta time (useful for deterministic tests).
    pub fn advance_with_dt(&mut self, raw_dt: f64) -> FrameStep {
        let dt = raw_dt.max(0.0).min(self.max_delta_time);
        self.last_delta = dt;
        self.elapsed_time += dt;
        self.accumulator += dt;

        let mut fixed_steps = 0u32;
        while self.accumulator >= self.fixed_timestep {
            self.accumulator -= self.fixed_timestep;
            fixed_steps += 1;
        }

        let alpha = self.accumulator / self.fixed_timestep;
        self.frame_count += 1;

        if dt > 0.0 {
            let instant_fps = 1.0 / dt;
            if self.fps_estimate == 0.0 {
                self.fps_estimate = instant_fps;
            } else {
                // Exponential smoothing for readable FPS readout
                self.fps_estimate = self.fps_estimate * 0.9 + instant_fps * 0.1;
            }
        }

        FrameStep {
            frame_index: self.frame_count,
            delta_time: dt,
            elapsed_time: self.elapsed_time,
            fixed_steps,
            fixed_dt: self.fixed_timestep,
            alpha,
            fps: self.fps_estimate,
        }
    }

    pub fn elapsed_time(&self) -> f64 {
        self.elapsed_time
    }

    pub fn wall_elapsed(&self) -> f64 {
        self.start_instant.elapsed().as_secs_f64()
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn delta_time(&self) -> f64 {
        self.last_delta
    }

    pub fn fps(&self) -> f64 {
        self.fps_estimate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulator_produces_expected_fixed_steps() {
        let mut timer = FrameTimer::new(0.01, 0.25);
        let step = timer.advance_with_dt(0.035);
        assert_eq!(step.frame_index, 1);
        assert_eq!(step.fixed_steps, 3);
        assert!((step.alpha - 0.5).abs() < 1e-6);
        assert!((step.delta_time - 0.035).abs() < 1e-9);
    }

    #[test]
    fn clamps_large_delta_spikes() {
        let mut timer = FrameTimer::new(1.0 / 60.0, 0.1);
        let step = timer.advance_with_dt(5.0);
        assert!((step.delta_time - 0.1).abs() < 1e-9);
        assert_eq!(step.fixed_steps, 6);
    }
}
