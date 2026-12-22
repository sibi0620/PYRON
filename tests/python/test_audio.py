"""Phase 11 tests for `pyron.AudioMixer`."""

import pytest

import pyron
from pyron.errors import ResourceNotFoundError


def test_audio_mixer_playback_and_spatial_gain() -> None:
    mixer = pyron.AudioMixer()
    mixer.master_volume = 0.8
    mixer.set_listener_position((0.0, 0.0, 0.0))

    sfx = mixer.register_sound("jump.wav", sample_rate=48000, channels=1, duration_secs=0.3)
    ch = mixer.play(sfx, volume=1.0, pitch=1.1, looping=False, position=(5.0, 0.0, 0.0))
    assert mixer.active_channel_count == 1
    assert mixer.spatial_gain((5.0, 0.0, 0.0), 10.0) == pytest.approx(0.4, abs=1e-5)
    assert mixer.spatial_gain((20.0, 0.0, 0.0), 10.0) == 0.0

    mixer.stop(ch)
    assert mixer.active_channel_count == 0

    with pytest.raises(ResourceNotFoundError):
        mixer.play(9999)
