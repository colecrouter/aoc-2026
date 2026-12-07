use std::collections::{HashSet, VecDeque};

pub fn part1(input: &str) -> String {
    let operations = parse_input(input).unwrap();

    let mut unique_numbers = HashSet::new();
    explore_iterative(0, &operations, &mut unique_numbers, &|presses, _| {
        presses < &3
    })
    .unwrap();

    // Get sum of all unique values
    unique_numbers
        .into_iter()
        .reduce(|a, b| a + b)
        .unwrap()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let operations = parse_input(input).unwrap();

    let mut unique_numbers = HashSet::new();
    explore_iterative(0, &operations, &mut unique_numbers, &|_, value| {
        value <= &9999
    })
    .unwrap();

    // Get sum of all unique values
    unique_numbers
        .into_iter()
        .filter(|n| *n <= 9999)
        .reduce(|a, b| a + b)
        .unwrap()
        .to_string()
}

#[derive(Debug)]
enum Operation {
    Add(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

impl Operation {
    pub fn from_str(s: &str) -> Result<Self, ParseError> {
        match s {
            s if s.starts_with("*") => Ok(Operation::Mul(
                s[1..].parse().map_err(|_| ParseError::ParseIntError)?,
            )),
            s if s.starts_with("/") => Ok(Operation::Div(
                s[1..].parse().map_err(|_| ParseError::ParseIntError)?,
            )),
            s if s.contains("->") => {
                let parts = s.split("->").collect::<Vec<&str>>();
                if parts.len() != 2 {
                    return Err(ParseError::InvalidOperation);
                }
                let from = parts[0].parse().map_err(|_| ParseError::ParseIntError)?;
                let to = parts[1].parse().map_err(|_| ParseError::ParseIntError)?;
                Ok(Operation::Replace(from, to))
            }
            s if s.parse::<u8>().is_ok() => Ok(Operation::Add(
                s.parse().map_err(|_| ParseError::ParseIntError)?,
            )),
            "oct" => Ok(Operation::Oct),
            "bksp" => Ok(Operation::Bksp),
            _ => Err(ParseError::InvalidOperation),
        }
    }

    pub fn apply(&self, number_on_screen: u64) -> Result<u64, ParseError> {
        // Create a mutable copy of the number on screen to apply operations to
        let mut number_on_screen = number_on_screen;

        match self {
            Operation::Add(x) => number_on_screen = number_on_screen * 10 + *x,
            Operation::Mul(x) => number_on_screen *= *x,
            Operation::Div(x) => number_on_screen /= *x,
            Operation::Replace(from, to) => {
                // Assuming single-digit values
                let from_str = from
                    .to_string()
                    .chars()
                    .next()
                    .ok_or(ParseError::InvalidOperation)?;
                let to_str = to
                    .to_string()
                    .chars()
                    .next()
                    .ok_or(ParseError::InvalidOperation)?;

                number_on_screen = number_on_screen
                    .to_string()
                    .chars()
                    .map(|c| if c == from_str { to_str } else { c })
                    .collect::<String>()
                    .parse::<u64>()
                    .map_err(|_| ParseError::ParseIntError)?;
            }
            Operation::Oct => {
                number_on_screen = format!("{:o}", number_on_screen)
                    .parse()
                    .map_err(|_| ParseError::ParseIntError)?
            }
            Operation::Bksp => {
                let mut digits = number_on_screen.to_string();
                digits.pop();
                number_on_screen = if digits.is_empty() {
                    0
                } else {
                    digits.parse().unwrap()
                };
            }
        }

        Ok(number_on_screen)
    }
}

#[derive(Debug)]
enum ParseError {
    InvalidOperation,
    ParseIntError,
}

fn parse_input(input: &str) -> Result<Vec<Operation>, ParseError> {
    input
        .replace("[", "")
        .replace("]", "")
        .split_ascii_whitespace()
        .map(Operation::from_str)
        .collect::<Result<Vec<Operation>, ParseError>>()
}

/// A predicate function type that indicates the current number of presses
/// and the current number on screen, and returns a boolean indicating
/// whether to continue exploring this path.
type Predicate = dyn Fn(&u16, &u64) -> bool;

fn explore_iterative(
    number_on_screen: u64,
    operations: &[Operation],
    unique_numbers: &mut HashSet<u64>,
    predicate: &Predicate,
) -> Result<(), ParseError> {
    let mut queue = VecDeque::new();

    unique_numbers.insert(number_on_screen);
    queue.push_back((number_on_screen, 0u16));
    // let mut current_operations: Vec<&Operation> = Vec::new();

    while let Some((number, presses)) = queue.pop_front() {
        if !predicate(&presses, &number) {
            continue;
        }

        for op in operations.iter().rev() {
            let next = op.apply(number)?;
            if unique_numbers.insert(next) {
                queue.push_back((next, presses + 1));
            }
            // current_operations.push(op);
            // current_operations.pop();
        }
    }
    Ok(())
}
