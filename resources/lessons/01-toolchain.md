# 01. Toolchain, Cargo, edition 2024

Best long explanation: The Book, chapter 1. Cargo book: https://doc.rust-lang.org/cargo/ . Edition guide: https://doc.rust-lang.org/edition-guide/rust-2024/ .

Runnable notes: none. This lesson is commands.

## Model

`rustc` compiles. `cargo` builds packages, fetches crates, runs tests. `rustfmt` formats. `clippy` lints. `rust-analyzer` is the language server.

The official installer is rustup: https://rust-lang.org/tools/install . It also installs the offline books (`rustup doc`). This machine has rustc 1.95.0 and cargo 1.95.0, and `rustup` is not on `PATH`. You can learn on 1.95. When you want current stable, install rustup and run `rustup update`. Upstream stable on 2026-11-27 was 1.100.1.

An edition is a dialect. This repo is edition 2024. Crates compiled with older editions link with 2024 crates. The compiler stays backwards compatible inside an edition.

## Commands

```bash
cargo new demo --bin
cargo check
cargo build
cargo run
cargo test
cargo fmt
cargo clippy
cargo doc --open
cargo add serde --features derive
cargo build --release
cargo tree
```

In this repo:

```bash
cargo run --bin 01_ownership
cargo check --bin 01_ownership
```

`cargo check` typechecks and skips the final binary. Use it while you are fixing errors.

`cargo build` is the dev profile: faster compile, slower code, debug assertions on, integer overflow panics. `cargo build --release` is the profile you time. Lesson 23.

Each file in `src/bin/` is its own binary crate. `src/main.rs` is the default binary. They do not share private functions. Lesson 08.

## Edition 2024, the changes you will meet

Full list in the edition guide. The ones that change how you write code:

- `if` and `while` can chain `let` with `&&`. Rust 1.88+, edition 2024 only. Lesson 03.
- `if let` scrutinee temporaries end with the `if`. Bind a value with `let` when you need it afterwards.
- Tail-expression temporaries end sooner. If the compiler says a temporary was dropped while borrowed, give it a name.
- `extern "C" { ... }` is written `unsafe extern "C" { ... }`.
- `#[no_mangle]`, `#[export_name]`, and `#[link_section]` are written `#[unsafe(no_mangle)]` and the same for the others.
- An `unsafe fn` body still needs an inner `unsafe` block around unsafe operations. The lint is `unsafe_op_in_unsafe_fn`.
- A reference to `static mut` is a deny-by-default error. Lesson 19.
- `impl Trait` in return position captures the lifetimes in scope. Opt out with `+ use<>`. Lesson 11.
- The prelude includes `Future` and `IntoFuture`.
- `std::env::set_var` and `remove_var` are `unsafe`, because they race with other threads reading the environment.
- `gen` is reserved.

On Rust 1.100 the never type `!` is stable as a type. On 1.95 you can already write `fn quit() -> ! { panic!("bug") }`. Lesson 17.

## Write these down

- `cargo check` while editing. `cargo test` before you trust it. `cargo build --release` before you time it.
- `cargo clippy` is part of the build, not an optional style pass. Lesson 21, item 29.
- Edition 2024 is already set in this repo's `Cargo.toml`. New projects should set it too.

## Trap

A snippet copied from a 2021 blog can fail for a temporary-lifetime reason, or because `extern` and `no_mangle` grew the `unsafe` keyword. Read the edition guide page for that change before you fight the error.

## Drill

Run `cargo check --bin 01_ownership`. Read the first error to the last line, including the error code. Change nothing. Write in `my-notes.md` what the compiler says was moved.

## Sources

- https://doc.rust-lang.org/book/ch01-00-getting-started.html
- https://doc.rust-lang.org/cargo/
- https://doc.rust-lang.org/edition-guide/rust-2024/
- https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/
- https://doc.rust-lang.org/releases.html
