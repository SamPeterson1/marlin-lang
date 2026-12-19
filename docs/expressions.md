# Expressions

An expression is a [primitive](expression-primitives.md), or a combination of expressions using the
operators on this page, such as `-a + 4 * 2`, `0 <= b and b < 10` or `*p = (a + b) * 2`.

Operands are evaluated from left to right.

## Precedence

From the tightest binding to the loosest:

| Operators | Description | Associativity |
| --- | --- | --- |
| `a[b]` | Index | Left |
| `-a` `~a` `!a` `*a` `&a` | Negation, bitwise not, logical not, dereference, address | |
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

The operands can be `int`, `char` or `double`. Both must have the same type, which is also the type
of the result. `+` can also be used for [pointer arithmetic](#pointer-arithmetic).

For example, `7 / 2` is 3, `7 % 2` is 1 and `7.0 / 2.0` is 3.5.

`int` and `char` arithmetic is signed, and wraps around on overflow. Their division rounds toward
zero, and dividing them by zero is undefined. The result of `%` has the sign of the left operand, so
`-7 % 2` is -1.

## Bitwise operators

| Expression | Value |
| --- | --- |
| `a & b` | The bits that are set in both `a` and `b` |
| `a \| b` | The bits that are set in `a`, `b` or both |
| `a ^ b` | The bits that are set in only one of `a` and `b` |
| `~a` | `a` with every bit flipped |

The operands can be `int` or `char`, and those of `&`, `|` and `^` can also be `bool`. Both must
have the same type, which is also the type of the result.

For example, `6 & 3` is 2, `6 | 3` is 7, `6 ^ 3` is 5 and `~0` is -1.

## Shifts

| Expression | Value |
| --- | --- |
| `a << b` | The bits of `a` moved left by `b` |
| `a >> b` | The bits of `a` moved right by `b` |

The operands can be `int` or `char`. Both must have the same type, which is also the type of the
result.

For example, `1 << 3` is 8 and `-8 >> 1` is -4.

`<<` fills with zeros, and `>>` copies the sign bit. Shifting by a negative amount, or by at least
the width of the type (64 for `int`, 8 for `char`), is undefined.

## Comparisons

| Expression | `true` if |
| --- | --- |
| `a == b` | `a` and `b` are equal |
| `a != b` | `a` and `b` are not equal |
| `a < b` | `a` is less than `b` |
| `a <= b` | `a` is less than or equal to `b` |
| `a > b` | `a` is greater than `b` |
| `a >= b` | `a` is greater than or equal to `b` |

The operands can be `int`, `char` or `double`, and those of `==` and `!=` can also be `bool`. Both
must have the same type. The result is a `bool`. Pointers can't be compared.

For example, `1 < 2` is `true` and `'a' == 'b'` is `false`.

`char` is compared as a signed number. Every comparison where an operand is NaN is `false`,
including `!=`.

## Logical operators

| Expression | `true` if |
| --- | --- |
| `a and b` | Both `a` and `b` are `true` |
| `a or b` | `a`, `b` or both are `true` |
| `!a` | `a` is `false` |

The operands must be `bool`, and so is the result.

`and` evaluates its right operand only if the left one is `true`, and `or` only if the left one is
`false`. For example, `n != 0 and 10 / n > 2` never divides by zero. The bitwise operators `&` and
`|` give the same results on `bool`, but always evaluate both operands.

## Address and dereference

| Expression | Value |
| --- | --- |
| `&a` | A pointer to `a` |
| `*p` | The lvalue that `p` points to |

The operand of `&` must be an [lvalue](#lvalues). If its type is `T`, the result is a `T*`. The
operand of `*` must be a pointer. If its type is `T*`, the result is a `T`.

For example, if `x` is an `int` and `p` is `&x`, then `*p = 2` changes `x` to 2.

## Pointer arithmetic

`p + n` is the pointer `p` moved forward by `n` elements. If `p` is a `T*`, `n` must be an `int`,
and the result is a `T*`.

For example, if `p` points to the first of three `int`s, `p + 2` points to the last one.

The pointer must be on the left of the `+`. There is no pointer subtraction, but `n` can be
negative.

## Indexing

`p[n]` is the lvalue that is `n` elements after the one `p` points to. It is the same as `*(p + n)`,
so `p` must be a pointer and `n` must be an `int`.

For example, if `p` points to the first of three `int`s, `p[0]` is the first one and `p[2]` is the
last.

Indexing binds tighter than the operators that go before their operand, so `*p[1]` is `*(p[1])` and
`&p[1]` is `&(p[1])`.

## Assignment

Assignment stores the value of the right side in the [lvalue](#lvalues) on the left. Both sides must
have the same type. The lvalue is evaluated first.

The value of an assignment is the value that was stored, so assignments can be chained: `a = b = 4`
stores 4 in both `a` and `b`.

There are no compound assignment operators, such as `+=`.
