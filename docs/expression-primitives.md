# Expression primitives

Primitives are the operands that [expressions](expressions.md) are built from. All [expressions](expressions.md) are then expression primitives combined with some operators.

## Literals

The simplest type of expression primitive is a literal, which is a constant value of any form described in [Lexical structure](lexical-structure.md#integer-literals).

For example, `42i64`, `0.5f64`, `true`, `'a'` and `"text"` are all literals.

## Variables

The name of a variable or parameter gives its current value. It is also an [lvalue](expressions.md#lvalues), so it can be
assigned to.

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

A function can be called before its definition in the file, and can call itself.

For example, `putchar('a')` calls `putchar` with one argument. With a function `add` that returns
the sum of two `i64`s, `add(1i64, add(2i64, 3i64))` is 6.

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

A block without a `result` has type `void`. One that has a value must end in a `result`, so that it can't reach its end
without a value. See [block types](statements.md#block-types) for the exact rules.

Blocks, `if`s and loops are all expressions, so they can go [anywhere that an expression can](#using-blocks-as-expressions).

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

All branches must have the same type. An `if` that has a value must also have an `else`.

## Loops

A loop runs its body repeatedly, until its condition is `false` or a
[`result`](statements.md#result) exits it.

### `loop`

`loop` is followed by a block. It has no condition, so it runs until a `result` exits it. The value of this one is the
first power of 2 that is larger than `n`, if `i` starts at 1:

```
loop {
    if i > n {
        result! i;
    };
    i = i * 2i64;
}
```

The `result` has a `!` because it exits two blocks: the `if` and the loop.

### `while`

`while` is followed by a condition and a block, and optionally an `else` with another block. The condition must be `bool`,
and is evaluated before each iteration.

```
while n > 0i64 {
    n = n / 2i64;
}
```

The `else` block runs once, when the condition is `false`. It does not run if a `result` exits the loop. That makes it the place to
give the value for when the loop finishes without finding one. If `i` starts at 0, the value of this loop is the index of the
first 7 in the array `numbers`, or -1 if there isn't one in its first 10 elements:

```
while i < 10i64 {
    if numbers[i] == 7i64 {
        result! i;
    };
    i = i + 1i64;
} else {
    result -1i64;
}
```

The body and the `else` block must have the same type. A `while` that has a value must also have an `else`.

### Exiting a loop early

There is no `break` or `continue`. `result` exits a loop, and it always takes an expression, so a loop without a value is
exited with an empty block, `{}`, whose type is `void`:

```
while n > 0i64 {
    if n == 5i64 {
        result! {};
    };
    n = n - 1i64;
}
```

To skip the rest of one iteration, put it in a block of its own and exit that block. This prints every digit from 1 to 9 except
5, if `n` starts at 0:

```
while n < 9i64 {
    n = n + 1i64;
    {
        if n == 5i64 {
            result! {};
        };
        putchar('0' + n as u8);
    };
}
```

## Using blocks as expressions

A block, `if` or loop can be used as an operand, an argument, a condition, the right side of an assignment or the expression of a `result`.

An `if` as an argument, which prints `y` or `n`:

```
putchar(if done {
    result 'y';
} else {
    result 'n';
})
```

A block as a condition. This runs its statements before each check, so the loop always reads a character before testing it, and
prints its input:

```
while {
    c = getchar();
    result c != -1i32;
} {
    putchar(c as u8);
}
```

The condition of a loop is outside of the loop, so a `result!` in a block there exits the block around the loop, and not the loop
itself.

A block, `if` or loop can also be [assigned to](expressions.md#blocks-as-lvalues), if what it yields is an lvalue.
