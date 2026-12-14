# 08. Modules and crates

Best long explanation: The Book, chapter 7. Effective Rust items 22, 23, and 24.

## Model

A package is a `Cargo.toml` and a target directory. It holds one library crate, and any number of binary crates.

This package is `rust-learn` (the crate name turns the hyphen into an underscore: `rust_learn`). `src/main.rs` is one binary. Each `src/bin/*.rs` is another binary. Those binaries are separate crates. A function in `01_ownership.rs` is invisible to `main.rs`.

A library crate is `src/lib.rs`. Binaries in the same package call it as `rust_learn::...`. Integration tests in `tests/` can only see the public library API. This package has no `src/lib.rs` yet, so there is no shared library. Add one when two binaries need the same code.

## The module tree

A file is a module only after a parent declares it.

```text
src/lib.rs            mod store;
src/store.rs          mod repo;
src/store/repo.rs
```

`src/store/mod.rs` is the older layout for a module that also has children. `store.rs` next to `store/` is the current layout.

Paths:

- `crate::store::Item` from anywhere in this crate.
- `self::` the current module.
- `super::` the parent.

`use` shortens a path. Write it at the top of the file.

```rust
use crate::store::Item;
use std::io::{self, Read, Write};
```

A glob (`use std::prelude::*`) hides where a name came from. Bring the trait in scope when a method is missing (`use std::io::Write` for `.write_all`). That missing-trait error is `E0599`.

The standard prelude is already imported: `Vec`, `String`, `Option`, `Result`, `From`, `Into`, `Drop`, and others. You rarely `use` those.

## Privacy

Items are private by default.

- A private item is visible in its module and in child modules.
- A sibling module cannot see it.
- The parent module can see a child's private items.
- `pub` is visible wherever the parent module is visible. Reaching it from another crate also requires the parent modules to be `pub`.
- `pub(crate)` is the whole crate.
- `pub(super)` is the parent.
- `pub(in path)` is an explicit ancestor.

Start with private, then `pub(crate)`, then `pub` when a caller outside the crate needs it.

`pub use` re-exports. Callers can write `rust_learn::Item` if `lib.rs` has `pub use store::Item`, and you can move the file later without breaking them. If a public signature mentions a type from another crate, re-export that type too (Effective Rust item 24).

## Write these down

- `mod` declares the tree. The filesystem follows the declarations.
- Binaries in one package share code through `src/lib.rs`.
- Private means this module and its children. `pub(crate)` until an external caller exists.

## Trap

Making every field `pub` because the borrow checker complained inside another module. The other module can live as a child module and see private fields. Or the struct can grow a method. Public fields freeze the representation.

## Drill

Add `src/lib.rs` with `mod words;` and `src/words.rs` with a function `pub fn second(s: &str) -> &str` (the drill from lesson 05). Call `rust_learn::words::second` from `src/main.rs`. Keep the function out of the binary files.

If you want the exercise binaries to keep compiling on their own, leave them alone. Only `main.rs` needs to call the library.

## Sources

- https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
- https://doc.rust-lang.org/reference/visibility-and-privacy.html
- https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html
