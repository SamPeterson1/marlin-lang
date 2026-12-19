# Statements

A statement is a declaration, a `result` or an expression, followed by a `;`.

```
let int x = 1;
x = x + 1;
putchar('a');
```

The `;` is required even after `if`, loops and blocks, because they are expressions:

```
if 1 < 2 {
    putchar('a');
};
```

There is no empty statement.

## Declarations

A declaration creates a variable in the current scope. It is `let`, a type and a name, optionally
followed by `=` and an initializer.

```
let int count = 0;
let char* name = "marlin";
let double total;
```

The initializer must have the declared type. Without one, the variable's value is undefined until it
is assigned.

### Scope

A variable is visible from the end of its declaration to the end of the block that contains it.
Function parameters are visible in the whole body.

Two variables in the same scope can't have the same name. A variable in an inner block can have the
same name as one outside it, and hides it until the inner block ends. The function body is an inner
block of the parameters' scope, so its variables can hide parameters.

The initializer is evaluated before the new variable is visible, so it can use the variable that is
about to be hidden. Here the inner `x` is 4:

```
let int x = 3;
{
    let int x = x + 1;
};
```

A variable declared in the header of a [`for`](expression-primitives.md#for) is visible in the header and the
body.

## `result`

`result` is followed by any number of `!`s and an expression. It evaluates the expression, exits a
[block](expression-primitives.md#blocks) immediately, and makes its value the block's value.

Without a `!`, it exits the nearest enclosing block. Each `!` exits one block further out. These
count as blocks:

- a block on its own
- the body of any branch of an `if`
- the body of a loop, which exits the loop
- the body of a function, which returns from the function

More generally, any place in marlin where code is surrounded by braces is considered a block and can be exited by a `result` statement.

`result` can't exit further than the function body. The `!`s must directly follow `result`, without
a space: `result !a` is `result` with the expression `!a`.

Here, `result!` exits the loop from inside an `if`. If `i` starts at 0, the value of the loop is 5:

```
loop {
    if i * i > 20 {
        result! i;
    };
    i = i + 1;
}
```

### Block types

Every `result` that exits the same block must have the same type, which is the type of the block.
All branches of an `if` count as one block. If no `result` exits a block, its type is `void`.

The expression must have a value, so it can't be `void`.

If a block that isn't `void` ends without a `result`, its value is undefined.

## Expression statements

An expression followed by a `;` is evaluated, and its value is discarded.

```
putchar('a');
```
