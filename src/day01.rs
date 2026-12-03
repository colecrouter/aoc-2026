use std::{collections::HashMap, num::ParseIntError};

pub fn part1(input: &str) -> String {
    let numbers = parse_numbers(input).unwrap();
    let sorted = group_and_sort(numbers);
    let mut reversed = sorted;
    reversed.reverse(); // Reverse to get in descending order of frequency

    let top_three = reversed.into_iter().take(3);
    let product = product_from_iter(top_three);

    product.to_string()
}

pub fn part2(input: &str) -> String {
    let numbers = parse_numbers(input).unwrap();
    let sorted = group_and_sort(numbers);
    let bottom_three = sorted.into_iter().take(3);
    let product = product_from_iter(bottom_three);

    product.to_string()
}

/// Parses newline-separated numbers from the input string into a vector of u16.
fn parse_numbers(input: &str) -> Result<Vec<u16>, ParseIntError> {
    let lines = input.lines();
    let parsed = lines
        .map(|s| s.parse::<u16>())
        .collect::<Result<Vec<_>, _>>()?;

    Ok(parsed)
}

/// Groups the numbers by their frequency and returns a vector of numbers sorted by frequency in ascending order.
fn group_and_sort(numbers: Vec<u16>) -> Vec<u16> {
    let mut grouped: HashMap<u16, u16> = HashMap::new();
    for number in numbers {
        // If exists, increment, otherwise insert with 1.
        grouped.entry(number).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut sorted = grouped.into_iter().collect::<Vec<_>>();
    sorted.sort_unstable_by_key(|&(id, count)| (count, id));

    let ids = sorted.into_iter().map(|(id, _)| id).collect::<Vec<_>>();

    ids
}

fn product_from_iter(numbers: impl Iterator<Item = u16>) -> u64 {
    // Cast to u64 to avoid expected overflow; our AoC input is expected to produce a number within 32-bit range
    numbers.fold(1, |acc, x| acc * (x as u64))
}
