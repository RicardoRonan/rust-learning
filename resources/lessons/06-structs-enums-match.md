# 06. Structs, enums, match

Best long explanation: The Book, chapters 5 and 6. Effective Rust item 1.

Runnable notes: `resources/snippets/06_structs_enums.rs`.

## Structs

Three shapes. A named struct is the default. A tuple struct is a newtype or a small positional type. A unit struct is a marker.

```rust
struct Point { x: i32, y: i32 }
struct Meters(i32);
struct Marker;
```

A method takes `self`, `&self`, or `&mut self`. `self` by value consumes the struct. An associated function has no `self`. `Point::new` is only a convention.

```rust
impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn x(&self) -> i32 { self.x }

    fn shift(&mut self, dx: i32) { self.x += dx; }
}
```

Field shorthand: `Point { x, y }` when the variables have those names. Update syntax copies the fields you skip: `Point { x: 0, ..old }`. The `..old` moves `old` unless the remaining fields are `Copy`.

`#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]` on types whose fields support those traits. `Eq` means equality is total. Floats are `PartialEq` and are not `Eq`, because of `NaN`.

## Enums

An enum is one variant at a time. Put data in the variant that needs it.

```rust
enum Msg {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
}
```

The value is as large as the largest variant, plus a discriminant. A variant that holds a big array makes every `Msg` that big. Box that payload when the size shows up in a profile, or when you need a recursive type (`Box` in lesson 14).

`match` must cover every variant, including those added later. That is the point of an enum: a new state is a compile error at every `match`, until you decide what it means.

Patterns worth knowing:

```rust
match msg {
    Msg::Quit => {}
    Msg::Write(s) if s.is_empty() => {}
    Msg::Write(s) => println!("{s}"),
    Msg::Move { x, y: 0 } => println!("{x}"),
    Msg::Move { x, y } => println!("{x},{y}"),
}

match n {
    0 => "zero",
    n @ 1..=9 => "digit",
    _ => "big",
}
```

`matches!(msg, Msg::Quit | Msg::Write(_))` is a boolean test.

`Option<T>` is an enum: `Some(T)` or `None`. `Result<T, E>` is `Ok(T)` or `Err(E)`. Lesson 07 is how you work in them. The preview that belongs here: `Option` is the type you use when absence is ordinary. A missing value is data, not a null dereference.

## Write these down

- Invalid states should be unrepresentable. Two booleans that cannot both be true are an enum of three variants.
- `match` is exhaustive. `_` is a decision to ignore the rest, and it will also ignore variants you add next year.
- Derive `Debug` on your types from the start. `{:?}` is how you see them.

## Trap

A struct of optional fields that only make sense in certain combinations (`status: String`, `error: Option<String>`, `body: Option<Vec<u8>>`). Replace that cluster with an enum whose variants carry the fields that belong together.

`_` in a `match` on `Result` throws away the error value. Name it, or use `?`.

## Drill

Model a traffic light as an enum. `match` on it to return `&'static str` (`"go"`, `"stop"`, `"wait"`). Then add a variant `OutOfOrder { since_secs: u64 }` and fix the `match` the compiler points at.

Add `PartialEq` and a test you run with `cargo test` once lesson 13 exists. Until then, `assert_eq!` in `main` is enough.

## Sources

- https://doc.rust-lang.org/book/ch05-00-structs.html
- https://doc.rust-lang.org/book/ch06-00-enums.html
- https://effective-rust.com/use-types.html
- https://rust-unofficial.github.io/patterns/patterns/behavioural/strategy.html
