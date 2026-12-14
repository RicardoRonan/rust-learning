# Cheat sheet

Lookup page. The lessons say why. A block marked Since Rust needs that compiler. The rest is older than edition 2018.

## Bindings

```rust
let x = 1;            // i32, immutable binding
let mut y = 1;        // same binding, value may change
y += 1;
let x = "shadow";     // new binding, new type
const N: usize = 4;   // inlined constant
static S: i32 = 1;    // one address
```

## Scalars and compounds

```rust
let a: i32 = -1;
let b: u64 = 1_000;
let c: usize = 0;     // pointer-sized, index with this
let d = 1.0;          // f64
let e = true;
let f = 'A';          // Unicode scalar, 4 bytes
let t: (i32, &str) = (1, "a");
let (n, s) = t;
let arr: [i32; 3] = [1, 2, 3];
let filled = [0u8; 16];
let slice: &[i32] = &arr[1..3]; // 1 inclusive, 3 exclusive
```

`0..n` excludes `n`. `0..=n` includes `n`.

## Expressions

```rust
let n = if flag { 1 } else { 0 };
let n = loop { break 1 };
for x in &items { /* x: &T */ }
while let Some(x) = iter.next() { let _ = x; }
let Some(x) = maybe else { return };
```

Since Rust 1.88, edition 2024:

```rust
if let Some(user) = lookup(id) && user.active {
    let _ = user;
}
```

Since Rust 1.95, if-let guard:

```rust
match code {
    c if let Some(msg) = meaning(c) => msg,
    _ => "unknown",
}
```

## Functions

```rust
fn add(a: i32, b: i32) -> i32 { a + b } // no semicolon: the value

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string("Cargo.toml")?;
    println!("{text}");
    Ok(())
}
```

`println!("{x}")` display, `{x:?}` debug, `{:#?}` debug pretty, `{name}` named.

## Ownership

```rust
let s = String::from("hi");
let t = s;            // s moved
let n = 1;
let m = n;            // i32 is Copy, n still usable
fn eat(s: String) {}
fn look(s: &str) {}
fn edit(s: &mut String) { s.push('!'); }
```

## Strings

```rust
let mut s = String::from("hi");
s.push_str("!");
let v: &str = &s;     // deref coercion
let b = s.as_bytes();
let ch = s.chars().next();
let piece = s.get(0..2); // Option<&str>, checks the char boundary
```

`len` is bytes. `chars().count()` is Unicode scalars. Grapheme clusters need an external crate.

## Structs and enums

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
struct Point { x: i32, y: i32 }

impl Point {
    fn new(x: i32, y: i32) -> Self { Self { x, y } }
    fn x(&self) -> i32 { self.x }
}

enum Msg { Quit, Write(String), Move { x: i32, y: i32 } }

match msg {
    Msg::Quit => {}
    Msg::Write(text) => { let _ = text; }
    Msg::Move { x, y: _ } => { let _ = x; }
}
```

## Option and Result

```rust
let n = opt.unwrap_or(0);
let n = opt.ok_or("missing")?;
let v = result.map(|n| n + 1).map_err(|e| format!("{e}"))?;
```

## Collections

```rust
let mut v = Vec::with_capacity(8);
v.push(1);
let first = v.first();          // Option<&i32>
let item = v.get(3);            // Option, no panic
*map.entry(key).or_insert(0) += 1;
```

## Traits and generics

```rust
fn bigger<'a, T: PartialOrd>(a: &'a T, b: &'a T) -> &'a T {
    if a > b { a } else { b }
}

trait Show { fn show(&self) -> String; }

fn print_all(items: &[impl Show]) { let _ = items; }
fn boxed(item: Box<dyn Show>) { let _ = item; }
```

## Iterators

```rust
let sum: i32 = v.iter().filter(|n| *n % 2 == 0).map(|n| n * n).sum();
let owned: Vec<String> = v.iter().map(|n| n.to_string()).collect();
```

`iter` yields `&T`. `iter_mut` yields `&mut T`. `into_iter` yields owned items for `Vec<T>`. `for x in &v` borrows.

## Lifetimes

```rust
fn first<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() <= b.len() { a } else { b }
}
struct Line<'a> { text: &'a str }
```

## Threads

```rust
let handle = std::thread::spawn(move || 1 + 1);
let n = handle.join().unwrap();

std::thread::scope(|s| {
    s.spawn(|| { let _ = &value; });
});
```

## Attributes you will type

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[must_use]
#[cfg(test)]
#[allow(dead_code)]
#[test]
```

## Cargo

```bash
cargo check
cargo run --bin 01_ownership
cargo test
cargo fmt
cargo clippy -- -D warnings
cargo add serde --features derive
cargo build --release
cargo doc --open
cargo tree
```

## Errors worth recognizing

| Code | You |
| --- | --- |
| E0382 | Use after move. Borrow, clone, or return the value. |
| E0384 | Assign to a binding that is not `mut`. |
| E0499 | Two `&mut` overlapping. |
| E0502 | `&mut` overlapping a shared borrow. |
| E0507 | Moving out of a shared borrow. |
| E0597 | Borrow does not live long enough. |
| E0106 | A reference needs a lifetime the compiler will not invent. |
| E0277 | A trait bound is missing. |
| E0308 | Types differ. |
| E0599 | No such method. Often a trait is not in scope (`use std::io::Write`). |
