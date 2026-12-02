use advent_of_code_2026::read_input;
use std::cmp::Reverse;
use std::collections::HashMap;

const DAY: u8 = 1;

fn part1(input: &str) -> u64 {
    let nums: Vec<u64> = input.trim().lines().map(|l| l.parse().unwrap()).collect();
    let mut buckets: HashMap<u64, u64> = HashMap::new();

    for x in &nums {
        buckets
            .entry(*x)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    let mut sorted: Vec<_> = buckets.iter().collect();
    sorted.sort_by_key(|entry| Reverse(entry.1));
    //for (name, score) in &sorted {
    //println!("{name}: {score}");
    //}
    let top_three = &sorted[..3];
    let total: u64 = top_three.iter().map(|&(&val, _)| val).product();
    println!("answer: {total}");
    total
}

fn part2(input: &str) -> u64 {
    let nums: Vec<u64> = input.trim().lines().map(|l| l.parse().unwrap()).collect();
    let mut buckets: HashMap<u64, u64> = HashMap::new();

    for x in &nums {
        buckets
            .entry(*x)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    let mut sorted: Vec<_> = buckets.iter().collect();
    sorted.sort_by_key(|entry| entry.1); // drop reverse for the three least common values

    let top_three = &sorted[..3];
    let total: u64 = top_three.iter().map(|&(&val, _)| val).product();
    println!("answer: {total}");
    total
}

fn main() {
    let input = read_input(DAY);
    println!("Day {DAY:02}");
    println!("  part 1: {}", part1(&input));
    println!("  part 2: {}", part2(&input));
}
