# Marlin

[![CI](https://github.com/SamPeterson1/marlin-lang/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SamPeterson1/marlin-lang/actions/workflows/ci.yml)

Marlin is a small compiled language. Its compiler, `marlinc`, is written in Rust and uses LLVM to
produce native executables.

**[Read the documentation](https://sampeterson1.github.io/marlin-lang/)**

## Quick start

Install Nix with the [Determinate Nix installer](https://github.com/DeterminateSystems/nix-installer):

```sh
curl -fsSL https://install.determinate.systems/nix | sh -s -- install
```

Then, in a new terminal, run these from the root directory of the repository to build the compiler and
run a program:

```sh
nix develop
mkdir -p build
cargo run -p marlinc -- hello_world.mar
./build/output
```

## License

[GNU General Public License v3.0](LICENSE)
