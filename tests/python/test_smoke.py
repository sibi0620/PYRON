"""Phase 1 smoke tests verifying Python imports and calls the native Rust module."""

import pyron


def test_package_version_matches_native_version() -> None:
    native_ver = pyron.native_version()
    assert isinstance(native_ver, str)
    assert native_ver == pyron.__version__


def test_backend_info_fields() -> None:
    info = pyron.get_backend_info()
    assert info["engine_version"] == pyron.native_version()
    assert info["target_arch"]
    assert info["target_os"]
    assert info["profile"] in {"debug", "release"}
