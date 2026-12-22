"""Phase 5 tests verifying real Vulkan 1.3+ initialization and GPU capability probing."""

import pyron


def test_probe_vulkan_reports_gpu_capabilities() -> None:
    info = pyron.probe_vulkan(request_validation=True)
    assert isinstance(info["device_name"], str)
    assert len(info["device_name"]) > 0
    assert info["device_type"] in {
        "discrete_gpu",
        "integrated_gpu",
        "virtual_gpu",
        "cpu",
        "other",
    }
    assert isinstance(info["api_version"], str)
    assert info["graphics_queue_family"] >= 0
    assert isinstance(info["supports_dynamic_rendering"], bool)
    assert isinstance(info["supports_synchronization2"], bool)
    assert isinstance(info["supports_timeline_semaphores"], bool)
    assert isinstance(info["supports_descriptor_indexing"], bool)
    assert isinstance(info["validation_enabled"], bool)


def test_probe_vulkan_buffers_roundtrip_no_leaks() -> None:
    payload = bytes(i % 251 for i in range(2048))
    res = pyron.probe_vulkan_buffers(payload, request_validation=True)
    assert res["roundtrip_ok"] is True
    assert res["bytes_verified"] == len(payload)
    assert res["total_allocations"] == 1
    assert res["live_allocations_after_cleanup"] == 0
    assert res["live_bytes_after_cleanup"] == 0
