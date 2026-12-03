use aoc_core::AoCResult;
use itertools::Itertools;
use std::cmp::min;

aoc_core::make_day!(Day03);

pub fn solve_part1(input: &String) -> AoCResult {
    AoCResult::Num(count_squares(input, false))
}

pub fn solve_part2(input: &String) -> AoCResult {
    AoCResult::Num(count_squares(input, true))
}

fn count_squares(input: &String, rotate: bool) -> u64 {
    let map = input.trim_end()
        .lines()
        .map(|l| l.as_bytes())
        .collect_vec();

    let map_width = map[0].len();
    let map_height = map.len();

    let tree = b"#"[0];
    let mut squares = 0;

    for y in 0..map_height {
        for x in 0..map_width {
            // Top-left corner:
            if map[y][x] == tree {
                for square_size in 2..=min(map_height, map_width) {
                    let mut dx: usize = square_size - 1;
                    let mut dy: usize = 0;

                    while dx >= 1 && x >= dy {
                        // Top-right corner:
                        if let Some(row) = map.get(y + dy) && row.get(x + dx).unwrap_or(&0) == &tree {
                            // Bottom-right corner:
                            if let Some(row) = map.get(y + dy + dx) && row.get(x + dx - dy).unwrap_or(&0) == &tree {
                                // Bottom-left corner:
                                if let Some(row) = map.get(y + dx) && row.get(x - dy).unwrap_or(&0) == &tree {
                                    squares += 1;
                                }
                            }
                        }

                        if rotate {
                            // rotate around top-left corner:
                            dx -= 1;
                            dy += 1;
                        } else {
                            break;
                        }
                    }
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        let input = String::from(".#..#\r\n.....\r\n.....\r\n.#..#\r\n.....");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 1);
    }

    #[test]
    fn part1_example2() {
        let input = String::from("#.###\r\n.##.#\r\n##.##\r\n.#.#.\r\n.##.#");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 1);
    }

    #[test]
    fn part1_example3() {
        let input = String::from("#...#\r\n.....\r\n..#.#\r\n.....\r\n#.#.#");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 2);
    }

    #[test]
    fn part1_example4() {
        let input = String::from(".##..\r\n.##.#\r\n.....\r\n#.##.\r\n..##.");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 2);
    }

    #[test]
    fn part1_example5() {
        let input = String::from("#.#.#\r\n.....\r\n#.#.#\r\n.....\r\n#.#.#");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 5);
    }

    #[test]
    fn part1_example6() {
        let input = String::from("#####\r\n#####\r\n#####\r\n#####\r\n#####");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 30);
    }

    #[test]
    fn part2_example1() {
        let input = String::from(".#...\r\n....#\r\n.....\r\n#....\r\n...#.");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 1);
    }

    #[test]
    fn part2_example2() {
        let input = String::from("#..#..#\r\n.......\r\n.......\r\n#..#..#\r\n.......\r\n.......\r\n#..#..#");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 6);
    }

    #[test]
    fn part2_example3() {
        let input = String::from("#.###\r\n.##.#\r\n##.##\r\n.#.#.\r\n.##.#");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 5);
    }

    #[test]
    fn part2_example4() {
        let input = String::from("#######\r\n#######\r\n#######\r\n#######\r\n#######\r\n#######\r\n#######");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 196);
    }
}
