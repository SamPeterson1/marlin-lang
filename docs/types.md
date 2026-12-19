# Types

A type is the name of a [basic type](#basic-types), followed by a `*` for each level of pointer. For example `int` is an integer, `int*` is a pointer to an integer, and `int**` is a pointer to a pointer to an integer.

## Basic types

| Type | Value | Size in memory |
| --- | --- | --- |
| `int` | Signed integer | 8 bytes |
| `double` | Double-precision floating point number | 8 bytes |
| `bool` | `true` and `false` | 1 byte |
| `char` | Signed integers, usually holding a character | 1 byte |
| `void` | None | 0 bytes |


`void` is only for the return type of a function that returns nothing. Variables, parameters and
allocations can't be `void`.

## Pointers

`T*` is a pointer to a `T`. Each further `*` adds a level: `char**` is a pointer to a `char*`. Every pointer is currently assumed to be 8 bytes wide, so marlin does not compile for architectures with less than 64 bits of addressable memory.
