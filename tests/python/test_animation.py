"""Phase 12 tests for `pyron.animation` (`SpriteAnimation` and `KeyframeTrack`)."""

import pytest

import pyron
from pyron.errors import InvalidArgumentError


def test_sprite_animation_playback() -> None:
    anim = pyron.SpriteAnimation([0, 1, 2, 3], fps=4.0, looping=False)
    assert anim.current_frame == 0
    anim.update(0.3)
    assert anim.current_frame == 1
    anim.update(2.0)
    assert anim.is_finished
    assert anim.current_frame == 3
    anim.reset()
    assert not anim.is_finished
    assert anim.current_frame == 0

    with pytest.raises(InvalidArgumentError):
        pyron.SpriteAnimation([], fps=10.0)


def test_keyframe_track_interpolation() -> None:
    track = pyron.KeyframeTrack([(0.0, 0.0), (2.0, 10.0)])
    assert track.duration == pytest.approx(2.0)
    assert track.sample(1.0) == pytest.approx(5.0)
    assert track.sample(-1.0) == pytest.approx(0.0)
    assert track.sample(5.0) == pytest.approx(10.0)
