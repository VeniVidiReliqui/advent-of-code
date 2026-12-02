# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust.

## Layout

```
.
├── Cargo.toml
├── src/
│   ├── lib.rs          # shared helpers (input loading, etc.)
│   └── bin/
│       └── dayNN.rs    # one binary per day
├── inputs/             # puzzle inputs (gitignored)
├── templates/day.rs    # template used to scaffold a new day
└── scripts/new-day.sh  # scaffolding script
```

## Getting started

Requires a recent stable Rust toolchain ([rustup](https://rustup.rs)).

Scaffold a day:

```bash
scripts/new-day.sh 1
```

This creates `src/bin/day01.rs` and an empty `inputs/day01.txt`. Paste your
puzzle input into the latter, then fill in `part1` and `part2`.

Run a day (release mode is much faster for heavier puzzles):

```bash
cargo run --release --bin day01
```

Test a day against the example from the puzzle text. Paste it into the
`EXAMPLE` constant in the day's `tests` module, set the expected value, remove
the `#[ignore]`, then:

```bash
cargo test --bin day01
```

Everything else:

```bash
cargo test            # all tests
cargo fmt             # format
cargo clippy          # lint
```

## Puzzle inputs

Puzzle inputs are unique per account and the AoC authors ask that they not be
redistributed, so `inputs/` is gitignored and only `.gitkeep` is tracked. To
work on this repo from another machine, re-download your inputs from the site.
