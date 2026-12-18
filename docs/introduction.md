# Marlin

Marlin is a small compiled language. Its compiler, `marlinc`, is written in Rust and uses LLVM to
produce native executables.

```
fn add(a: int, b: int) -> int {
    result a + b;
}

fn main() -> int {
    if (add(1, 3) == 4) {
        putchar('Y');
    } else {
        putchar('N');
    };
    putchar('\n');

    result 0;
}
```

To build the compiler and run this program, see [Getting started](getting-started.md).
