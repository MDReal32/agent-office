---
paths:
  - "apps/server/**/*.rs"
---

# Rust Rules

- One struct, enum or function per file, named after it, with a `pub mod` line in the folder's `mod.rs`. An extracted helper gets a file of its own.
- Return errors with a typed error or `HttpException`. No `unwrap` or `expect` outside tests, and no `unsafe`, which the crate forbids.
- Write unit tests in the file they test, and tests of a whole office in `tests/`, with the stand-ins in `tests/support`. Name a test after what it proves.
- `cargo fmt` and Clippy pass without a warning.
