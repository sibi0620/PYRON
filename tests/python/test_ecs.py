"""Phase 9 tests for `pyron.Scene`, `pyron.SceneManager`, and native ECS handles."""

import pytest

import pyron
from pyron.errors import ResourceNotFoundError


def test_scene_entities_hierarchy_and_components() -> None:
    scene = pyron.Scene("Level1")
    player = scene.create_entity("player")
    sword = scene.create_entity("weapon")

    scene.set_transform(player, position=(10.0, 2.0, 0.0))
    scene.set_transform(sword, position=(1.0, 0.5, 0.0))
    scene.set_parent(sword, player)

    assert scene.get_world_position(sword) == (11.0, 2.5, 0.0)
    scene.set_component(player, "hp", "100")
    assert scene.get_component(player, "hp") == "100"
    assert scene.find_by_tag("player") == [player]

    scene.destroy_entity(player)
    assert not scene.is_alive(player)
    assert scene.entity_count == 1
    with pytest.raises(ResourceNotFoundError):
        scene.get_position(player)


def test_scene_manager_switching_and_unload() -> None:
    mgr = pyron.SceneManager()
    menu = pyron.Scene("Menu")
    game = pyron.Scene("Game")
    game.create_entity("hero")

    mgr.register(menu, make_active=True)
    mgr.register(game)
    assert mgr.active is menu

    active = mgr.switch("Game")
    assert active is game
    assert game.entity_count == 1

    mgr.unload("Game")
    assert game.entity_count == 0
    assert mgr.active is menu

    with pytest.raises(ResourceNotFoundError):
        mgr.switch("Missing")
