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

Function names must be unique, and can't be those of the built-in functions [`putchar`](#putchar) and [`getchar`](#getchar). They are separate from variable names, so a variable can have the
same name as a function.

## Parameters

Parameters are variables, initialized with copies of the arguments, including whole arrays. To let a function change an array, or take one of
any length, pass a pointer to a [slice](types.md#slices):

```
fn clear(numbers: *[]i64, count: i64) -> void {
    let i64 i = 0i64;
    while i < count {
        (*numbers)[i] = 0i64;
        i = i + 1i64;
    };
}
```

If `a` is a `[3]i64`, `clear(&a as *[]i64, 3i64)` sets its elements to 0.

Parameters can be assigned to, and
their address can be taken. Two parameters of one function can't have the same name.

## Returning

The value of the body is the function's return value. The type
of the body must equal the return type:

- If the return type isn't `void`, the body must end in a [`result`](statements.md#result), like any other
  [block that has a value](statements.md#block-types).
- If the return type is `void`, the function returns when it reaches the end of the body.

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

To return early from a `void` function, use an empty block as the value:

```
fn print_digit(n: i64) -> void {
    if n > 9i64 {
        result! {};
    };
    putchar('0' + n as u8);
}
```

A function whose last statement is a loop has to give the loop's value to its own body, with `result loop` or `result while`:

```
fn next_power(n: i64) -> i64 {
    let i64 i = 1i64;
    result loop {
        if i > n {
            result! i;
        };
        i = i * 2i64;
    };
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
