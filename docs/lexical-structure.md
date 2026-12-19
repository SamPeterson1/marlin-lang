# Lexical structure

## Whitespace

Whitespace characters (spaces, tabs, newlines and carriage returns) are used to separate tokens that otherwise would be parsed as one. Otherwise, they are ignored. For example, `< <` will be parsed as two less-than operators, while `<<` will be parsed as a single left-shift operator.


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
alloc  and    bool  char  double  else  false  fn   for
if     int    let   loop  or      result  true  void  while
```

## Integer literals

An integer literal is one or more decimal digits, such as `0`, `42` or `1000000`, and has type `int`.
Leading zeros are allowed and have no effect, so `007` is the same as `7`.

An `int` ranges from −2<sup>63</sup> to 2<sup>63</sup> − 1. An integer literal outside that range is an
error.

## Floating-point literals

A floating-point literal is decimal digits with a `.` between them, such as `0.5` or `100.0`, and has
type `double`. Digits are required on both sides of the `.`, and there is no exponent notation.

## Boolean literals

`true` and `false` have type `bool`.

## Character literals

A character literal is one character between single quotes,
such as `'a'` or `'\n'`, and has type `char`.

`'` and `\` have to be escaped in a character literal (see [escape sequences](#escape-sequences)), and characters outside of ASCII are not supported.

## String literals

A string literal is any number of characters between double quotes, such as
`"Hello, world!\n"`, and has type `char*`. Strings are c-style, and the `char*` pointer points to the first character in the sequence of the null-terminated string.

`"` and `\` have to be escaped in a string literal (see [escape sequences](#escape-sequences)), and characters outside of ASCII are not supported.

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
