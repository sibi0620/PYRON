#include <cassert>
#include <iostream>

#include "pyron/pyron_abi.h"

int main() {
    pyron_abi_version_t version{};

    assert(pyron_cpp_abi_version(nullptr) == PYRON_ERR_INVALID_ARG);
    assert(pyron_cpp_abi_version(&version) == PYRON_OK);
    assert(version.major == PYRON_CPP_ABI_MAJOR);
    assert(version.minor == PYRON_CPP_ABI_MINOR);
    assert(version.patch == PYRON_CPP_ABI_PATCH);

    std::cout << "pyron_cpp ABI v" << version.major << "." << version.minor << "." << version.patch
              << " OK\n";
    return 0;
}
