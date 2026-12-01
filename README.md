# Advent of Code 2026 — Rust

A Rust workspace for solving Advent of Code 2026.

## Requirements

- Rust 1.85 or newer
- The stable toolchain with `rustfmt` and `clippy`

## Run

```sh
cargo run -- 1 1
cargo run -- 1 2 --input inputs/day01.txt
```

Place puzzle inputs in `inputs/dayXX.txt`. Inputs are intentionally ignored by Git.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo run --release -- 1 1
```

Each day implements the `Day` trait in `src/days/dayXX.rs`. Unit tests live beside each implementation.
