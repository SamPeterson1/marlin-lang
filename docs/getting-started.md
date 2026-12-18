# Getting started

## Requirements

With [Nix](https://nixos.org) and flakes enabled, this starts a shell with everything you need:

```sh
nix develop
```

Without Nix, install:

- Rust
- LLVM 18, including its `llc` command
- GCC

## Compiling a program

The compiler writes its output to a folder called `build`, which has to exist:

```sh
mkdir -p build
cargo run -- hello_world.mar
./build/output
```
