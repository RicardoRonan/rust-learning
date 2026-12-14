# 07. Option, Result, and errors

Best long explanation: The Book, chapter 9. Effective Rust items 3, 4, and 18. https://effective-rust.com/transform.html and https://effective-rust.com/errors.html .

Runnable notes: `resources/snippets/07_errors.rs`.

## Two enums

`Option<T>` is presence. Absence is normal: end of iteration, missing map key, short slice.

`Result<T, E>` is success or a failure the caller can handle: I/O, parse, a refused request.

`panic!` is a bug, or a broken invariant, and it unwinds the thread (or aborts, if the profile says so). Library functions return `Result`. Tests and `main` of a tiny example may `unwrap` when failure means the example is wrong.

```rust
let n = maybe.unwrap_or(0);
let n = maybe.expect("parsed from a constant we control");
```

`expect` is `unwrap` with a message. Write the invariant, not "failed".

## `?`

`?` on `Err` returns early, converting the error with `From`. `?` on `None` returns `None` from a function that returns `Option`.

```rust
fn read_port(path: &str) -> Result<u16, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let port: u16 = text.trim().parse()?;
    Ok(port)
}
```

`main` may return `Result<(), E>` where `E: Debug`. The runtime prints the error.

When `From` is missing, convert yourself: `.map_err(|e| MyError::Io(e))?`.

## Methods worth memorizing

On both:

- `map` transforms the success value.
- `and_then` chains a function that itself returns `Option` or `Result`.
- `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`.

On `Result`:

- `map_err` transforms the error.
- `ok` turns it into `Option` and drops the error. Do that only when you have logged it or you truly do not care.

On `Option`:

- `ok_or` and `ok_or_else` turn absence into an error.
- `as_ref` turns `&Option<T>` into `Option<&T>`, so you can look without moving.

`transpose` flips `Option<Result<T, E>>` and `Result<Option<T>, E>`.

Iterators of `Result` collect into `Result<Vec<T>, E>` and stop on the first error. Lesson 12.

## A typed error

A library wants an enum the caller can match. Implement `Debug`, `Display`, and `std::error::Error`. Implement `From` for each wrapped error so `?` converts.

```rust
#[derive(Debug)]
enum CliError {
    Io(std::io::Error),
    Parse(std::num::ParseIntError),
}

impl From<std::io::Error> for CliError {
    fn from(e: std::io::Error) -> Self { CliError::Io(e) }
}
```

You also need `Display` and `Error`. The `thiserror` crate derives them:

```rust
#[derive(Debug, thiserror::Error)]
enum CliError {
    #[error("read config")]
    Io(#[from] std::io::Error),
    #[error("bad port")]
    Parse(#[from] std::num::ParseIntError),
}
```

An application binary can use `anyhow::Result<()>` and `.context("read config")` when the caller is a human reading a chain of causes. `anyhow` is a poor library error, because the caller cannot match on it.

`Box<dyn std::error::Error>` is the middle: fine in examples and small tools, clumsy when a caller needs to branch on the cause.

## Write these down

- `Option` for absence. `Result` for failure. `panic` for a bug.
- `?` propagates and converts through `From`.
- Libraries: a typed error (`thiserror` is the usual derive). Binaries: `anyhow` is fine.
- `unwrap` in a library path will panic a caller who could have recovered.

## Trap

`unwrap` on a `Lock` or a file open "because it is easier", then a later requirement to run as a service. Returning `Result` from the start is cheaper than threading it through later.

`map_err` that formats the error into a `String` erases the type. Keep the source error inside your enum (`#[source]` in `thiserror`, or a field) so logs can show the chain.

## Drill

Write `fn parse_positive(s: &str) -> Result<u32, ParsePositiveError>` where the error distinguishes "not an integer" from "zero". Use `?` for the integer parse. Call it from `main` that returns `Result<(), Box<dyn std::error::Error>>` and print both failures.

Do not add `thiserror` until the manual `From` version compiles. Then add it and delete the boilerplate.

## Sources

- https://doc.rust-lang.org/book/ch09-00-error-handling.html
- https://doc.rust-lang.org/std/result/enum.Result.html
- https://effective-rust.com/transform.html
- https://effective-rust.com/errors.html
- https://docs.rs/thiserror
- https://docs.rs/anyhow
