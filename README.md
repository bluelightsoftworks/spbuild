![Logo](assets/logo.png)

# Single Player Build System (spbuild/sp)

> The c/c++ build system for singleplayer devs

Configure and build c++ projects fast and easily. To get started, simply run:

```bash
sp <command>
```

With commands:

- `build`: Builds the current directory if it is an spbuild project
- `init`: Initializes the current directory as an spbuild project
- `version`: Show version information and exit
  You can specify other parameters and arguments. Learn about them using --help

## Documentation

For more information about spbuild's usage or inner workings,
visit [https://spbuild.pages.dev](https://spbuild.pages.dev)

## Compilation requirements

### Linux

The default compiler for Linux is GCC so you will need to install cross-compilers if you want to compile for other
platforms.

If you also want to target different architectures, you will need to install the appropriate cross-compilers.

- For ARM targets, install `aarch64-linux-gnu-gcc` (on Arch, `sudo yay -S aarch64-linux-gnu-gcc`)
- For 32-bit targets, install `gcc-multilib` and `gcc-libc` (on Arch, `sudo pacman -S lib32-gcc-libc lib32-glibc`)
- For RISC-V targets, install `riscv64-elf-gcc` (on Arch, `sudo yay -S riscv64-elf-gcc`)

### Other systems

While multiplatform compilation is planned in the future it is not implemented yet. You can only compile from Linux
systems as of right now

## Naming

- Project : A single target for the compiler (executable, library, etc.)
    - Project's output directory : The directory where the compiled files of a single project are stored
    - Project source : The directory where the project's source code is located, usually next to `sp.yaml`
- Solution : A collection of projects
    - Solution root : The directory where `sp.yaml` is located
- Dependency : A project that another project depends on to compile
    - Local dependency : A dependency that is part of the same solution
    - External dependency : A dependency that is not part of the same solution (can be from the package manager)
- Additional `x`: Anything that is not part of the project dependencies but is still needed to compile the project
- (ex: additional include directories, additional static libraries, etc.)

### Project configuration file options

The default configuration filename is `sp.yaml`. A complete field reference is available in the
[configuration reference](https://spbuild.pages.dev/usage/config_ref/).

## Scripts

### cpdll.py

**Usage**:
Automatically detects and copies required DLLs from your mingw bin folder

```shell
python <path_to_cpdll.py> <path_to_exe>
```

*Note: automatically called during \*nix → Windows compilation*
