"""Milestone J tests for timers, particles, and JSON scene serialization."""

from pathlib import Path

from pyron.systems import ParticleSystem2D, Timer, load_scene_json, save_scene_json


def test_timer_one_shot_and_repeating() -> None:
    once = Timer(duration=1.0, repeating=False)
    assert once.update(0.6) is False
    assert once.update(0.5) is True
    assert once.update(2.0) is False

    rep = Timer(duration=0.5, repeating=True)
    assert rep.update(0.6) is True
    assert rep.update(0.6) is True
    assert rep.fired_count == 2


def test_particle_system_updates_and_expires() -> None:
    ps = ParticleSystem2D()
    ps.emit(0.0, 0.0, 10.0, -5.0, life=1.0)
    ps.update(0.5)
    assert len(ps.particles) == 1
    assert ps.particles[0].x == 5.0
    ps.update(0.6)
    assert len(ps.particles) == 0


def test_scene_json_roundtrip(tmp_path: Path) -> None:
    payload = {"scene": "Level1", "entities": [{"tag": "player", "pos": [1, 2, 3]}]}
    out = tmp_path / "scene.json"
    save_scene_json(out, payload)
    assert load_scene_json(out) == payload
