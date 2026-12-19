# Expression primitives

Primitives are the operands that [expressions](expressions.md) are built from. All [expressions](expressions.md) are then expression primitives combined with some operators.

## Literals

The simplest type of expression primitive is a literal, which can be constant values of any form as described in [Lexical structure](lexical-structure.md#integer-literals).

For example, `42`, `0.5`, `true`, `'a'` and `"text"` are all literals.

## Variables

The name of a variable or parameter gives its current value.

For example, if `count` is a variable that holds 3, the value of `count` is 3, and the value of
`count + 1` is 4.

## Parentheses

Parentheses are a special type of primitive that allow you to nest expressions and treat entire nested expressions as primary values.

For example, `(1 + 2) * 3` is 9, while `1 + 2 * 3` is 7.

## Calls

A call is the name of a [function](functions.md), followed by its arguments in parentheses,
separated by commas. It must have one argument for each of the function's parameters, of the same
type. Arguments are evaluated from left to right.

The value of a call is the value the function returns, and its type is the function's return type.

For example, `putchar('a')` calls `putchar` with one argument. With a function `add` that returns
the sum of two `int`s, `add(1, add(2, 3))` is 6.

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
    result 1 + 2;
}
```

## `if`

An `if` is a condition and a block, then any number of `else if`s with their own condition and
block, and optionally an `else` with a block.

```
if n < 0 {
    putchar('-');
} else if n == 0 {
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
    if i == 3 {
        result! 0;
    };
    i = i + 1;
}
```

### `while`

`while` is followed by a condition and a block. The condition must be `bool`, and is evaluated
before each iteration.

```
while n > 0 {
    n = n / 2;
}
```

The value of a `while` expression is undefined if it ended because its condition was `false`

### `for`

`for` is followed by three parts in parentheses, separated by `;`s, and a block. The parts are:

1. The initializer, a statement that runs once before the
   loop.
2. The condition, which must be an expression of type `bool` and is evaluated before each iteration. Without one, the loop
   runs until a `result` exits it.
3. The increment, an expression evaluated after each iteration.

Any of them can be left out, but the `;`s are still required.

```
for (i = 1; i <= 10; i = i + 1) {
    sum = sum + i;
}
```

```
for (; sum > 10;) {
    sum = sum / 2;
}
```

The value of a `for` expression is undefined if it ended because its condition was `false`
