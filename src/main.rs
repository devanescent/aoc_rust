use std::fs;
use chrono::Datelike;
use clap::Parser;
use inquire::{DateSelect, Select};
use aoc_core::AoCResult;

#[derive(Parser)]
struct Args {
    #[arg(value_parser = validate_year, conflicts_with = "interactive", required_if_eq("interactive", "false"))]
    year: Option<u16>,

    #[arg(value_parser = validate_day, required_if_eq("interactive", "false"))]
    day: Option<u8>,

    #[arg(default_value = "1", value_parser = validate_part, required_if_eq("interactive", "false"))]
    part: Option<u8>,

    #[arg(short = 'i', exclusive = true, help = "Interactive mode")]
    interactive: bool,
}

struct SolutionSelection
{
    year: u16,
    day: u8,
    part: u8
}

fn validate_year(input: &str) -> Result<u16, String> {
    let err_msg = "Valid years: 2019, 2025".to_string();
    let year: u16 = input.parse().map_err(|_| &err_msg)?;
    if year == 2019 || year == 2025 || year == 2026 {
         Ok(year)
    } else {
        Err(err_msg)
    }
}

fn validate_day(input: &str) -> Result<u8, String> {
    let err_msg = "Day must be between 01 and 25".to_string();
    let day: u8 = input.parse().map_err(|_| &err_msg)?;
    if day >= 1 && day <= 25 {
        Ok(day)
    } else {
        Err(err_msg)
    }
}

fn validate_part(input: &str) -> Result<u8, String> {
    let err_msg = "Part must be 1 or 2".to_string();
    let part: u8 = input.parse().map_err(|_| &err_msg)?;
    if part == 1 || part == 2 {
        Ok(part)
    } else {
        Err(err_msg)
    }
}

fn process_args() -> Result<SolutionSelection, String> {
    let args = Args::parse();

    if let Some(year) = args.year && let Some(day) = args.day && let Some(part) = args.part {
        Ok(SolutionSelection{ year, day, part })
    } else if args.interactive {
        let year: u16 = Select::new("Select a year", vec![2019, 2025, 2026])
            .prompt()
            .map_err(|_| "No year selected".to_string())?;

        let max_day_count = match year {
            2019 => 25,
            _ => 12
        };

        let date = DateSelect::new("Select a day")
            .with_default(chrono::NaiveDate::from_ymd_opt(year.into(), 12, 1).unwrap())
            .with_min_date(chrono::NaiveDate::from_ymd_opt(year.into(), 12, 1).unwrap())
            .with_max_date(chrono::NaiveDate::from_ymd_opt(year.into(), 12, max_day_count).unwrap())
            .with_formatter(&|d| format!("Day {}", d.day()) )
            .prompt()
            .map_err(|_| "No day selected".to_string())?;

        let day = u8::try_from(date.day()).unwrap();
        let part: u8 = Select::new("Which part?", vec![1, 2])
            .with_formatter(&|p| format!("Part {}", p) )
            .prompt()
            .map_err(|_| "No part selected".to_string())?;

       Ok(SolutionSelection{ year, day, part })
    } else {
        Err("Invalid / missing arguments".to_string())
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("No file 'input.txt' found in project directory");
    
    let selected_solution = process_args();
    match selected_solution {
        Ok(selection) => {
            let res = match selection.year {
                2019 => aoc_2019::solve(selection.day, selection.part, &input),
                2025 => aoc_2025::solve(selection.day, selection.part, &input),
                2026 => aoc_2026::solve(selection.day, selection.part, &input),
                y => unreachable!("{} is not a valid year", y)
            };

            match res {
                AoCResult::Num(_) | AoCResult::Str(_) | AoCResult::PrintedToConsole => {
                    println!("Day {:02} (part {}): {}", selection.day, selection.part, res)
                }
                _ => println!("Error: {}", res),
            };
        },
        Err(msg) => {
            println!("Error: {}", msg)
        }
    }
}
