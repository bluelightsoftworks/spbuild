# Welcome to spbuild

## About sp

SinglePlayer Build System, spbuild or simply sp, is a simple build system for c++ designed to be easy to setup, use, and
understand. It is primarily intended for new developers, small teams, hobbyists, or anyone who wouldn't want to spend
hours writing a makefile or a CMake config.

spbuild is written in rust and will support in its final version:

- **Cross-compilation** for and from Windows, linux and macos
- **Test suites** and auto testing on build
- **Incremental** builds
- **Parallel** builds
- A **package manager** for packages available on [Conan](https://conan.io/)

## Getting Started

If you want to learn more about how spbuild works, check out the "How it works" section of this website.

If only want to use sp, check out the **[Getting Started Guide](get_started/get_started.md)**

## Road to 1.0

- 0.2: Simple GCC. Set the groundwork
    - 0.2.1: Fix strange documentation, add a bit more error handling
- 0.3: Cross compilation support, target architectures, target platforms
    - 0.3.1: Bugfixes
    - 0.3.2: **Better dependencies (.dll, .so, .dylib, .lib handling) ← Latest**
- 0.4: CLI Rework (`sp build`, `sp init`...), external dependencies, documentation
- 0.5: Package manager
- 0.6: Incremental and parallel build support
- 0.7: Testing, bug fixing...
- 1.0: Final polish and Release!

> Note: while Windows and macOS support were planned, due to personal reasons, I am not able to implement them right now

## Legal notices

This project uses the following third-party libraries:

- [clap](https://github.com/clap-rs/clap)
- [serde](https://github.com/serde-rs/serde)
- [colored](https://github.com/marwes/colored)
- [strum](https://github.com/Peternator7/strum)
- [pkg-config](https://github.com/rust-lang/pkg-config-rs)
