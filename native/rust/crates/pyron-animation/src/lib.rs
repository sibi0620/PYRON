//! Sprite frame animations and linear keyframe timelines for PYRON.

use pyron_core::{PyronError, PyronResult};

/// Frame-based 2D sprite animation player.
#[derive(Debug, Clone)]
pub struct SpriteAnimation {
    frames: Vec<u32>,
    fps: f32,
    looping: bool,
    elapsed: f32,
    finished: bool,
}

impl SpriteAnimation {
    pub fn new(frames: Vec<u32>, fps: f32, looping: bool) -> PyronResult<Self> {
        if frames.is_empty() {
            return Err(PyronError::InvalidArgument(
                "sprite animation must contain at least one frame".into(),
            ));
        }
        if !fps.is_finite() || fps <= 0.0 {
            return Err(PyronError::InvalidArgument(
                "sprite animation fps must be positive and finite".into(),
            ));
        }
        Ok(Self {
            frames,
            fps,
            looping,
            elapsed: 0.0,
            finished: false,
        })
    }

    pub fn update(&mut self, dt: f32) {
        if dt <= 0.0 || self.finished {
            return;
        }
        self.elapsed += dt;
        let duration = self.frames.len() as f32 / self.fps;
        if self.looping {
            self.elapsed %= duration;
        } else if self.elapsed >= duration {
            self.elapsed = duration;
            self.finished = true;
        }
    }

    pub fn current_frame(&self) -> u32 {
        let len = self.frames.len();
        if self.finished {
            return self.frames[len - 1];
        }
        let idx = ((self.elapsed * self.fps).floor() as usize).min(len - 1);
        self.frames[idx]
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn reset(&mut self) {
        self.elapsed = 0.0;
        self.finished = false;
    }
}

/// Scalar keyframe track with linear interpolation.
#[derive(Debug, Clone)]
pub struct KeyframeTrack {
    keys: Vec<(f32, f32)>,
}

impl KeyframeTrack {
    pub fn new(mut keys: Vec<(f32, f32)>) -> PyronResult<Self> {
        if keys.is_empty() {
            return Err(PyronError::InvalidArgument(
                "keyframe track must contain at least one keyframe".into(),
            ));
        }
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(Self { keys })
    }

    pub fn duration(&self) -> f32 {
        self.keys.last().map_or(0.0, |k| k.0)
    }

    pub fn sample(&self, time: f32) -> f32 {
        if time <= self.keys[0].0 {
            return self.keys[0].1;
        }
        for window in self.keys.windows(2) {
            let (t0, v0) = window[0];
            let (t1, v1) = window[1];
            if time <= t1 {
                let span = (t1 - t0).max(1e-6);
                let alpha = (time - t0) / span;
                return v0 + (v1 - v0) * alpha;
            }
        }
        self.keys[self.keys.len() - 1].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_animation_steps_and_finishes() {
        let mut anim = SpriteAnimation::new(vec![0, 1, 2, 3], 4.0, false).unwrap();
        assert_eq!(anim.current_frame(), 0);
        anim.update(0.3);
        assert_eq!(anim.current_frame(), 1);
        anim.update(2.0);
        assert!(anim.is_finished());
        assert_eq!(anim.current_frame(), 3);
        anim.reset();
        assert!(!anim.is_finished());
        assert_eq!(anim.current_frame(), 0);
    }

    #[test]
    fn keyframe_track_interpolates_linearly() {
        let track = KeyframeTrack::new(vec![(0.0, 0.0), (2.0, 10.0)]).unwrap();
        assert!((track.sample(1.0) - 5.0).abs() < 1e-5);
        assert_eq!(track.sample(-1.0), 0.0);
        assert_eq!(track.sample(5.0), 10.0);
    }
}
