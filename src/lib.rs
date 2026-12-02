//! Shared helpers for Advent of Code 2026 solutions.

use std::fs;
use std::path::PathBuf;

/// Path to the puzzle input for a given day: `inputs/dayNN.txt`.
pub fn input_path(day: u8) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"))
}

/// Read the puzzle input for a given day.
///
/// Panics with a helpful message if the file is missing.
pub fn read_input(day: u8) -> String {
    let path = input_path(day);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_path_is_zero_padded() {
        assert!(input_path(1).ends_with("inputs/day01.txt"));
        assert!(input_path(12).ends_with("inputs/day12.txt"));
    }
}
