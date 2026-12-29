# Types

A type is the name of a [basic type](#basic-types), after any number of prefixes. Each prefix applies to the whole type after it. For example `i32` is an integer, `*i32` is a pointer to an integer, and `[3]*i32` is an array of 3 pointers to integers.

| Prefix | Type |
| --- | --- |
| `*T` | [Pointer](#pointers) to a `T` |
| `[N]T` | Array of `N` `T`s |
| `[]T` | Slice: an array of `T`s whose length is not known, which can only be used behind a pointer |

## Basic types

| Type | Value | Size in memory |
| --- | --- | --- |
| `i8` | Signed integer, from −128 to 127 | 1 byte |
| `u8` | Unsigned integer, from 0 to 255, or a character | 1 byte |
| `i32` | Signed integer, from −2<sup>31</sup> to 2<sup>31</sup> − 1 | 4 bytes |
| `u32` | Unsigned integer, from 0 to 2<sup>32</sup> − 1 | 4 bytes |
| `i64` | Signed integer, from −2<sup>63</sup> to 2<sup>63</sup> − 1 | 8 bytes |
| `u64` | Unsigned integer, from 0 to 2<sup>64</sup> − 1 | 8 bytes |
| `f32` | Single-precision floating point number | 4 bytes |
| `f64` | Double-precision floating point number | 8 bytes |
| `bool` | `true` and `false` | 1 byte |
| `void` | None | 0 bytes |

No type converts to another without a [cast](expressions.md#casts).

`void` is the type of an expression that has no value to give, such as a call to a function that returns nothing.

## Pointers

`*T` is a pointer to a `T`. Each further `*` adds a level: `**u8` is a pointer to a `*u8`. A pointer is as wide as the addresses of the machine that the program is compiled for.

A pointer to a variable must not be used after the function call that the variable belongs to returns.

## Arrays

`[N]T` is `N` elements of type `T`, one after another. `N` is an integer without a type, as in `[3]i32`, and is part of the
type, so `[3]i32` and `[4]i32` are different types. `[2][3]i32` is an array of 2 arrays of 3 `i32`s.

An array is a value like any other: assigning it, passing it to a function or returning it copies all of its elements.

## Slices

`[]T` is an array whose length is not part of its type, which lets one function take arrays of any length. It can only be
used behind a pointer, as `*[]T`, which comes from a [cast](expressions.md#casts) of a pointer to an array. The length is
not stored anywhere, so a program has to keep track of it itself.
