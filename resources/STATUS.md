# Pack status

Done.

- `README.md` is the order.
- `00-source-map.md` names the book or course for each wave, with URLs. The URLs in that map were checked and returned HTTP 200 on 2026-12-14.
- Lessons `01` through `24` are in `lessons/`.
- `cheatsheet.md`, `glossary.md`, and `my-notes.md` are in place.
- `resources/check-snippets.sh` compiles every file in `snippets/` with the newest edition `rustc` on `PATH` supports, and runs it. A file whose first comment is `requires-rust:` is skipped when the compiler is older.

Notes describe concepts. `Since Rust 1.x` marks syntax. `03_control_flow.rs` needs Rust 1.95 because it includes an if-let guard.

`src/bin/01_ownership.rs` is still the unsolved course exercise.
