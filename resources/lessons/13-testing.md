# 13. Tests and documentation

Best long explanation: The Book, chapter 11. The rustdoc book: https://doc.rust-lang.org/rustdoc/ . Effective Rust items 27 and 30.

## Unit tests

In the same file as the code, behind `#[cfg(test)]` so they are compiled for `cargo test` and skipped in a normal build.

```rust
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_and_two() {
        assert_eq!(add(2, 2), 4);
    }
}
```

`assert!`, `assert_eq!`, `assert_ne!`. The `eq` macros print both sides. `debug_assert!` runs in debug builds and disappears in release. Use it for internal invariants that are expensive to check.

`#[should_panic(expected = "odd")]` when the bug-path is a panic. Prefer `Result` tests when the function returns `Result`:

```rust
#[test]
fn reads() -> Result<(), std::io::Error> {
    let text = std::fs::read_to_string("Cargo.toml")?;
    assert!(text.contains("[package]"));
    Ok(())
}
```

`#[ignore]` skips a slow test unless you pass `--ignored`.

```bash
cargo test
cargo test two_and
cargo test -- --nocapture
```

`--nocapture` shows `println!` from a passing test.

## Integration tests

`tests/*.rs` are separate crates. They see only the public API of the library crate (`src/lib.rs`). This package has no library yet. Lesson 08's drill adds one. Put tests of the public behavior there. Keep tests of private helpers in the module.

## Doc tests

`///` comments on a library item are rendered by `cargo doc`. A fenced `rust` block in those comments is compiled and run by `cargo test`.

````rust
/// Double `n`.
///
/// ```
/// assert_eq!(rust_learn::twice(2), 4);
/// ```
pub fn twice(n: i32) -> i32 { n * 2 }
````

Hide setup with `#` at the start of a line (rustdoc skips it in the rendered docs and still compiles it). `no_run` compiles and does not execute. `ignore` does neither.

Doc tests run for the library crate. A binary-only crate does not get that suite. Put shared code in `src/lib.rs`.

`//!` documents the enclosing module, usually at the top of `lib.rs`.

## What to test

Test behavior a caller can see: return values, errors, and public state. A test that restates the implementation line by line breaks on every refactor.

One assertion theme per test. The name says the case: `rejects_zero`, `second_word_of_one_word_is_empty`.

`cargo clippy -- -D warnings` belongs next to `cargo test`. Lesson 21.

## Write these down

- `#[cfg(test)]` plus `use super::*`.
- `assert_eq!` so failures show both values.
- Public behavior in `tests/`. Private helpers beside the code.
- Examples in `///` on public library items. They are tests.

## Trap

A test that only runs `unwrap` on the happy path. Add the error variant you care about and match it: `assert!(matches!(parse_positive("0"), Err(ParsePositiveError::Zero)))`.

Tests that depend on hash iteration order. Sort the output, or compare a `BTreeMap`.

## Drill

Move `second` from lesson 08 into the library if it is not there yet. Add two unit tests and one doc test: empty string, one word, two words. `cargo test` runs all three.

## Sources

- https://doc.rust-lang.org/book/ch11-00-testing.html
- https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html
- https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html
