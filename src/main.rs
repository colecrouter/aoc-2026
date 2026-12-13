mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
use std::{env, fs, process::ExitCode};

type Solver = fn(&str) -> String;

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [day, part, rest @ ..] = args.as_slice() else {
        return Err(usage());
    };
    let day = day
        .parse::<u8>()
        .ok()
        .filter(|day| (1..=25).contains(day))
        .ok_or_else(usage)?;
    let part = part
        .parse::<u8>()
        .ok()
        .filter(|part| (1..=2).contains(part))
        .ok_or_else(usage)?;
    let path = match rest {
        [] => format!("inputs/day{day:02}.txt"),
        [path] => path.clone(),
        _ => return Err(usage()),
    };

    let solver: Solver = match (day, part) {
        (1, 1) => day01::part1,
        (1, 2) => day01::part2,
        (2, 1) => day02::part1,
        (2, 2) => day02::part2,
        (3, 1) => day03::part1,
        (3, 2) => day03::part2,
        (4, 1) => day04::part1,
        (4, 2) => day04::part2,
        (5, 1) => day05::part1,
        (5, 2) => day05::part2,
        (6, 1) => day06::part1,
        (6, 2) => day06::part2,
        (7, 1) => day07::part1,
        (7, 2) => day07::part2,
        (8, 1) => day08::part1,
        (8, 2) => day08::part2,
        (9, 1) => day09::part1,
        (9, 2) => day09::part2,
        (10, 1) => day10::part1,
        (10, 2) => day10::part2,

        _ => return Err(format!("Day {day:02} is not registered yet")),
    };

    let input =
        fs::read_to_string(&path).map_err(|error| format!("Cannot read {path}: {error}"))?;
    println!("{}", solver(&input.trim()));
    Ok(())
}

fn usage() -> String {
    "Usage: cargo run -- <day 1-25> <part 1-2> [input-file]".into()
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
