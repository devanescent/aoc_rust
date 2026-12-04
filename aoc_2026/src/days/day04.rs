use std::collections::HashMap;

use aoc_core::AoCResult;
use itertools::Itertools;

aoc_core::make_day!(Day04);

pub fn solve_part1(input: &String) -> AoCResult {
    let barcode_patterns = input.trim_end()
        .lines()
        .map(|bc| bc.trim_matches('?'))
        .collect_vec();

    let mut instr_count: u64 = 0;
    for p in barcode_patterns {
        if p.is_empty() {
            instr_count += 1;
        } else {
            let mut try_length = 1;
            loop {
                // Positions of different colors modulo the pattern length must not overlap
                let mut color_pos = HashMap::new();
                let mut mismatch = false;

                for (i, color) in p.char_indices() {
                    if color == '?' { continue; }

                    let pattern_color_index = i % try_length;
                    if let Some(&prev_color) = color_pos.get(&pattern_color_index) {
                        if prev_color != color {
                            // Color would overlap with another for a pattern of the current length: try again with increased pattern length
                            mismatch = true;
                            break;
                        }
                    } else {
                        color_pos.insert(pattern_color_index, color);
                    }
                }
                
                if mismatch {
                    try_length += 1;
                } else {
                    instr_count += try_length as u64;
                    break;
                }
            }
        }

    }

    AoCResult::Num(instr_count)
}

pub fn solve_part2(input: &String) -> AoCResult {
    solve_part1(&input.replace("\r\n", ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        let input = String::from("rgbrgbrgbr");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 3);
    }

    #[test]
    fn part1_example2() {
        let input = String::from("?rv");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 2);
    }

    #[test]
    fn part1_example3() {
        let input = String::from("o??v???y");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 5);
    }

    #[test]
    fn part1_example4() {
        let input = String::from("??bg?v??");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 4);
    }

    #[test]
    fn part1_example5() {
        let input = String::from("??b?????");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 1);
    }

    #[test]
    fn part1_example6() {
        let input = String::from("???");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 1);
    }

    #[test]
    fn part1_example7() {
        let input = String::from("b?b");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 1);
    }

    #[test]
    fn part2_example1() {
        let input = String::from("rro??\r\n?g\r\n?g???\r\n??r?????\r\n??g?\r\n??\r\nyy?v?o\r\n???v\r\nb?g??\r\n?y??v?or\r\n????r?o\r\n??\r\n?????\r\n?r??v?r");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 16);
    }
}
