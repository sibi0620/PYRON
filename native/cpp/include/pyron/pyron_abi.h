#ifndef PYRON_ABI_H
#define PYRON_ABI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** Semantic version of the PYRON C++ native module C ABI. */
#define PYRON_CPP_ABI_MAJOR 0u
#define PYRON_CPP_ABI_MINOR 1u
#define PYRON_CPP_ABI_PATCH 0u

/** Status codes returned across the PYRON C ABI boundary. */
typedef enum pyron_status_t {
    PYRON_OK = 0,
    PYRON_ERR_INVALID_ARG = 1,
    PYRON_ERR_OUT_OF_MEMORY = 2,
    PYRON_ERR_INTERNAL = 3
} pyron_status_t;

/** Packed ABI version descriptor. */
typedef struct pyron_abi_version_t {
    uint32_t major;
    uint32_t minor;
    uint32_t patch;
} pyron_abi_version_t;

/**
 * Writes the compiled C++ module ABI version into `out_version`.
 * Caller owns `out_version` and must pass a non-null pointer.
 */
pyron_status_t pyron_cpp_abi_version(pyron_abi_version_t* out_version);

#ifdef __cplusplus
}
#endif

#endif /* PYRON_ABI_H */
