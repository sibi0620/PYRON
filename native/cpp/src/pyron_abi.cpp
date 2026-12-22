#include "pyron/pyron_abi.h"

extern "C" pyron_status_t pyron_cpp_abi_version(pyron_abi_version_t* out_version) {
    if (out_version == nullptr) {
        return PYRON_ERR_INVALID_ARG;
    }

    out_version->major = PYRON_CPP_ABI_MAJOR;
    out_version->minor = PYRON_CPP_ABI_MINOR;
    out_version->patch = PYRON_CPP_ABI_PATCH;
    return PYRON_OK;
}
