# Pack status

Done.

- `README.md` is the order.
- `00-source-map.md` names the book or course for each wave, with URLs. The URLs in that map were checked and returned HTTP 200 on 2026-12-14.
- Lessons `01` through `24` are in `lessons/`.
- `cheatsheet.md`, `glossary.md`, and `my-notes.md` are in place.
- `resources/check-snippets.sh` compiles every file in `snippets/` with `rustc --edition 2024` and runs it. Last run: all ok, on rustc 1.95.0.

Notes target edition 2024. This machine is rustc 1.95.0. Upstream stable on 2026-11-27 was 1.100.1. The never type as a full type is called out as 1.100. Let chains and if-let guards are in the snippets and ran here.

`src/bin/01_ownership.rs` is still the unsolved course exercise.
