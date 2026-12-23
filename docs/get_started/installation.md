# Installation

## Dependencies

You will need to install the G++ compiler for your platform. You can find more information
at [https://gcc.gnu.org/install/](https://gcc.gnu.org/install/)

Additionally, if you want to do cross-compilation (compile for a different architecture), you will need the appropriate
g++ cross-compiler. Here are the supported cross-compilers:

| Architecture     | System | required packages                               |
|------------------|--------|-------------------------------------------------|
| ARM (64 bits)    | Linux  | `aarch64-linux-gnu-gcc`                         |
| ARM (32 bits)    | Linux  | `arm-linux-gnueabihf-gcc`                       |
| x86 (32 bits)    | Linux  | `gcc-multilib`, `lib32-gcc-libc`, `lib32-glibc` |
| RISC-V (64 bits) | Linux  | `riscv64-elf-gcc`                               |

> ⚠️ **Notes on cross-compilation**
>
> As of right now, you can only compile from and to linux systems, although cross-compilation is planned for the future.

## Install sp

In both cases, you will need to install rust and cargo. You can find more information
at [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)

To check if you have rust and cargo installed, you can run the following command:

```bash
rustc --version
cargo --version
```

### Installing through cargo (recommended)

To install spbuild from cargo, run the following command:

```bash
cargo install spbuild
```

### Building from source

You can build sp from source simply by running:

```bash
git clone https://github.com/bluelightsoftworks/spbuild.git
cd spbuild
cargo install --path .
```

And if not done already, you will need to add the cargo bin directory to your PATH. You can do this by adding the
following line to your shell configuration file (e.g., `~/.bashrc`, `~/.zshrc`):

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

## Post-installation

`sp` should now be installed. To check if it is installed correctly, run:

```bash
sp version
```

Next, check out the [Using sp](using_sp.md) guide to learn how to use spbuild.
