"""Audio mixer and 3D spatial attenuation API backed by `pyron-audio`."""

from __future__ import annotations

from pyron.native.loader import NativeAudioMixer


class AudioMixer:
    """Headless-safe audio mixer managing sound clips, channels, and listener attenuation."""

    def __init__(self) -> None:
        self._native = NativeAudioMixer()

    @property
    def master_volume(self) -> float:
        return float(self._native.master_volume)

    @master_volume.setter
    def master_volume(self, value: float) -> None:
        self._native.master_volume = value

    def set_listener_position(self, pos: tuple[float, float, float]) -> None:
        self._native.set_listener_position(pos)

    def register_sound(
        self,
        name: str,
        *,
        sample_rate: int = 48000,
        channels: int = 2,
        duration_secs: float = 0.0,
    ) -> int:
        return int(
            self._native.register_sound(
                name,
                sample_rate=sample_rate,
                channels=channels,
                duration_secs=duration_secs,
            )
        )

    def play(
        self,
        sound_id: int,
        *,
        volume: float = 1.0,
        pitch: float = 1.0,
        looping: bool = False,
        position: tuple[float, float, float] | None = None,
    ) -> int:
        return int(
            self._native.play(
                sound_id,
                volume=volume,
                pitch=pitch,
                looping=looping,
                position=position,
            )
        )

    def stop(self, channel_id: int) -> None:
        self._native.stop(channel_id)

    def stop_all(self) -> None:
        self._native.stop_all()

    @property
    def active_channel_count(self) -> int:
        return int(self._native.active_channel_count())

    def spatial_gain(self, source_pos: tuple[float, float, float], max_distance: float) -> float:
        return float(self._native.spatial_gain(source_pos, max_distance))
