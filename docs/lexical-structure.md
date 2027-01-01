# Lexical structure

## Whitespace

Whitespace characters (spaces, tabs, newlines and carriage returns) are used to separate tokens that otherwise would be parsed as one. Otherwise, they are ignored. For example, `< <` will be parsed as two less-than operators, while `<<` will be parsed as a single left-shift operator.

There is no syntax for comments.

## Identifiers

Identifiers are names of functions and variables. A valid identifier is a letter or underscore, followed by any number of letters, digits and underscores.
Letters are `a`–`z` and `A`–`Z`. Identifiers are case-sensitive, and can't be [keywords](#keywords).

Below are some examples of valid and invalid identifiers.

| Valid | Invalid |
| --- | --- |
| `count` | `2nd` |
| `maxValue` | `max-value` |
| `row_2` | `my var` |
| `_temp` | `café` |
| `While` | `while` |

## Keywords

The following keywords are reserved and cannot be used as identifiers.

```text
and    as      bool  else  f32  f64   false     fn    i8
i32    i64     if    let   loop  or   result    true  u8
u32    u64     void  while
```

## Integer literals

An integer literal is a number, such as `42`. It can end in the [type](types.md#basic-types) that it has, with nothing between them, such as `42i64`.

The number is one of:

- one or more decimal digits, such as `0`, `42` or `1000000`
- `0x` and one or more hexadecimal digits, such as `0x58020400` or `0xFF`
- `0b` and one or more binary digits, such as `0b1101`

The type is `i8`, `u8`, `i32`, `u32`, `i64` or `u64`, and is `i32` if it is left out: `0xFFu8` is a `u8`, and `0xFF` is an `i32`.
The size in an array type can't have one, as in `[3]i32`.

Leading zeros are allowed and have no effect, so `007` is the same as `7`. A literal that does not fit in its type
is an error.

## Floating-point literals

A floating-point literal is decimal digits with a `.` between them, such as `0.5`. It can end in its type, `f32` or `f64`,
such as `100.0f64`, and is an `f32` if it doesn't. Digits are required on both sides of the `.`. There is no exponent notation. The value is
the nearest one that the type has, and it is an error if the number is too large for its type.

## Boolean literals

`true` and `false` have type `bool`.

## Character literals

A character literal is one character between single quotes,
such as `'a'` or `'\n'`. It is another way to write the character's code as a `u8`, so `'a'` is the same as `97u8`.

`'` and `\` have to be escaped in a character literal (see [escape sequences](#escape-sequences)), and characters outside of ASCII are not supported.

## String literals

A string literal is any number of characters between double quotes, such as
`"Hello, world!\n"`, and has type `*[N]u8`: a pointer to an array of its characters and a terminating `\0`, which `N` counts too. `"abc"` is a `*[4]u8`. The array can be read but not changed: assigning to it is undefined.

`"` and `\` have to be escaped in a string literal (see [escape sequences](#escape-sequences)), and characters outside of ASCII are not supported. A string literal has to end on the line it starts on; use `\n` for a newline.

## Escape sequences

| Sequence | Character |
| --- | --- |
| `\n` | Newline |
| `\t` | Tab |
| `\r` | Carriage return |
| `\0` | Null |
| `\\` | Backslash |
| `\'` | Single quote |
| `\"` | Double quote |
