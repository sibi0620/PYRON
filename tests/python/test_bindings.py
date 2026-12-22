"""Phase 2 tests for the PyO3 native binding layer."""

from array import array

import pytest

import pyron
from pyron import _native
from pyron.errors import (
    EngineStateError,
    InvalidArgumentError,
    PyronError,
    ResourceNotFoundError,
    VersionMismatchError,
)


def test_exception_hierarchy() -> None:
    assert issubclass(InvalidArgumentError, PyronError)
    assert issubclass(ResourceNotFoundError, PyronError)
    assert issubclass(VersionMismatchError, PyronError)
    assert issubclass(EngineStateError, PyronError)


def test_version_compatibility_check() -> None:
    assert pyron.native_abi_version() >= 1
    pyron.check_version_compatibility(pyron.__version__)
    with pytest.raises(VersionMismatchError):
        pyron.check_version_compatibility("99.0.0")


def test_resource_registry_lifecycle_and_stale_handles() -> None:
    reg = pyron.ResourceRegistry(kind=5)
    assert len(reg) == 0

    h1 = reg.insert("texture_player")
    assert isinstance(h1, pyron.ResourceHandle)
    assert h1.kind == 5
    assert reg.get(h1) == "texture_player"
    assert len(reg) == 1

    # Hashable and comparable
    lookup = {h1: "ok"}
    assert lookup[h1] == "ok"
    assert "ResourceHandle(" in repr(h1)

    removed = reg.remove(h1)
    assert removed == "texture_player"
    assert len(reg) == 0

    with pytest.raises(ResourceNotFoundError):
        reg.get(h1)

    # Kind mismatch rejected
    other = pyron.ResourceRegistry(kind=9)
    h_other = other.insert("mesh_cube")
    with pytest.raises(InvalidArgumentError):
        reg.get(h_other)

    # Shutdown invalidates handles and prevents further mutation
    reg.insert("sprite_enemy")
    reg.shutdown()
    assert reg.is_closed
    assert len(reg) == 0
    with pytest.raises(EngineStateError):
        reg.insert("after_shutdown")


def test_batch_transform_points_2d() -> None:
    points = [(1.0, 2.0), (-3.0, 4.0), (0.0, 0.0)]
    result = pyron.transform_points_2d(points, offset=(10.0, -5.0), scale=(2.0, 3.0))
    assert result == [(12.0, 1.0), (4.0, 7.0), (10.0, -5.0)]


def test_buffer_protocol_sum_f32() -> None:
    buf = array("f", [1.5, 2.25, -0.75, 5.0])
    assert pyron.sum_f32_buffer(buf) == pytest.approx(8.0, rel=1e-6)
    assert pyron.sum_f32_buffer(memoryview(buf)) == pytest.approx(8.0, rel=1e-6)

    with pytest.raises(InvalidArgumentError):
        pyron.sum_f32_buffer("not a buffer")


def test_shutdown_flag_is_idempotent() -> None:
    _native._reset_shutdown_for_tests()
    try:
        assert not pyron.is_shutdown()
        pyron.shutdown()
        assert pyron.is_shutdown()
        pyron.shutdown()
        assert pyron.is_shutdown()
        assert pyron.get_backend_info()["is_shutdown"] is True
    finally:
        _native._reset_shutdown_for_tests()
