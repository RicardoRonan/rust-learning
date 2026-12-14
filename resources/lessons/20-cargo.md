# 20. Cargo on a real project

Best long explanation: The Book, chapter 14. The Cargo book: https://doc.rust-lang.org/cargo/ . Effective Rust items 21, 25, 26, and 31.

## Package layout you will actually use

```text
Cargo.toml
src/lib.rs          library crate rust_learn
src/main.rs         default binary, depends on the library
src/bin/tool.rs     extra binary
tests/cli.rs        integration tests, public API only
benches/hot.rs      benchmarks, dev-dependency
examples/basic.rs   cargo run --example basic
```

Binaries call the library. Library code does not depend on a binary.

`Cargo.lock` pins the graph. Commit it for an application, including this repo, so the next build uses the same crates. A published library's dependents resolve their own lockfile. You still commit a library lockfile if you want CI to be reproducible. The Cargo book FAQ is the current wording if a team argues about it.

## Versions

Cargo uses semantic versioning. For `1.x`, a new minor version may add public API and a new major version may break it. For `0.x`, a new minor version may break it. The default requirement `serde = "1.0"` means `^1.0`, which is `>=1.0.0, <2.0.0`.

`cargo update -p serde` moves inside the requirement. `cargo update` moves everything it can.

Set a floor when you use a language feature:

```toml
[package]
rust-version = "1.85" # the oldest compiler you promise to support
edition = "2024"      # the newest edition that compiler accepts
```

`rust-version` is your floor, not a snapshot of one machine. Set it to the compiler your code actually needs. Since Rust 1.85, edition 2024 turns on Cargo's rust-version-aware resolver (resolver version 3). A dependency that declares a higher `rust-version` than yours can be resolved to an older release that still supports you. Dependencies that lie about their `rust-version` still break this. The field is worth setting anyway. On an older Cargo, you still set `edition` and you still avoid features your compiler rejects.

## Features

A feature turns on code and optional dependencies. Features should be additive: turning one on never changes the meaning of code that compiled without it.

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = { version = "1", optional = true }

[features]
default = ["json"]
json = ["dep:serde_json"]
```

`cargo add serde --features derive` writes the dependency line. Avoid a web of features that negate each other. Effective Rust item 26.

`[dev-dependencies]` are for tests, examples, and benches. Downstream crates do not inherit them. `criterion` belongs there.

## Workspaces

When you have several packages:

```toml
[workspace]
members = ["crates/*"]
resolver = "3"
```

One `Cargo.lock` at the root. One `target` directory. Shared version numbers with `workspace.package` and `workspace.dependencies` when you are tired of editing five files.

## Profiles

Dev is for the edit loop. Release is for timing and shipping.

```toml
[profile.release]
lto = "thin"
codegen-units = 1
```

That trades build time for a bit of runtime. Set it when a release binary is the product. `panic = "abort"` shrinks the binary and skips unwinding. Skip it if you depend on catch_unwind.

`cargo build --release` for any number you quote. Lesson 23.

## Day to day

```bash
cargo tree -i some_crate
cargo tree -d
cargo metadata --format-version 1
cargo doc --open
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

`cargo tree -d` shows duplicate versions. Two major versions of one crate is legal and sometimes painful (`tokio` 0.2 and 1 side by side).

Install sparingly: `cargo install cargo-audit`, `cargo install cargo-deny`. `cargo audit` checks the RustSec advisory database. `cargo deny` checks licenses, bans, and advisories in CI.

`rust-analyzer` in the editor is the other half of the toolchain. It uses the same `Cargo.toml`.

## Publishing, later

`cargo publish` uploads to crates.io. You need an account and a `license` field (SPDX, such as `MIT OR Apache-2.0`, which is the community default). `description`, `documentation`, `repository`, and a `README` are what docs.rs shows. Do this when something else should depend on the crate. A learning repo can wait.

## Write these down

- Library in `src/lib.rs`. Binaries are thin.
- Commit `Cargo.lock` for this application.
- `rust-version` is the oldest compiler you support. `edition` is the dialect. Neither one is a concept like ownership.
- Features add. They do not switch behavior off.

## Trap

A huge `[dependencies]` list copied from a template, including `tokio` with `features = ["full"]` in a library. Enable the features the code uses. A library that turns on `full` forces that compile on every user.

Editing `Cargo.lock` by hand. Use `cargo update`.

## Drill

Run `cargo tree` and `cargo metadata --format-version 1` in this repo and see how small the graph is (no dependencies yet).

Add `anyhow` as a dependency in a scratch copy, or with `cargo add anyhow` if you are ready for it to stay, and find it in `cargo tree`. Read its docs on docs.rs for ten minutes. Lesson 22 is the map of which crates are worth that time.

## Sources

- https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html
- https://doc.rust-lang.org/cargo/
- https://doc.rust-lang.org/cargo/reference/resolver.html
- https://doc.rust-lang.org/edition-guide/rust-2024/
- https://github.com/rustsec/rustsec
- https://github.com/EmbarkStudios/cargo-deny
