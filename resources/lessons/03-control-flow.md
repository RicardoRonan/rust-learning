# 03. Control flow

Best long explanation: The Book, chapter 3, then chapter 6 for `if let` and `let else`. Let chains: the Rust 1.88 release notes. If-let guards: Rust 1.95.

Runnable notes: `resources/snippets/03_control_flow.rs`.

## Expressions

`if`, `match`, `loop`, and blocks produce values. Branches of one `if` have one type.

```rust
let label = if n % 2 == 0 { "even" } else { "odd" };
let mut i = 0;
let found = loop {
    i += 1;
    if i == 3 {
        break i;
    }
};
```

A semicolon drops the value and leaves `()`.

## Loops

```rust
loop { break; }
while n < 3 { n += 1; }
for name in &names { println!("{name}"); }
```

`for` calls `into_iter`. `&names` yields references. `names` by value yields owned items and consumes the collection. Lesson 12.

`0..3` is 0, 1, 2. `0..=2` is the same three numbers.

`continue` and `break` take an optional loop label when loops nest: `break 'outer value;`.

## The match family

`match` is exhaustive. The compiler lists what you skipped.

```rust
match msg {
    Msg::Quit => {}
    Msg::Write(s) if s.len() > 8 => println!("long"),
    Msg::Write(s) => println!("{s}"),
    Msg::Move { x, .. } => println!("{x}"),
}
```

`if let` is a `match` with one arm you care about:

```rust
if let Some(n) = maybe {
    println!("{n}");
}
```

`let else` bails when the pattern misses. The else block must diverge (`return`, `break`, `panic`, `continue`):

```rust
let Some(n) = maybe else {
    return;
};
```

`while let` loops until the pattern misses. It is the usual way to drain a channel or an iterator by hand.

## Edition 2024 let chains

Rust 1.88 and later, edition 2024. `&&` can mix boolean tests and `let` patterns. Bindings from earlier parts are visible later.

```rust
if let Some(user) = find(id) && user.active && user.score > 0 {
    println!("{}", user.name);
}
```

## If-let guards

Rust 1.95 and later. A `match` arm guard can be `if let`.

```rust
match code {
    c if let Some(msg) = meaning(c) => msg,
    _ => "unknown",
}
```

## Write these down

- `if` and `match` are expressions. Make the arms return the same type.
- `for x in &collection` borrows. `for x in collection` consumes.
- `let else` is how you unwrap a pattern and leave the function on a miss.
- Let chains need edition 2024.

## Trap

`if let` does not warn you that other variants exist. Use it when ignoring the rest is the decision. Use `match` when every variant is a real case. Effective Rust item 1 wants the enum. Item 3 wants you to skip the noisy `match` once you are only transforming `Option` or `Result`.

## Drill

Extend `snippets/03_control_flow.rs` in a copy, or a scratch file:

- `let else` on an `Option<i32>` that returns from `main` on `None`. `main` can return `()`.
- A let chain that checks `Some` and a boolean field together.
- A `match` arm with an if-let guard.

Run it with `rustc --edition 2024`.

## Sources

- https://doc.rust-lang.org/book/ch03-05-control-flow.html
- https://doc.rust-lang.org/book/ch06-03-if-let.html
- https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/
- https://doc.rust-lang.org/releases.html (1.95, if-let guards)
