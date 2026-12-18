# Marlin

[![CI](https://github.com/SamPeterson1/marlin-lang/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SamPeterson1/marlin-lang/actions/workflows/ci.yml)

Marlin is a small compiled language. Its compiler, `marlinc`, is written in Rust and uses LLVM to
produce native executables.

```
fn main() -> int {
    putchar('H');
    putchar('i');
    putchar('\n');
    result 0;
}
```

**[Read the documentation](https://sampeterson1.github.io/marlin-lang/)**

## Quick start

With [Nix](https://nixos.org) and flakes enabled:

```sh
nix develop
mkdir -p build
cargo run -- hello_world.mar
./build/output
```

[Getting started](https://sampeterson1.github.io/marlin-lang/getting-started.html) covers setting up
without Nix.

## Development

- `cargo test` runs the tests.
- `./fmt` formats the code. CI checks this.
- The documentation is in [`docs/`](docs), and is published when `main` is updated.

## License

[GNU General Public License v3.0](LICENSE)
