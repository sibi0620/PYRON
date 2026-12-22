"""ECS Scene and SceneManager wrappers backed by `pyron-ecs`."""

from __future__ import annotations

from pyron.errors import ResourceNotFoundError
from pyron.native.loader import Entity, NativeWorld


class Scene:
    """Named scene owning a native generational ECS world."""

    def __init__(self, name: str = "Main") -> None:
        self.name = name
        self._world = NativeWorld()

    def create_entity(self, tag: str | None = None) -> Entity:
        return self._world.spawn(tag)

    def destroy_entity(self, entity: Entity) -> None:
        self._world.despawn(entity)

    def is_alive(self, entity: Entity) -> bool:
        return bool(self._world.is_alive(entity))

    @property
    def entity_count(self) -> int:
        return int(self._world.entity_count())

    def set_tag(self, entity: Entity, tag: str | None) -> None:
        self._world.set_tag(entity, tag)

    def get_tag(self, entity: Entity) -> str | None:
        val = self._world.tag(entity)
        return None if val is None else str(val)

    def set_transform(
        self,
        entity: Entity,
        position: tuple[float, float, float] = (0.0, 0.0, 0.0),
        rotation: tuple[float, float, float] = (0.0, 0.0, 0.0),
        scale: tuple[float, float, float] = (1.0, 1.0, 1.0),
    ) -> None:
        self._world.set_transform(entity, position, rotation, scale)

    def get_position(self, entity: Entity) -> tuple[float, float, float]:
        x, y, z = self._world.position(entity)
        return (float(x), float(y), float(z))

    def get_world_position(self, entity: Entity) -> tuple[float, float, float]:
        x, y, z = self._world.world_position(entity)
        return (float(x), float(y), float(z))

    def set_parent(self, entity: Entity, parent: Entity | None) -> None:
        self._world.set_parent(entity, parent)

    def set_component(self, entity: Entity, name: str, value: str) -> None:
        self._world.set_component(entity, name, value)

    def get_component(self, entity: Entity, name: str) -> str | None:
        val = self._world.get_component(entity, name)
        return None if val is None else str(val)

    def find_by_tag(self, tag: str) -> list[Entity]:
        return list(self._world.find_by_tag(tag))

    def clear(self) -> None:
        self._world.clear()


class SceneManager:
    """Manages registration, switching, and unloading of named scenes."""

    def __init__(self) -> None:
        self._scenes: dict[str, Scene] = {}
        self._active_name: str | None = None

    def register(self, scene: Scene, *, make_active: bool = False) -> None:
        self._scenes[scene.name] = scene
        if make_active or self._active_name is None:
            self._active_name = scene.name

    def switch(self, name: str) -> Scene:
        if name not in self._scenes:
            raise ResourceNotFoundError(f"scene '{name}' is not registered")
        self._active_name = name
        return self._scenes[name]

    @property
    def active(self) -> Scene | None:
        if self._active_name is None:
            return None
        return self._scenes.get(self._active_name)

    def unload(self, name: str) -> None:
        scene = self._scenes.pop(name, None)
        if scene is not None:
            scene.clear()
        if self._active_name == name:
            self._active_name = next(iter(self._scenes), None)
