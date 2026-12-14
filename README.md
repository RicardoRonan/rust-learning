# rust-learning

Hands-on Rust for someone who already programs. The lessons follow the compiler you have. This crate's `Cargo.toml` sets the edition for the exercises.

## Start

1. Open `resources/README.md` for the lesson order and the books worth reading.
2. Take one lesson, then write three lines in `resources/my-notes.md`: the rule, the trap, what the drill did.
3. Run the drill. The compiler error is part of the lesson.

Lessons 01 to 12 are the language. 13 to 21 are how you write it. 22 to 24 are crates, performance, and a fluency check. After that, the CLI project in `AGENTS.md`.

## Run

```bash
cargo run --bin 01_ownership
cargo check --bin 01_ownership
resources/check-snippets.sh
cargo run -p site
```

`cargo run -p site` serves the lessons and a sandbox at http://127.0.0.1:3000 . The process binds to loopback. The sandbox compiles with the newest edition your `rustc` supports, inside a bubblewrap jail.

`src/bin/01_ownership.rs` is the current exercise. Change only the signatures and the call sites. A solution is not in this repo.

`resources/check-snippets.sh` compiles and runs the worked examples with that same edition. A snippet marked `requires-rust` is skipped when your compiler is older.

## Layout

| Path | What it is |
| --- | --- |
| `resources/lessons/` | Condensed notes, one topic each |
| `resources/00-source-map.md` | Which book or course to open, and when |
| `resources/snippets/` | Short programs that compile |
| `resources/my-notes.md` | Your notebook |
| `src/bin/` | Course exercises |
| `site/` | Axum site: lessons and the sandbox |
| `AGENTS.md` | How a tutor should run the course |
