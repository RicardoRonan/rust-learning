# 22. The ecosystem

Best long explanation: docs.rs for the crate you are calling, and the domain book from the source map. This lesson is the map of names.

## How you pick a crate

1. You have a job the standard library does not do.
2. Search crates.io or lib.rs.
3. Open docs.rs. Read the crate-level docs and one example. If there is no example, be suspicious.
4. Check the license, the release date, and `rust-version` if they declare one.
5. `cargo add` the crate. Read `cargo tree`. Prefer fewer crates.

Downloads are a hint. A maintained API with clear docs beats a huge download count on an abandoned major version.

`std` first. Then one crate. A template that adds twenty dependencies before the program does anything is how compile times die.

## Crates you will meet

| Job | Crate | Note |
| --- | --- | --- |
| CLI flags | `clap` | Derive macros. The Rust CLI book uses it. https://rust-cli.github.io/book/ |
| App errors | `anyhow` | `Result` plus `.context`. Binaries |
| Library errors | `thiserror` | Derive `Error` on an enum |
| Logs and spans | `tracing` | The current logging facade. `tracing-subscriber` prints them |
| JSON and other formats | `serde` with `derive`, plus `serde_json` | The serialization crate |
| HTTP client | `reqwest` | Usually on Tokio. Blocking API exists if you are not async yet |
| HTTP server | `axum` | On Tokio. The usual choice in current tutorials |
| Async runtime | `tokio` | Lesson 16. Features you use, not always `full` |
| SQL | `sqlx` | Compile-time checked queries, async |
| Time | `jiff` | The newer date-time crate. `chrono` is still everywhere |
| Regex | `regex` | Unicode by default |
| Parallel iterators | `rayon` | Lesson 15 |
| Benchmarks | `criterion` or `divan` | Dev-dependency. Lesson 23 |
| Temp files in tests | `tempfile` | Dev-dependency |

Zero to Production (https://www.zero2prod.com/) walks through a service with `tokio`, `tracing`, `serde`, `sqlx`, and a real test story. Read it when you are building that, not before lesson 16.

## Serde, the shape

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: u64,
    name: String,
}

fn main() -> Result<(), serde_json::Error> {
    let user: User = serde_json::from_str(r#"{"id":1,"name":"a"}"#)?;
    let text = serde_json::to_string(&user)?;
    println!("{text}");
    Ok(())
}
```

`cargo add serde --features derive` and `cargo add serde_json`. Field rename attributes (`#[serde(rename_all = "camelCase")]`) are in the serde docs. Lifetimes show up when you borrow from the input (`&'a str` with `#[serde(borrow)]`). Start with owned `String` fields.

## Clap, the shape

```rust
use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    /// File to read
    path: std::path::PathBuf,
    /// Case-insensitive search
    #[arg(short, long)]
    ignore_case: bool,
}
```

`cargo add clap --features derive`. `Args::parse()` exits the process on a bad argv and prints help. That is what you want in `main`.

## A CLI, which is this course's project

`AGENTS.md` ends on a CLI that uses crates. The Book's chapter 12 is `minigrep` and uses only `std`. Do that shape first if the language is still new. Then the same program with `clap` and `anyhow` is the second version.

A solid small CLI:

- `clap` for argv
- `anyhow` for `main() -> anyhow::Result<()>`
- `tracing` plus `tracing-subscriber` when you need more than `eprintln!`
- Library code in `src/lib.rs`, `main.rs` only parses and calls

The CLI book covers args, output, testing, and exit codes better than a crate README.

## Where docs live

| | |
| --- | --- |
| Published crate docs | https://docs.rs/ |
| Registry | https://crates.io/ |
| Discovery | https://lib.rs/ |
| Cookbook of "how do I" tasks | https://rust-lang-nursery.github.io/rust-cookbook/ |

The cookbook's crate versions are old. Take the approach, then use the current docs.rs page.

## Write these down

- `std`, then one crate, then `cargo tree`.
- `thiserror` in libraries, `anyhow` in binaries.
- `serde` owns the data unless you are optimizing parses.
- The course project is a thin `main` over a tested library.

## Trap

`unwrap` in `main` after you added `anyhow`. The return type `anyhow::Result<()>` plus `?` is the whole point of the dependency.

Two HTTP stacks (`tokio` and another runtime) in one process. Pick Tokio and use crates that run on it (`axum`, current `reqwest`).

## Drill

In a scratch package, `cargo add clap --features derive` and `cargo add anyhow`. Parse a path argument. Read the file with `std::fs::read_to_string` and `?`. Print the length. Run it with `--help`.

Keep this course repo's `Cargo.toml` empty of dependencies until you want them in the project itself.

## Sources

- https://rust-cli.github.io/book/
- https://docs.rs/clap
- https://docs.rs/serde
- https://docs.rs/anyhow
- https://docs.rs/thiserror
- https://docs.rs/tokio
- https://www.zero2prod.com/
