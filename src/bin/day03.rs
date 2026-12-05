use advent_of_code_2026::read_input;

const DAY: u8 = 3;

fn find_tree_dists_row(row: &Vec<char>, start: usize) -> Vec<usize> {
    let mut out: Vec<usize> = vec![];
    for i in start + 1..row.len() {
        if row[i] == '#' {
            out.push(i - start);
        }
    }
    out
}

fn is_square(matrix: &Vec<Vec<char>>, r: usize, c: usize, dist: usize) -> bool {
    // check distance doesn't push off board
    if matrix.len() <= (r + dist).try_into().unwrap() {
        return false;
    }
    if matrix[r].len() <= (c + dist).try_into().unwrap() {
        return false;
    }
    let x_y = matrix[r][c];
    let x_yd = matrix[r][c + dist];
    let xd_yd = matrix[r + dist][c + dist];
    let xd_y = matrix[r + dist][c];
    if x_y == '#' && x_yd == '#' && xd_yd == '#' && xd_y == '#' {
        return true;
    }
    return false;
}

fn part1(input: &str) -> u64 {
    let matrix: Vec<Vec<char>> = input
        .lines()
        .filter(|line| !line.trim().is_empty()) // Skip blank lines
        .map(|line| line.chars().collect())
        .collect();

    let mut box_count: u64 = 0;
    for r in 0..matrix.len() {
        for c in 0..matrix[r].len() {
            let val = matrix[r][c];
            if val == '#' {
                let trees_dists = find_tree_dists_row(&matrix[r], c.try_into().unwrap());
                for dist in trees_dists {
                    if is_square(&matrix, r, c, dist) {
                        box_count += 1;
                    }
                }
            }
        }
    }
    println!("Found {box_count} tree boxes.");
    return box_count;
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
