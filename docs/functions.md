# Functions

## Programs

A program is a single source file containing function definitions. Nothing else can appear at the
top level.

## Definitions

A definition is `fn`, the function's name, its parameters in parentheses, `->`, its return type, and
a [block](expression-primitives.md#blocks) that is its body. Each parameter is a name, a `:` and a type, and
parameters are separated by commas.

```
fn add(a: i64, b: i64) -> i64 {
    result a + b;
}

fn newline() -> void {
    putchar('\n');
}
```

The return type is required, including when it is `void`. A definition isn't followed by a `;`.

Function names must be unique. They are separate from variable names, so a variable can have the
same name as a function.

## Parameters

Parameters are variables, initialized with copies of the arguments. They can be assigned to, and
their address can be taken. Two parameters of one function can't have the same name.

## Returning

The value of the body is the function's return value. The type
of the body must equal the return type:

- If the return type isn't `void`, the body must contain a [`result`](statements.md#result) that
  exits it. If a call reaches the end of the body without one, the returned value is undefined.
- If the return type is `void`, the body can't contain a `result` that exits it. The function returns
  when it reaches the end of the body.

`result` exits the nearest block, so returning from inside an `if` or a loop takes `result!`, with
one `!` for each block in between:

```
fn abs(n: i64) -> i64 {
    if n < 0i64 {
        result! -n;
    };
    result n;
}
```

## `main`

A program must define `main`, where execution starts:

```
fn main() -> i32 {
    result 0i32;
}
```

The value it returns is the exit status of the process.

## `putchar`

```text
fn putchar(c: u8) -> void
```

`putchar` writes one byte to standard output. It is a built-in function.

## `getchar`

```text
fn getchar() -> i32
```

`getchar` reads one byte from standard input, waiting for it if necessary. It yields
the byte as a number from `0` to `255`, or `-1` at the end of the input. A terminal only sends a line once
Enter is pressed. It is a built-in function, but it is not available when compiling for VisionVX.
