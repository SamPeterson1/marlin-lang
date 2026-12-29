# Expression primitives

Primitives are the operands that [expressions](expressions.md) are built from. All [expressions](expressions.md) are then expression primitives combined with some operators.

## Literals

The simplest type of expression primitive is a literal, which can be constant values of any form as described in [Lexical structure](lexical-structure.md#integer-literals).

For example, `42i64`, `0.5f64`, `true`, `'a'` and `"text"` are all literals.

## Variables

The name of a variable or parameter gives its current value.

For example, if `count` is a variable that holds 3, the value of `count` is 3, and the value of
`count + 1i64` is 4.

## Parentheses

Parentheses are a special type of primitive that allow you to nest expressions and treat entire nested expressions as primary values.

For example, `(1i64 + 2i64) * 3i64` is 9, while `1i64 + 2i64 * 3i64` is 7.

## Calls

A call is the name of a [function](functions.md), followed by its arguments in parentheses,
separated by commas. It must have one argument for each of the function's parameters, of the same
type. Arguments are evaluated from left to right.

The value of a call is the value the function returns, and its type is the function's return type.

For example, `putchar('a')` calls `putchar` with one argument. With a function `add` that returns
the sum of two `i64`s, `add(1i64, add(2i64, 3i64))` is 6.

## `alloc`

The `alloc` keyword is used to allocate a continguous slice of memory on the stack with a constant size. It is most commonly used to create constant-length arrays. `alloc` is followed by an element type and a size in square brackets. `alloc T[n]` reserves memory
for `n` elements of type `T`, and its value is a `T*` to the first one. The size must be a literal
of at least 1. The elements' values are undefined until they are assigned.

For example, `alloc char[3]` is a `char*` to 3 `char`s, and `alloc int*[10]` is an `int**` to 10
`int*`s.

The memory is on the stack of the current function call, and is freed when the function returns.
Using it after that is undefined.

Each `alloc` in the source reserves memory once per function call. In a loop, it gives the same
memory every time.

## Blocks

A block is any number of [statements](statements.md) between braces. It runs them in order, in a new
[scope](statements.md#scope). A block can have a value, which is given by a
[`result` statement](statements.md#result).

This block prints `a`, and its value is 3:

```
{
    putchar('a');
    result 1i64 + 2i64;
}
```

## `if`

An `if` is a condition and a block, then any number of `else if`s with their own condition and
block, and optionally an `else` with a block.

```
if n < 0i64 {
    putchar('-');
} else if n == 0i64 {
    putchar('0');
} else {
    putchar('+');
}
```

The conditions must be `bool`. They are evaluated in order until one is `true`, and the block after
it runs. If none are, the `else` block runs, if there is one. Parentheses around a condition are
optional, and the braces are required.

With a [`result`](statements.md#result) in each branch, an `if` has a value. The value of this one is the larger of `a` and
`b`:

```
if a > b {
    result a;
} else {
    result b;
}
```

The value of an `if` without an `else` is undefined when no condition is `true`.

## Loops

A loop runs its body repeatedly, until its condition is `false` or a
[`result`](statements.md#result) exits it.

### `loop`

`loop` is followed by a block. It has no condition, so it runs until a `result` exits it.

```
loop {
    if i == 3i64 {
        result! 0i64;
    };
    i = i + 1i64;
}
```

### `while`

`while` is followed by a condition and a block. The condition must be `bool`, and is evaluated
before each iteration.

```
while n > 0i64 {
    n = n / 2i64;
}
```

The value of a `while` expression is undefined if it ended because its condition was `false`
