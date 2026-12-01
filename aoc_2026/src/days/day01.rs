use std::collections::HashMap;

use aoc_core::AoCResult;
use itertools::Itertools;

aoc_core::make_day!(Day01);

pub fn solve_part1(input: &String) -> AoCResult {
    AoCResult::Num(count_ids(input, SortOrder::Desc))
}

pub fn solve_part2(input: &String) -> AoCResult {
    AoCResult::Num(count_ids(input, SortOrder::Asc))
}

#[derive(PartialEq)]
enum SortOrder {
    Asc,
    Desc
}

fn count_ids(input: &String, sort: SortOrder) -> u64 {
    let id_counts= input
        .trim_end()
        .lines()
        .map(|id| id.parse::<u64>().unwrap())
        .fold(HashMap::new(), |mut counts, id| {
            counts.entry(id).and_modify(|e| *e += 1).or_insert(1);
            counts
        });

    id_counts
        .into_iter()
        .sorted_by(|(_, v1), (_, v2)| if sort == SortOrder::Asc { v1.cmp(v2) } else { v2.cmp(v1) })
        .take(3)
        .map(|(k, _)| k)
        .fold(1u64, |acc, x| acc * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        let input = String::from("57\r\n57\r\n55\r\n57\r\n76\r\n78\r\n57\r\n45\r\n43\r\n78\r\n43\r\n76\r\n43\r\n78\r\n57\r\n45\r\n57\r\n76\r\n43\r\n43\r\n76");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 186276);
    }

    #[test]
    fn part2_example1() {
        let input = String::from("57\r\n57\r\n55\r\n57\r\n76\r\n78\r\n57\r\n45\r\n43\r\n78\r\n43\r\n76\r\n43\r\n78\r\n57\r\n45\r\n57\r\n76\r\n43\r\n43\r\n76");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 193050);
    }
}
