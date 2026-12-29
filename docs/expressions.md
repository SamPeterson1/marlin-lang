# Expressions

An expression is a [primitive](expression-primitives.md), or a combination of expressions using the
operators on this page, such as `-a + 4i64 * 2i64`, `0i64 <= b and b < 10i64` or `*p = (a + b) * 2i64`.

Operands are evaluated from left to right.

## Precedence

From the tightest binding to the loosest:

| Operators | Description | Associativity |
| --- | --- | --- |
| `a[b]` | Index | Left |
| `-a` `~a` `!a` `*a` `&a` | Negation, bitwise not, logical not, dereference, address | |
| `a as T` | [Cast](#casts) | Left |
| `*` `/` `%` | Multiplication, division, remainder | Left |
| `+` `-` | Addition, subtraction | Left |
| `<<` `>>` | Shifts | Left |
| `<` `<=` `>` `>=` | Ordering | Left |
| `==` `!=` | Equality | Left |
| `&` | Bitwise and | Left |
| `^` | Bitwise exclusive or | Left |
| `\|` | Bitwise or | Left |
| `and` | Logical and | Left |
| `or` | Logical or | Left |
| `=` | Assignment | Right |

## Lvalues

An lvalue is an expression that refers to a place in memory, and not only to a value. Only an lvalue can be

- assigned to, on the left of `=`
- the operand of `&`, which takes its address
- indexed, on the left of `[`

These expressions are lvalues:

| Expression | Place |
| --- | --- |
| `x` | The variable or parameter `x` |
| `*p` | What the pointer `p` points to |
| `a[i]` | An element of `a` |
| `x = y` | The left side, after it is assigned |
| `(x)` | The same place as `x`, which must be an lvalue |
| A block, `if` or loop | The place given by the `result` that exits it (see [below](#blocks-as-lvalues)) |

Nothing else is one. In particular, literals, calls, casts and the results of all other operators are not, so `&1i64`, `f() = 2i64` and
`f()[0i64]` are errors. To index an array that a function returns, store it in a variable first.

Anywhere else, an lvalue gives the value that the place holds.

### Blocks as lvalues

A block, `if` or loop is an lvalue if every `result` that exits it is given an lvalue. It then refers to the place itself, and not to a copy of
its value.

This sets the smaller of `a` and `b` to 0:

```
if a < b {
    result a;
} else {
    result b;
} = 0i64
```

It works in the same way with `&`. This is a pointer to the larger one:

```
&if a > b {
    result a;
} else {
    result b;
}
```

If `i` starts at 0, this replaces the first 7 in the array `numbers` with 8, or changes the first element if there is no 7:

```
while i < 10i64 {
    if numbers[i] == 7i64 {
        result! numbers[i];
    };
    i = i + 1i64;
} else {
    result numbers[0i64];
} = 8i64
```

It is an error if any of the `result`s is not given an lvalue, or if there are none: `{ result 1i64; } = 2i64` and `{} = {}` are not allowed.

## Arithmetic

| Expression | Value |
| --- | --- |
| `a + b` | The sum of `a` and `b` |
| `a - b` | `b` subtracted from `a` |
| `a * b` | The product of `a` and `b` |
| `a / b` | `a` divided by `b` |
| `a % b` | The remainder of `a / b` |
| `-a` | The negation of `a` |

The operands can be any integer or float type, but `-a` does not take an unsigned one. Both must
have the same type, which is also the type of the result.

For example, `7i64 / 2i64` is 3, `7i64 % 2i64` is 1 and `7.0f64 / 2.0f64` is 3.5.

Integer arithmetic wraps around on overflow. Integer division rounds toward
zero, and dividing them by zero is undefined. The result of `%` has the sign of the left operand, so
`-7i64 % 2i64` is -1.

## Bitwise operators

| Expression | Value |
| --- | --- |
| `a & b` | The bits that are set in both `a` and `b` |
| `a \| b` | The bits that are set in `a`, `b` or both |
| `a ^ b` | The bits that are set in only one of `a` and `b` |
| `~a` | `a` with every bit flipped |

The operands can be any integer type, and those of `&`, `|` and `^` can also be `bool`. Both must
have the same type, which is also the type of the result.

For example, `6i64 & 3i64` is 2, `6i64 | 3i64` is 7, `6i64 ^ 3i64` is 5 and `~0i64` is -1.

## Shifts

| Expression | Value |
| --- | --- |
| `a << b` | The bits of `a` moved left by `b` |
| `a >> b` | The bits of `a` moved right by `b` |

The operands can be any integer type. Both must have the same type, which is also the type of the
result.

For example, `1i64 << 3i64` is 8 and `-8i64 >> 1i64` is -4.

`<<` fills with zeros. `>>` fills with zeros if the type is unsigned, and copies the sign bit if it is signed.
Shifting by a negative amount, or by at least the width of the type (such as 64 for `i64`, or 8 for `u8`), is
undefined.

## Comparisons

| Expression | `true` if |
| --- | --- |
| `a == b` | `a` and `b` are equal |
| `a != b` | `a` and `b` are not equal |
| `a < b` | `a` is less than `b` |
| `a <= b` | `a` is less than or equal to `b` |
| `a > b` | `a` is greater than `b` |
| `a >= b` | `a` is greater than or equal to `b` |

The operands can be any integer or float type, and those of `==` and `!=` can also be `bool`. Both
must have the same type. The result is a `bool`. Pointers and arrays can't be compared.
Comparisons of numbers can't be chained: `a < b < c` is an error, and has to be written `a < b and b < c`.

For example, `1i64 < 2i64` is `true` and `'a' == 'b'` is `false`.

Every comparison where an operand is NaN is `false`,
including `!=`.

## Logical operators

| Expression | `true` if |
| --- | --- |
| `a and b` | Both `a` and `b` are `true` |
| `a or b` | `a`, `b` or both are `true` |
| `!a` | `a` is `false` |

The operands must be `bool`, and so is the result.

`and` evaluates its right operand only if the left one is `true`, and `or` only if the left one is
`false`. For example, `n != 0i64 and 10i64 / n > 2i64` never divides by zero. The bitwise operators `&` and
`|` give the same results on `bool`, but always evaluate both operands.

## Address and dereference

| Expression | Value |
| --- | --- |
| `&a` | A pointer to `a` |
| `*p` | The lvalue that `p` points to |

The operand of `&` must be an [lvalue](#lvalues). If its type is `T`, the result is a `*T`. The
operand of `*` must be a pointer. If its type is `*T`, the result is an lvalue of type `T`.

For example, if `x` is an `i64` and `p` is `&x`, then `*p = 2i64` changes `x` to 2.

There is no pointer arithmetic. To refer to other elements, [index](#indexing) an array.

## Indexing

`a[i]` is the element of `a` at index `i`, as an lvalue. `a` must be an [array or slice](types.md#arrays) that is an [lvalue](#lvalues), and `i`
can have any integer type. The first element has index 0.

For example, if `a` is a `[3]i64`, `a[0i32]` is its first element and `a[2i32]` is its last. If `grid` is a `[2][3]i64`, `grid[1i32][2i32]` is
the last element of the last array.

Nothing checks that the index is in the array. Using an element that is not is undefined.

A pointer can't be indexed, so it has to be dereferenced first. Indexing binds tighter than the operators that go before their operand, so
that takes parentheses:

| Expression | Value |
| --- | --- |
| `(*p)[1i64]` | The element at index 1 of the array that `p` points to |
| `*a[1i64]` | What the pointer at index 1 of `a` points to |
| `&a[1i64]` | A pointer to the element at index 1 of `a` |

For example, `(*"abc")[1i64]` is `'b'`.

## Casts

`x as T` converts `x` to the type `T`. It is never an lvalue. These are the only casts:

- The integer types, `f32` and `f64` convert to each other.
  - Between integers, a narrower result keeps only the low bits. A wider one has the same value,
    except that a negative number becomes a large one in an unsigned type: `-1i32 as u64` is `0xffffffffffffffffu64`.
  - To `f32` or `f64`, the result is the nearest one.
  - From `f32` or `f64` to an integer, it is rounded toward zero, and if it does not fit in the integer type, the result is the nearest
    integer that does, or `0` for a NaN.
- An integer converts to any pointer type, and any pointer to an integer, which is its address. Nothing checks
  that the pointer is valid.
- A pointer to an array, `*[N]T`, converts to a pointer to a slice, `*[]T`.

Nothing converts to or from `bool`. To get a number from one, use an `if`: `if b { result 1i64; } else { result 0i64; }`.

No other pointer types convert to each other directly, but they do through an integer, such as `p as u64 as *u8`.

## Assignment

Assignment stores the value of the right side in the [lvalue](#lvalues) on the left. Both sides must
have the same type. The lvalue is evaluated first.

The value of an assignment is the value that was stored, so assignments can be chained: `a = b = 4i64`
stores 4 in both `a` and `b`.

An assignment is itself an lvalue, which refers to its left side. `(a = b) = 7i64` stores `b` in `a`, then 7 in `a`, and leaves `b` as it
was. `&(a = 1i64)` is a pointer to `a`.

There are no compound assignment operators, such as `+=`.
