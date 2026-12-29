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

Some expressions refer to a place in memory, which are classified as lvalues. An lvalue can be obtained by:

- naming a variable or function parameter
- dereferencing a pointer value `*p`
- indexing an array `a[b]` (note: on the backend this is the same as dereferencing *(a + b))

Only lvalues can be assigned to or have their address taken with the `&` operator.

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
have the same type, which is also the type of the result. `+` can also be used for [pointer arithmetic](#pointer-arithmetic).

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
must have the same type. The result is a `bool`. Pointers can't be compared.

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

The operand of `&` must be an [lvalue](#lvalues). If its type is `T`, the result is a `T*`. The
operand of `*` must be a pointer. If its type is `T*`, the result is a `T`.

For example, if `x` is an `i64` and `p` is `&x`, then `*p = 2i64` changes `x` to 2.

## Pointer arithmetic

`p + n` is the pointer `p` moved forward by `n` elements. If `p` is a `T*`, `n` must be an `i64`,
and the result is a `T*`.

For example, if `p` points to the first of three `i64`s, `p + 2` points to the last one.

The pointer must be on the left of the `+`. There is no pointer subtraction, but `n` can be
negative.

## Indexing

`p[n]` is the lvalue that is `n` elements after the one `p` points to. It is the same as `*(p + n)`,
so `p` must be a pointer and `n` must be an `i64`.

For example, if `p` points to the first of three `i64`s, `p[0i64]` is the first one and `p[2i64]` is the
last.

Indexing binds tighter than the operators that go before their operand, so `*p[1i64]` is `*(p[1i64])` and
`&p[1i64]` is `&(p[1i64])`.

## Casts

`x as T` converts `x` to the type `T`. It is never an lvalue. These are the only casts:

- The integer types, `f32` and `f64` convert to each other.
  - Between integers, a narrower result keeps only the low bits. A wider one has the same value,
    except that a negative number becomes a large one in an unsigned type: `-1i64 as u32` is `0xffffffff`.
  - To `f32` or `f64`, the result is the nearest one.
  - From `f32` or `f64` to an integer, it is rounded toward zero, and if it does not fit in the integer type, the result is the nearest
    integer that does, or `0` for a NaN.
- An integer converts to any pointer type, and any pointer to an integer, which is its address. Nothing checks
  that the pointer is valid.
- A pointer to an array, `*[N]T`, converts to a pointer to a slice, `*[]T`.

## Assignment

Assignment stores the value of the right side in the [lvalue](#lvalues) on the left. Both sides must
have the same type. The lvalue is evaluated first.

The value of an assignment is the value that was stored, so assignments can be chained: `a = b = 4i64`
stores 4 in both `a` and `b`.

There are no compound assignment operators, such as `+=`.
