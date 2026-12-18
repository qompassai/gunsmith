# Tiger Style CMake — Reference Project, Layout, and Arch Recipes

Detail file for `TIGER_STYLE_CMAKE.md`. Open when scaffolding a project, copying the reference build, or running the validation recipes.

## Reference Project

The reference is a small C++ library, `bounded`, exporting one function —
a clamp with validated bounds — whose build definition demonstrates the
guide: a floor with a range, target-based usage requirements, file sets,
a warnings interface target, presets as the only entry point, CTest wiring
with timeouts and labels, and install/export consumed through
`find_package`. It is deliberately small: a teaching reference for the
build contract, not a claim to exercise every policy (CPack, FetchContent
fallbacks, job pools are in the main guide, omitted here not simulated).

Root `CMakeLists.txt`:

```cmake
cmake_minimum_required(VERSION 3.25...4.4)

project(bounded VERSION 1.2.0 LANGUAGES CXX)

if(CMAKE_SOURCE_DIR STREQUAL CMAKE_BINARY_DIR)
    message(FATAL_ERROR
        "In-source builds are not supported; use 'cmake --preset dev'. "
        "Delete CMakeCache.txt and CMakeFiles/ from the source tree first.")
endif()

option(BOUNDED_BUILD_TESTS "Build the bounded test suite" ON)
set(BOUNDED_TEST_TIMEOUT_SECONDS 30 CACHE STRING
    "Per-test CTest timeout, seconds (unit tests are budgeted)")

# Project-wide default; targets may opt out with a documented reason.
set(CMAKE_COMPILE_WARNING_AS_ERROR ON)

include(GNUInstallDirs)
include(CMakePackageConfigHelpers)

add_subdirectory(cmake/warnings)   # defines bounded::warnings (INTERFACE)
add_subdirectory(src)              # defines bounded::core

if(BOUNDED_BUILD_TESTS)
    include(CTest)                 # top level only
    add_subdirectory(tests)
endif()

install(EXPORT boundedTargets
    FILE boundedTargets.cmake
    NAMESPACE bounded::
    DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/bounded)

configure_package_config_file(
    cmake/boundedConfig.cmake.in
    ${CMAKE_CURRENT_BINARY_DIR}/boundedConfig.cmake
    INSTALL_DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/bounded)

write_basic_package_version_file(
    ${CMAKE_CURRENT_BINARY_DIR}/boundedConfigVersion.cmake
    COMPATIBILITY SameMajorVersion)

install(FILES
    ${CMAKE_CURRENT_BINARY_DIR}/boundedConfig.cmake
    ${CMAKE_CURRENT_BINARY_DIR}/boundedConfigVersion.cmake
    DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/bounded)
```

`cmake/warnings/CMakeLists.txt` — warnings are a target, not a flag soup:

```cmake
add_library(bounded_warnings INTERFACE)
add_library(bounded::warnings ALIAS bounded_warnings)

target_compile_options(bounded_warnings INTERFACE
    $<$<CXX_COMPILER_ID:GNU,Clang>:-Wall -Wextra -Wpedantic>
    $<$<CXX_COMPILER_ID:MSVC>:/W4>)
```

`src/CMakeLists.txt` — the library and its contract:

```cmake
add_library(bounded_core STATIC)
add_library(bounded::core ALIAS bounded_core)
# An ALIAS does not survive export; EXPORT_NAME makes the installed
# target bounded::core, the name consumers already link.
set_target_properties(bounded_core PROPERTIES EXPORT_NAME core)

target_sources(bounded_core
    PRIVATE src/clamp.cpp
    PUBLIC FILE_SET HEADERS
        BASE_DIRS include
        FILES include/bounded/clamp.hpp)

target_compile_features(bounded_core PUBLIC cxx_std_20)
# Build-only dependency: the BUILD_INTERFACE wrapper keeps the warnings
# target out of the installed link interface — an exported target
# may not name a target that is not itself exported.
target_link_libraries(bounded_core PRIVATE $<BUILD_INTERFACE:bounded::warnings>)

install(TARGETS bounded_core EXPORT boundedTargets
    ARCHIVE DESTINATION ${CMAKE_INSTALL_LIBDIR}
    FILE_SET HEADERS DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})
```

`tests/CMakeLists.txt` — tests beside their target, bounded and labelled:

```cmake
add_executable(bounded_tests test_clamp.cpp)
target_link_libraries(bounded_tests PRIVATE bounded::core bounded::warnings)

add_test(NAME bounded.core.clamp_bounds COMMAND bounded_tests)
set_tests_properties(bounded.core.clamp_bounds PROPERTIES
    TIMEOUT ${BOUNDED_TEST_TIMEOUT_SECONDS}
    LABELS "unit"
    WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR})
```

`cmake/boundedConfig.cmake.in` — the whole package config:

```cmake
@PACKAGE_INIT@

include("${CMAKE_CURRENT_LIST_DIR}/boundedTargets.cmake")

check_required_components(bounded)
```

`CMakePresets.json` — schema version 6, the floor's version. Local
machine variation belongs in the uncommitted `CMakeUserPresets.json`:

```json
{
    "version": 6,
    "cmakeMinimumRequired": { "major": 3, "minor": 25, "patch": 0 },
    "configurePresets": [
        {
            "name": "base",
            "hidden": true,
            "generator": "Ninja",
            "binaryDir": "${sourceDir}/build/${presetName}"
        },
        {
            "name": "dev",
            "inherits": "base",
            "cacheVariables": { "CMAKE_BUILD_TYPE": "Debug" }
        },
        {
            "name": "release",
            "inherits": "base",
            "cacheVariables": { "CMAKE_BUILD_TYPE": "Release" }
        }
    ],
    "buildPresets": [
        { "name": "dev", "configurePreset": "dev" },
        { "name": "release", "configurePreset": "release" }
    ],
    "testPresets": [
        {
            "name": "dev",
            "configurePreset": "dev",
            "output": { "outputOnFailure": true }
        }
    ],
    "workflowPresets": [
        {
            "name": "dev",
            "steps": [
                { "type": "configure", "name": "dev" },
                { "type": "build", "name": "dev" },
                { "type": "test", "name": "dev" }
            ]
        }
    ]
}
```

A cross toolchain, `cmake/toolchains/aarch64-linux-gnu.cmake` — names the
tools and the search rules, nothing else:

```cmake
set(CMAKE_SYSTEM_NAME Linux)
set(CMAKE_SYSTEM_PROCESSOR aarch64)

set(CMAKE_C_COMPILER   aarch64-linux-gnu-gcc)
set(CMAKE_CXX_COMPILER aarch64-linux-gnu-g++)

set(CMAKE_FIND_ROOT_PATH /usr/aarch64-linux-gnu)
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_PACKAGE ONLY)
```

Validation recipe — the evidence for this reference is the recipe, run on
the floor CMake and on the current one. The consumer is the tiny
project the main guide requires; complete, it is:

```cmake
# examples/consumer/CMakeLists.txt
cmake_minimum_required(VERSION 3.25...4.4)
project(consumer LANGUAGES CXX)

find_package(bounded 1.2 REQUIRED)

add_executable(consumer main.cpp)
target_link_libraries(consumer PRIVATE bounded::core)
```

```sh
cmake --workflow --preset dev
cmake --install build/dev --prefix /tmp/bounded-stage
cmake -S examples/consumer -B build/consumer \
    -DCMAKE_PREFIX_PATH=/tmp/bounded-stage   # find_package(bounded) smoke
cmake --build build/consumer && ./build/consumer/consumer
```

---

## Suggested Repository Layout

```text
<project>/
    CMakeLists.txt                  # orchestration only
    CMakePresets.json                 # the entry points, schema v6
    CMakeUserPresets.json             # local only — never committed
    .cmake-format.yaml                # the one formatter's config
    cmake/
        CompilerWarnings.cmake        # modules: include_guard + contract header
        boundedConfig.cmake.in        # package config template
        toolchains/
            aarch64-linux-gnu.cmake   # one file per target
    include/<project>/                # public headers (file-set base dir)
    src/
        CMakeLists.txt                # the library targets and their contracts
        ...
    tests/
        CMakeLists.txt                # tests beside their targets
        ...
    examples/
        consumer/                     # the find_package smoke project
    third_party/                      # vendored deps only, each with VERSION
```

Keep generated binaries, build directories, caches, credentials, and test
scratch directories out of version control (every preset's `build/` tree is
ignored as a whole). Record tool versions in CI logs, with environment values
redacted.

---

## Arch Linux Development

Policy is in the main guide §10 (full updates, XDG, uncommitted
`CMakeUserPresets.json`, AUR review, no `sudo` package managers). Estate
specifics: cmake-language-server arrives via the AUR, neocmakelsp via
`cargo install neocmakelsp` [C6]; diver wires the LSP as `lsp/neocmake_ls`.
Commands are validation recipes, not install scripts; review repository
and dependencies before running build code.

```sh
cmake --version                      # expect >= floor; 4.4.x is current
neocmakelsp --version                # LSP (diver: lsp/neocmake_ls)
cmake-format --version               # expect the pinned cmakelang, 0.6.13
cmake-format --check CMakeLists.txt src/CMakeLists.txt cmake/*.cmake
cmake --list-presets                 # the documented entry points
cmake --workflow --preset dev        # configure + build + test, one command
ctest --test-dir build/dev -L unit   # a labelled slice of the suite
```

Choose one authoritative LSP if also experimenting with
cmake-language-server; explain genuine differences instead of running two
servers against one buffer.
