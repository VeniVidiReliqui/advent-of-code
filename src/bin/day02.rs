use advent_of_code_2026::read_input;
use std::collections::HashMap;

const DAY: u8 = 2;

fn part1(input: &str) -> u64 {
    let distances = HashMap::from([
        (
            'r',
            HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]),
        ),
        (
            'o',
            HashMap::from([('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4)]),
        ),
        (
            'y',
            HashMap::from([('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3)]),
        ),
        (
            'g',
            HashMap::from([('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2)]),
        ),
        (
            'b',
            HashMap::from([('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1)]),
        ),
        (
            'v',
            HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]),
        ),
    ]);

    let program: Vec<_> = input.trim().chars().collect();
    let mut pos: char = 'r';
    let mut distance: u64 = 0;
    for next in program {
        distance += distances[&pos][&next];
        pos = next
    }
    distance
}

fn part2(input: &str) -> u64 {
    let _ = input;
    todo!()
}

fn main() {
    let input = read_input(DAY);
    println!("Day {DAY:02}");
    println!("  part 1: {}", part1(&input));
    println!("  part 2: {}", part2(&input));
}
