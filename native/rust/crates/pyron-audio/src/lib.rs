//! Audio mixer, channel state, and 3D spatial attenuation for PYRON.

use std::collections::HashMap;

use pyron_core::{PyronError, PyronResult};

/// Decoded PCM WAV metadata and sample payload (pure-Rust, zero external crates).
#[derive(Debug, Clone)]
pub struct WavData {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    pub duration_secs: f32,
    pub data_bytes: usize,
}

/// Parses a standard uncompressed PCM `.wav` file header and returns clip metadata.
pub fn load_wav_info(path: impl AsRef<std::path::Path>) -> PyronResult<WavData> {
    let bytes = std::fs::read(path.as_ref()).map_err(|e| {
        PyronError::NotFound(format!(
            "failed to read WAV '{}': {e}",
            path.as_ref().display()
        ))
    })?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(PyronError::InvalidArgument(
            "invalid WAV header (expected RIFF/WAVE)".into(),
        ));
    }

    let mut pos = 12usize;
    let mut sample_rate = 0u32;
    let mut channels = 0u16;
    let mut bits_per_sample = 0u16;
    let mut data_bytes = 0usize;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let payload = pos + 8;
        if payload + size > bytes.len() {
            break;
        }
        if id == b"fmt " && size >= 16 {
            channels = u16::from_le_bytes([bytes[payload + 2], bytes[payload + 3]]);
            sample_rate = u32::from_le_bytes([
                bytes[payload + 4],
                bytes[payload + 5],
                bytes[payload + 6],
                bytes[payload + 7],
            ]);
            bits_per_sample = u16::from_le_bytes([bytes[payload + 14], bytes[payload + 15]]);
        } else if id == b"data" {
            data_bytes = size;
        }
        pos = payload + size + (size & 1);
    }

    if sample_rate == 0 || channels == 0 || bits_per_sample == 0 {
        return Err(PyronError::InvalidArgument(
            "WAV file is missing a valid fmt chunk".into(),
        ));
    }
    let bytes_per_sec =
        (sample_rate as f32) * (channels as f32) * ((bits_per_sample / 8).max(1) as f32);
    let duration_secs = if bytes_per_sec > 0.0 {
        (data_bytes as f32) / bytes_per_sec
    } else {
        0.0
    };

    Ok(WavData {
        sample_rate,
        channels,
        bits_per_sample,
        duration_secs,
        data_bytes,
    })
}

/// Decodes and plays a `.wav`, `.ogg`, or `.flac` audio file asynchronously using `rodio`.
///
/// Spawns a lightweight playback thread so the game loop never blocks.
pub fn play_sound_file(path: impl AsRef<std::path::Path>, volume: f32) -> PyronResult<()> {
    let path_buf = path.as_ref().to_path_buf();
    if !path_buf.exists() {
        return Err(PyronError::NotFound(format!(
            "audio file not found: '{}'",
            path_buf.display()
        )));
    }
    let vol = volume.clamp(0.0, 2.0);
    std::thread::spawn(move || {
        let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
            return;
        };
        let Ok(file) = std::fs::File::open(&path_buf) else {
            return;
        };
        let Ok(sink) = rodio::Sink::try_new(&handle) else {
            return;
        };
        sink.set_volume(vol);
        let Ok(source) = rodio::Decoder::new(std::io::BufReader::new(file)) else {
            return;
        };
        sink.append(source);
        sink.sleep_until_end();
    });
    Ok(())
}

/// Loaded sound clip metadata and PCM sample count.
#[derive(Debug, Clone)]
pub struct SoundClip {
    pub id: u64,
    pub name: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_secs: f32,
}

/// Active playback channel/voice.
#[derive(Debug, Clone)]
pub struct AudioChannel {
    pub id: u64,
    pub sound_id: u64,
    pub volume: f32,
    pub pitch: f32,
    pub looping: bool,
    pub playing: bool,
    pub position: Option<[f32; 3]>,
}

/// Native audio mixer managing clips, channels, master volume, and 3D listener attenuation.
#[derive(Debug)]
pub struct AudioMixer {
    master_volume: f32,
    listener_position: [f32; 3],
    clips: HashMap<u64, SoundClip>,
    channels: HashMap<u64, AudioChannel>,
    next_clip_id: u64,
    next_channel_id: u64,
}

impl Default for AudioMixer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioMixer {
    pub fn new() -> Self {
        Self {
            master_volume: 1.0,
            listener_position: [0.0, 0.0, 0.0],
            clips: HashMap::new(),
            channels: HashMap::new(),
            next_clip_id: 1,
            next_channel_id: 1,
        }
    }

    pub fn master_volume(&self) -> f32 {
        self.master_volume
    }

    pub fn set_master_volume(&mut self, volume: f32) {
        self.master_volume = volume.clamp(0.0, 1.0);
    }

    pub fn listener_position(&self) -> [f32; 3] {
        self.listener_position
    }

    pub fn set_listener_position(&mut self, pos: [f32; 3]) {
        self.listener_position = pos;
    }

    /// Registers a sound clip in the mixer and returns its opaque ID.
    pub fn register_sound(
        &mut self,
        name: String,
        sample_rate: u32,
        channels: u16,
        duration_secs: f32,
    ) -> PyronResult<u64> {
        if sample_rate == 0 || channels == 0 || duration_secs < 0.0 {
            return Err(PyronError::InvalidArgument(
                "sample_rate and channels must be > 0 and duration_secs >= 0".into(),
            ));
        }
        let id = self.next_clip_id;
        self.next_clip_id += 1;
        self.clips.insert(
            id,
            SoundClip {
                id,
                name,
                sample_rate,
                channels,
                duration_secs,
            },
        );
        Ok(id)
    }

    pub fn play(
        &mut self,
        sound_id: u64,
        volume: f32,
        pitch: f32,
        looping: bool,
        position: Option<[f32; 3]>,
    ) -> PyronResult<u64> {
        if !self.clips.contains_key(&sound_id) {
            return Err(PyronError::NotFound(format!(
                "sound clip {sound_id} not found"
            )));
        }
        let id = self.next_channel_id;
        self.next_channel_id += 1;
        self.channels.insert(
            id,
            AudioChannel {
                id,
                sound_id,
                volume: volume.clamp(0.0, 1.0),
                pitch: pitch.clamp(0.1, 4.0),
                looping,
                playing: true,
                position,
            },
        );
        Ok(id)
    }

    pub fn stop(&mut self, channel_id: u64) -> PyronResult<()> {
        let ch = self
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| PyronError::NotFound(format!("audio channel {channel_id} not found")))?;
        ch.playing = false;
        Ok(())
    }

    pub fn stop_all(&mut self) {
        for ch in self.channels.values_mut() {
            ch.playing = false;
        }
    }

    pub fn active_channel_count(&self) -> usize {
        self.channels.values().filter(|c| c.playing).count()
    }

    /// Computes linear spatial gain in `0.0..=1.0` from distance to the listener.
    pub fn spatial_gain(&self, source_pos: [f32; 3], max_distance: f32) -> f32 {
        if max_distance <= 0.0 {
            return 0.0;
        }
        let dx = source_pos[0] - self.listener_position[0];
        let dy = source_pos[1] - self.listener_position[1];
        let dz = source_pos[2] - self.listener_position[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt();
        (1.0 - dist / max_distance).clamp(0.0, 1.0) * self.master_volume
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_playback_and_spatial_attenuation() {
        let mut mixer = AudioMixer::new();
        mixer.set_master_volume(0.8);
        mixer.set_listener_position([0.0, 0.0, 0.0]);

        let sfx = mixer
            .register_sound("jump.wav".into(), 48_000, 1, 0.35)
            .unwrap();
        let ch = mixer
            .play(sfx, 1.0, 1.0, false, Some([5.0, 0.0, 0.0]))
            .unwrap();
        assert_eq!(mixer.active_channel_count(), 1);

        let gain_near = mixer.spatial_gain([0.0, 0.0, 0.0], 10.0);
        let gain_mid = mixer.spatial_gain([5.0, 0.0, 0.0], 10.0);
        let gain_far = mixer.spatial_gain([20.0, 0.0, 0.0], 10.0);
        assert!((gain_near - 0.8).abs() < 1e-6);
        assert!((gain_mid - 0.4).abs() < 1e-6);
        assert_eq!(gain_far, 0.0);

        mixer.stop(ch).unwrap();
        assert_eq!(mixer.active_channel_count(), 0);
    }

    #[test]
    fn cpal_host_device_enumeration_does_not_panic() {
        use cpal::traits::{DeviceTrait, HostTrait};
        let host = cpal::default_host();
        let _default_out = host.default_output_device().and_then(|d| d.name().ok());
    }
}
