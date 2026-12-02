use std::collections::HashMap;

use aoc_core::AoCResult;
use itertools::Itertools;

aoc_core::make_day!(Day02);

pub fn solve_part1(input: &String) -> AoCResult {
    let mut robot = 'r';
    let mut distance = 0;
    for next_waypoint in input.trim().chars() {
        distance += get_distance_to_waypoint(robot, next_waypoint);
        robot = next_waypoint;
    }

    AoCResult::Num(distance)
}

pub fn solve_part2(input: &String) -> AoCResult {
    let waypoint_counts: HashMap<_,_> = input.trim().chars()
        .counts()
        .into_iter()
        .map(|(k, v)| (k, v as u64))
        .collect();

    let mut robot = 'r';
    let mut max_distance = 0u64;

    // Travel to the next waypoint that would yield the greatest distance (reverse color order),
    // jump between same-colored waypoints as long as possible
    for next_waypoint in "rvbgyo".chars() {
        if let Some(&count) = waypoint_counts.get(&next_waypoint) {
            max_distance += get_distance_to_waypoint(robot, next_waypoint);
            robot = next_waypoint;
            max_distance += (count - 1) * 6;
        }
    }

    AoCResult::Num(max_distance)
}

fn get_distance_to_waypoint(mut robot: char, waypoint: char) -> u64 {
    if waypoint == robot {
        return 6;
    } else {
        let mut distance = 0;
        while robot != waypoint {
            robot = match robot {
                'r' => 'o',
                'o' => 'y',
                'y' => 'g',
                'g' => 'b',
                'b' => 'v',
                'v' => 'r',
                _ => unreachable!()
            };
            distance += 1;
        }
        return distance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        let input = String::from("roygbv");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 11);
    }

    #[test]
    fn part1_example2() {
        let input = String::from("vbgyor");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 30);
    }

    #[test]
    fn part1_example3() {
        let input = String::from("vvvvvv");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 35);
    }

    #[test]
    fn part2_example1() {
        let input = String::from("rybryb");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 32);
    }

    #[test]
    fn part2_example2() {
        let input = String::from("vrvbvg");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 33);
    }

    #[test]
    fn part2_example3() {
        let input = String::from("groovyyoyo");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 55);
    }

    #[test]
    fn part2_example4() {
        let input = String::from("roygbvroygbvroygbv");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 103);
    }
}
