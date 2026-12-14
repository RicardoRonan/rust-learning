# 02. Types and values

Best long explanation: The Book, chapter 3. Comprehensive Rust, day 1, "Types and Values".

Runnable notes: `resources/snippets/02_types.rs`.

## Model

A binding has a name. `mut` is a property of the binding, so the same value can be changed through that name. Shadowing creates a new binding, and the new binding can have a new type.

```rust
let x = 1;
let mut y = 2;
y += 1;
let x = x.to_string(); // new binding, String
```

`const` is an inlined value, computed at compile time, with an explicit type. `static` is one location in the binary. A `static` of a type that is safe to share must be `Sync` (lesson 15). Reach for `const` until you need the address.

Integer literals default to `i32`. Float literals default to `f64`. Index collections with `usize`.

| Type | Use |
| --- | --- |
| `i8` `i16` `i32` `i64` `i128` `isize` | Signed |
| `u8` `u16` `u32` `u64` `u128` `usize` | Unsigned. `u8` is a byte |
| `f32` `f64` | IEEE floats. `NaN != NaN`. A poor `HashMap` key |
| `bool` | `true` or `false`. A separate type from integers |
| `char` | One Unicode scalar value. Four bytes. A string is UTF-8 bytes, so a `char` is wider than one byte of a `String` |
| `()` | Unit. The value of a function with no return type |

Compound types:

```rust
let point: (i32, i32) = (1, 2);
let (x, _) = point;
let rgb: [u8; 3] = [255, 0, 0];
let zeros = [0u8; 16];
let row: &[u8] = &rgb[0..2];
```

`[T; N]` is an array. `N` is part of the type. `[T]` is a slice, unsized, so you hold `&[T]` or `&mut [T]`.

A block is an expression. The last line without a semicolon is the value. A semicolon yields `()`.

## Casts

`as` will truncate:

```rust
let n = 300u16 as u8; // 44
```

Prefer `TryFrom` when the value might not fit. Lesson 10.

```rust
let n = u8::try_from(300u16); // Err
```

Integer overflow panics in debug builds and wraps in release builds. That difference hides bugs. When wrapping is the operation you want, write `wrapping_add`. When saturating is the operation, write `saturating_add`.

## Copy, preview

Types that are a plain bit pattern implement `Copy`: the integers, the floats, `bool`, `char`, `()`, and tuples and arrays of those, and shared references `&T`. Assignment duplicates them.

`String`, `Vec<T>`, and `Box<T>` own a heap buffer. They are moved, not copied. Lesson 04.

## Write these down

- `mut` changes a binding. Shadowing replaces a binding.
- `usize` for lengths and indexes. `i32` is only the default.
- `char` is a scalar. `String` is UTF-8. `len` on a string counts bytes.
- `as` truncates. `try_from` reports the failure.

## Trap

`f64` equality. `NaN` compares unequal to itself, so `PartialEq` on floats will surprise a `sort` or a map key. Keep floats out of `HashMap` keys.

## Drill

In a scratch file, make these compile and print, then run the snippet file:

- A shadow that turns an `i32` into a `String`.
- `u8::try_from` on 200 and on 300.
- An array `[i32; 4]`, a slice of the middle two, and the slice's length.

```bash
resources/check-snippets.sh
```

## Sources

- https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html
- https://doc.rust-lang.org/std/convert/trait.TryFrom.html
- https://google.github.io/comprehensive-rust/
