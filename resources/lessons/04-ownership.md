# 04. Ownership

Best long explanation: The Book, chapter 4, first half. Comprehensive Rust, day 3, "Memory Management".

Runnable notes: `resources/snippets/04_ownership.rs`.

This is the lesson under `src/bin/01_ownership.rs`.

## Model

Every value has one owner. Assignment of a non-`Copy` value moves ownership. The previous binding is then invalid. When the owner goes out of scope, the value is dropped: its `Drop` runs, and a heap buffer it owned is freed.

```text
stack                          heap
s: ptr, len, cap        --->   h e l l o
        |
        |  let t = s;     (move)
        v
t: ptr, len, cap        --->   h e l l o
s is no longer a live binding
```

`i32` is `Copy`, so assignment duplicates the bits and both names work. `String` is not `Copy`, because two owners would both free the same buffer.

`Copy` types: integers, floats, `bool`, `char`, `()`, arrays and tuples made only of those, and `&T`. `&mut T` is a single exclusive borrow, so it is not `Copy`.

`.clone()` is the explicit duplicate. On a `String` it allocates a new buffer. On an `i32` it is the same bits as a copy. Write `.clone()` when you mean "I need a second owned value". A clone inside a loop of a large structure is a design smell, not a reflex. Lesson 23.

## Functions move too

A parameter takes ownership, the same way `let` does.

```rust
fn print_owned(s: String) {
    println!("{}", s.len());
} // s dropped here

fn main() {
    let s = String::from("hello");
    print_owned(s);
    // s has been moved. The next use will not compile.
}
```

Returning a value moves it out to the caller. The local is not dropped.

Fields can move one at a time. After `let name = user.name;` the other fields of `user` are still usable. The whole `user` value is not.

## Drop order

At the end of a scope, owners that were not moved are dropped in reverse order of declaration. A moved value is dropped by its new owner.

`Drop` is the trait you implement to release a resource. You rarely implement it yourself until you own a raw resource. Lesson 14.

## Write these down

- One owner. Move on assign, on pass, and on return, unless the type is `Copy`.
- `Copy` is a duplicate of the bits. `Clone` is a method you call.
- The compiler error for a use after move is `E0382`. It names the move and the later use. Read both spans.

## Trap

Cloning early, on every call, hides the move and allocates. First decide who should own the data. Then borrow if the caller keeps the owner (lesson 05). Clone when a second owner is the real design, such as a `String` the callee will store.

## Drill

`src/bin/01_ownership.rs`.

The header says what you may change: signatures and call sites. `cargo run --bin 01_ownership` should print `5`, then `hello world`.

The first error is a move. One function only needs to read. One function needs to append. `main` needs the string after both calls. Lesson 05 is the vocabulary for that. Solve the file before you read further if you can. A solution is not in this folder.

## Sources

- https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html
- https://doc.rust-lang.org/error_codes/E0382.html
- https://google.github.io/comprehensive-rust/
- https://cheats.rs/
