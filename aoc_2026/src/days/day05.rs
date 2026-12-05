use aoc_core::AoCResult;
use itertools::Itertools;
use regex::Regex;
use std::collections::HashSet;

aoc_core::make_day!(Day05);

pub fn solve_part1(input: &String) -> AoCResult {
    let btns = get_microwave_buttons(input);
    let mut results = HashSet::new();

    for i in 0..btns.len() {
        for j in 0..btns.len() {
            for k in 0..btns.len() {
                let mut val = 0;
                val = btns[i].press(val);
                results.insert(val);
                val = btns[j].press(val);
                results.insert(val);
                val = btns[k].press(val);
                results.insert(val);
            }
        }
    }

    AoCResult::Num(results.into_iter().sum())
}

pub fn solve_part2(input: &String) -> AoCResult {
    let btns = get_microwave_buttons(input);
    let mut results = HashSet::new();
    results.insert(0);

    let mut number_stack = Vec::<u64>::new();
    number_stack.push(0);

    while !number_stack.is_empty() {
        let val = number_stack.pop().unwrap();
    
        for btn in btns.iter() {
            let new_val = btn.press(val);
            if new_val < 10000 && !results.contains(&new_val) {
                results.insert(new_val);
                number_stack.push(new_val);
            }
        }
    }

    AoCResult::Num(results.into_iter().sum())
}

enum MicrowaveButton {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Oct,
    Bksp
}

impl MicrowaveButton {
    fn press(&self, val: u64) -> u64 {
        match self {
            MicrowaveButton::Append(a) => val * 10 + a,
            MicrowaveButton::Multiply(m) => val * m,
            MicrowaveButton::Divide(d) => val / d,
            MicrowaveButton::Replace(from, to) => {
                let val_str = val.to_string().replace(from, to);
                val_str.parse::<u64>().unwrap_or(0)
            },
            MicrowaveButton::Oct => {
                format!("{:o}", val).parse::<u64>().unwrap()
            },
            MicrowaveButton::Bksp => {
                let mut val_str = val.to_string();
                val_str.pop();
                val_str.parse::<u64>().unwrap_or(0)
            }
        }
    }
}

fn get_microwave_buttons(input: &String) -> Vec::<MicrowaveButton> {
    let re_append = Regex::new(r"\[([0-9]+)\]").unwrap();
    let re_multiply = Regex::new(r"\[\*([0-9]+)\]").unwrap();
    let re_divide = Regex::new(r"\[\/([0-9]+)\]").unwrap();
    let re_replace = Regex::new(r"\[([0-9]+)->([0-9]+)\]").unwrap();

    input
        .trim_end()
        .split(' ')
        .map(|s| {
            if s == "[oct]" {
                MicrowaveButton::Oct
            } else if s == "[bksp]" {
                MicrowaveButton::Bksp
            } else if let Some(m) = re_append.captures(s) {
                MicrowaveButton::Append(m[1].parse::<u64>().unwrap())
            } else if let Some(m) = re_multiply.captures(s) {
                MicrowaveButton::Multiply(m[1].parse::<u64>().unwrap())
            } else if let Some(m) = re_divide.captures(s) {
                MicrowaveButton::Divide(m[1].parse::<u64>().unwrap())
            } else if let Some(m) = re_replace.captures(s) {
                MicrowaveButton::Replace(m[1].to_string(), m[2].to_string())
            } else {
                unreachable!()
            }
        })
        .collect_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        let input = String::from("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 4268);
    }

    #[test]
    fn part2_example1() {
        let input = String::from("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 35332647);
    }
}
