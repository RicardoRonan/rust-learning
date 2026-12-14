# 17. Patterns and the type tricks you will meet

Best long explanation: The Book, chapters 19 and 20 (patterns, advanced types). Effective Rust items 6 and 19.

Runnable notes: `resources/snippets/17_patterns.rs`.

## Patterns

A pattern is a shape a value has to match, plus the names it binds.

Irrefutable patterns always match: `let`, function parameters, `for`. Refutable patterns can fail: `match`, `if let`, `while let`, `let else`.

```rust
let (a, b) = (1, 2);
let Point { x, y } = point;
let Some(n) = maybe else { return };
```

`..` skips the rest of a struct, tuple, or slice. `n @ 1..=5` binds and tests. `1 | 2 | 3` is or. `_` matches and drops. `_name` matches, binds, and silences unused warnings. `ref` and `ref mut` are the older way to borrow inside a pattern. Matching on a reference (`match &opt`) uses match ergonomics: `Some(n)` binds `n` as a reference.

A slice pattern: `[first, rest @ ..]` on an array or a slice you match by reference.

## Newtype and alias

```rust
struct UserId(u64);
type ItemId = u64;
```

`ItemId` and `u64` are the same type. `UserId` is a different type. A function that takes `UserId` will not take a raw `u64` or an `ItemId`. The field is private when the struct's field is private, so callers go through a constructor that checks the value.

A newtype is also how you implement a foreign trait: your crate owns `UserId`, so `impl Display for UserId` is legal. Effective Rust item 6.

## Builders

When a value has more than a couple of independent options, a builder keeps the constructor readable and can return `Result` from `build`.

```rust
struct Config { host: String, port: u16 }

struct ConfigBuilder { host: String, port: u16 }

impl ConfigBuilder {
    fn new(host: impl Into<String>) -> Self {
        Self { host: host.into(), port: 8080 }
    }
    fn port(mut self, port: u16) -> Self { self.port = port; self }
    fn build(self) -> Result<Config, &'static str> {
        if self.port == 0 { return Err("port"); }
        Ok(Config { host: self.host, port: self.port })
    }
}
```

`bon`, `typed-builder`, and `derive_builder` generate this once you are bored of writing it. Hand-write one first.

## Sizes

`Sized` is implicit on generic `T`. The type has a size known at compile time.

`?Sized` opts out. The value then sits behind a pointer.

| Unsized | Pointer you actually hold | Extra word |
| --- | --- | --- |
| `str` | `&str`, `Box<str>` | length |
| `[T]` | `&[T]`, `Box<[T]>` | length |
| `dyn Trait` | `&dyn Trait`, `Box<dyn Trait>` | vtable |

Those pointers are fat pointers. `Box<dyn Trait>` is how you own one.

`fn report<T: std::fmt::Debug + ?Sized>(value: &T)` accepts both `String` and `str`.

## The never type

`!` is the type of an expression that never produces a value: `panic!`, `loop {}` with no `break`, `return`, `continue`. A function can be declared `fn die() -> !`.

Since Rust 1.100, `!` is a normal type, so you can write it in more positions, including trait impls. On an older compiler, keep it in return position: `fn die() -> !`. The concept is a value that never finishes. The release notes are the source: https://doc.rust-lang.org/releases.html

`todo!()` and `unimplemented!()` have type `!`, so they stand in for any return type while you sketch.

## Any

`std::any::Any` can downcast `&dyn Any` to a concrete `&T` when `T: 'static`. That is the reflection Rust has. Effective Rust item 19: prefer an enum you can `match`. Reach for `Any` inside a framework that truly stores heterogeneous values, and at error-trait downcasting (`Error::downcast_ref`), which is the same mechanism.

## Write these down

- A newtype is a different type. An alias is a name.
- `todo!()` typechecks as any return.
- Fat pointers carry a length or a vtable.
- Builders when options multiply. Enums when states multiply.

## Trap

A type alias used as if it protected a unit. `type UserId = u64` still accepts every `u64`. The compiler will not save you. Use the tuple struct.

Public tuple fields (`pub struct UserId(pub u64)`) skip the constructor. Keep the field private if the constructor checks anything.

## Drill

`struct Port(u16)` with `fn new(n: u16) -> Option<Self>` that rejects `0`. Implement `Display`. Pass a `Port` to a function that will not accept `u16`.

Match a `&[i32]` with a slice pattern that handles empty, one element, and "first plus rest".

## Sources

- https://doc.rust-lang.org/book/ch19-00-patterns.html
- https://doc.rust-lang.org/book/ch20-03-advanced-types.html
- https://rust-unofficial.github.io/patterns/patterns/behavioural/newtype.html
- https://doc.rust-lang.org/releases.html
