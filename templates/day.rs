use advent_of_code_2026::read_input;

const DAY: u8 = {{DAY}};

fn part1(input: &str) -> u64 {
    let _ = input;
    todo!()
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

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    #[ignore = "fill in the example and expected value"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "fill in the example and expected value"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
