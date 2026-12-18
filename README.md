# Kameleoon C++ SDK

## Getting Started

Our SDK gives you the possibility of running experiments and activating feature flags on your C++ platform. Integrating our SDK into your applications is easy, and its footprint (in terms of memory and network usage) is low.

You can refer to the [SDK reference](https://docs.kameleoon.com/developer-docs/sdks/web-sdks/cpp-sdk#reference) to check out all possible features of the SDK. Also make sure you check out our [Getting started tutorial](https://docs.kameleoon.com/developer-docs/sdks/web-sdks/cpp-sdk#getting-started) which we have prepared to walk you through the installation and implementation. Release notes live in [CHANGELOG.md](CHANGELOG.md).

## Installation

The SDK is a C++17 library over the Kameleoon SDK Core, which is written in Rust. Add the repository to your project with `FetchContent` (or `add_subdirectory` of a checkout) and link `Kameleoon::CppClient`.

```cmake
include(FetchContent)
FetchContent_Declare(kameleoon
    GIT_REPOSITORY https://github.com/Kameleoon-new/client-cpp.git
    GIT_TAG 0.8.9
)
FetchContent_MakeAvailable(kameleoon)

target_link_libraries(your_target PRIVATE Kameleoon::CppClient)
```

Requirements: CMake 3.22+ and a C++17 compiler.

### Core library

On the following platforms a prebuilt Core library is used and no Rust toolchain is needed:

- Linux (x86_64 and arm64) with glibc 2.17 or later, or with musl
- macOS 11 or later (Apple Silicon and Intel)

The library is downloaded from the [GitHub release](https://github.com/Kameleoon-new/client-cpp/releases) of the SDK version when CMake configures your project, verified against a SHA-256 checksum shipped with the SDK, and kept in the build directory.

On any other platform (Windows, a universal macOS binary) CMake compiles the Core from the sources bundled under `native/kameleoon_ffi`, which requires a Rust toolchain (`cargo` on the `PATH`, see [rustup.rs](https://rustup.rs); Rust 1.91 or newer). The first build compiles the Core and its dependencies, which takes a few minutes; later builds are incremental. Windows additionally needs [NASM](https://www.nasm.us) for the TLS library of the Core. To compile from source on a supported platform as well, pass an option to CMake:

```sh
cmake -DKAMELEOON_BUILD_FROM_SOURCE=ON ...
```

Setting the environment variable `KAMELEOON_BUILD_FROM_SOURCE=true` does the same. CMake reads it each time it configures the project, so it has to be set for every run of `cmake` which configures.

If the library can't be downloaded, CMake prints a warning and compiles the Core from source when it finds `cargo`. Without `cargo` it stops with an error. A build machine without access to `github.com` can also take the archive from a local directory: download it from the release page, put it into a directory and pass `-DKAMELEOON_PREBUILT_DIR=/path/to/that/directory`.

Either way the Core is linked statically, so nothing has to be shipped next to your binary. To link a shared Core you built yourself instead, pass `-DKAMELEOON_FFI_LIBRARY=/path/to/libkameleoon_ffi.so` (`.dylib`/`.dll`) and `-DKAMELEOON_FFI_HEADER=/path/to/sdk-core.h` generated for that library.
