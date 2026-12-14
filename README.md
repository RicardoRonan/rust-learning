# rust-learning

Hands-on Rust for someone who already programs. The crate is edition 2024.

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
```

`src/bin/01_ownership.rs` is the current exercise. Change only the signatures and the call sites. A solution is not in this repo.

`resources/check-snippets.sh` compiles and runs the worked examples with `rustc --edition 2024`. Those examples were checked on rustc 1.95.

## Layout

| Path | What it is |
| --- | --- |
| `resources/lessons/` | Condensed notes, one topic each |
| `resources/00-source-map.md` | Which book or course to open, and when |
| `resources/snippets/` | Short programs that compile |
| `resources/my-notes.md` | Your notebook |
| `src/bin/` | Course exercises |
| `AGENTS.md` | How a tutor should run the course |
