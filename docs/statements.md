# Statements

A statement is a declaration, a `result` or an expression, followed by a `;`.

```
let i64 x = 1i64;
x = x + 1i64;
putchar('a');
```

The `;` is required even after `if`, loops and blocks, because they are expressions:

```
if 1i64 < 2i64 {
    putchar('a');
};
```

A `;` on its own is an empty statement, which does nothing.

## Declarations

A declaration creates a variable in the current scope. It is `let`, a type and a name, optionally
followed by `=` and an initializer.

```
let i64 count = 0i64;
let *[]u8 name = "marlin" as *[]u8;
let f64 total;
let [10]i32 numbers;
```

The initializer must have the declared type. Without one, the variable's value is undefined until it
is assigned. There are no array literals, so the elements of an array are assigned one at a time.

### Scope

A variable is visible from the end of its declaration to the end of the block that contains it.
Function parameters are visible in the whole body.

Two variables in the same scope can't have the same name. A variable in an inner block can have the
same name as one outside it, and hides it until the inner block ends. The function body is an inner
block of the parameters' scope, so its variables can hide parameters.

The initializer is evaluated before the new variable is visible, so it can use the variable that is
about to be hidden. Here the inner `x` is 4:

```
let i64 x = 3i64;
{
    let i64 x = x + 1i64;
};
```

A block is an expression, so it can also compute an initializer while keeping its own variables out of the outer scope:

```
let i64 area = {
    let i64 width = 3i64;
    let i64 height = 4i64;
    result width * height;
};
```

## `result`

`result` is followed by any number of `!`s and an expression. It evaluates the expression, exits a
[block](expression-primitives.md#blocks) immediately, and makes its value the block's value.

Without a `!`, it exits the nearest enclosing block. Each `!` exits one block further out. These
count as blocks:

- a block on its own
- the body of any branch of an `if`
- the body of a loop, which exits the loop
- the body of a function, which returns from the function

So every pair of braces around statements counts as one block, including those of an `if` that is only there for its condition.

`result` can't exit further than the function body. The `!`s must directly follow `result`, without
a space: `result !a` is `result` with the expression `!a`.

Here, `result!` exits the loop from inside an `if`. If `i` starts at 0, the value of the loop is 5:

```
loop {
    if i * i > 20i64 {
        result! i;
    };
    i = i + 1i64;
}
```

A `result` has to be the last statement of its block. Not even an empty statement can come after it.

### Block types

Every `result` that exits the same block must have the same type, which is the type of the block. If no `result` exits a block, its type is
`void`.

A `result!` belongs to the outer block that it exits, and not to the one that it is in. Here the `if` is `void`, and the
outer block is an `i64`:

```
{
    if n < 0i64 {
        result! 0i64;
    };
    result n;
}
```

These rules make sure that anything with a value always gets one:

- A block that is not `void` must have a `result` as its last statement. The body of a loop does not, because it
  runs again when it reaches its end.
- All blocks of an `if` must have the same type, and so must the body and the `else` block of a `while`.
- An `if` or `while` that is not `void` must have an `else`. A `loop` never does.

The compiler only looks at the last statement itself, and not at what is inside of it. This is an error, even though one of the two `result!`s always
exits the outer block:

```text
{
    if a > b {
        result! a;
    } else {
        result! b;
    };
}
```

Give the value of the `if` to the block instead:

```
{
    result if a > b {
        result a;
    } else {
        result b;
    };
}
```

### Void results

The expression of a `result` can be `void`, such as a call to a function that returns nothing or an empty block, `{}`. That is how to exit a block that has no
value, for example to [exit a loop early](expression-primitives.md#exiting-a-loop-early).

## Expression statements

An expression followed by a `;` is evaluated, and its value is discarded.

```
putchar('a');
```
