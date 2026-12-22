cmake_minimum_required(VERSION 3.20)
project(pyron_native_cpp VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(pyron_cpp STATIC
    src/pyron_abi.cpp
)

target_include_directories(pyron_cpp
    PUBLIC
        "${CMAKE_CURRENT_SOURCE_DIR}/include"
)

if(MSVC)
    target_compile_options(pyron_cpp PRIVATE /W4 /WX)
else()
    target_compile_options(pyron_cpp PRIVATE -Wall -Wextra -Wpedantic -Werror)
endif()

enable_testing()

add_executable(pyron_cpp_test_abi
    tests/test_abi.cpp
)
target_link_libraries(pyron_cpp_test_abi PRIVATE pyron_cpp)
add_test(NAME pyron_cpp_test_abi COMMAND pyron_cpp_test_abi)
