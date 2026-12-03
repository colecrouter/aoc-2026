# Advent of Code 2026

A Rust 2024 project with no external dependencies.

## Run a solution

Save your puzzle input as `inputs/day01.txt`, then run:

```sh
cargo run -- 1 1
cargo run -- 1 2
```

Pass a file path to try an example or another input:

```sh
cargo run -- 1 1 /path/to/example.txt
```

Files in `inputs/` are ignored by Git.

## Add a day

1. Copy `src/day01.rs` to `src/dayNN.rs` and implement `part1` and `part2`.
2. Add `mod dayNN;` and register both parts in the solver match in `src/main.rs`.
3. Add your local input as `inputs/dayNN.txt` and run `cargo run -- NN 1`.

Run `cargo test` after adding solution tests.
