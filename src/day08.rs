use std::{collections::HashMap, num::ParseIntError, str::FromStr};

pub fn part1(input: &str) -> String {
    let params = parse_input(input).unwrap();

    // Rather than building out the full password, let's use heuristics to determine the result.
    // We can do this because the sequence lengths are deterministic.
    // If we know which sequences we need, we can recursively compute only those sequences and avoid building the entire password.
    build_password(&params.seed, params.start - 1, params.length)
}

pub fn part2(input: &str) -> String {
    let params = parse_input(input).unwrap();
    build_password(
        &params.seed,
        100_000_000_000_000 + params.start - 1,
        params.length,
    )
}

struct PasswordParameters {
    seed: String,
    length: usize,
    start: usize,
}

#[derive(Debug)]
enum ParseError {
    InvalidFormat,
    MissingField(&'static str),
    InvalidField(String),
    ParseIntError(ParseIntError),
}

impl FromStr for PasswordParameters {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, ParseError> {
        let mut seed = None;
        let mut length = None;
        let mut start = None;

        let parts = s
            .lines()
            .map(|l| l.split_once(":").map(|(k, v)| (k.trim(), v.trim())));
        for stuff in parts {
            let Some((key, value)) = stuff else {
                return Err(ParseError::InvalidFormat);
            };

            match key.to_lowercase().as_str() {
                "seed" => seed = Some(value.to_string()),
                "password length" => length = value.parse().map_err(ParseError::ParseIntError).ok(),
                "password start" => start = value.parse().map_err(ParseError::ParseIntError).ok(),
                k => return Err(ParseError::InvalidField(k.to_string())),
            }
        }

        Ok(PasswordParameters {
            seed: seed.ok_or(ParseError::MissingField("seed"))?,
            length: length.ok_or(ParseError::MissingField("password length"))?,
            start: start.ok_or(ParseError::MissingField("password start"))?,
        })
    }
}

fn parse_input(input: &str) -> Result<PasswordParameters, ParseError> {
    input.parse()
}

/// Given a position relative to the end of the seed, return
/// (step number minus one, offset within that step's block).
fn block_at(n: usize) -> (usize, usize) {
    let n = n as u128;
    let r = ((8 * n + 1).isqrt() - 1) / 2;
    let offset = n - r * (r + 1) / 2;

    (r as usize, offset as usize)
}

/// Given a position in the password sequence, compute the corresponding index in the seed.
/// Uses a cache to avoid recomputing previously seen positions.
fn seed_index(seed_len: usize, position: usize, cache: &mut HashMap<usize, usize>) -> usize {
    if position < seed_len {
        return position;
    }
    if let Some(&index) = cache.get(&position) {
        return index;
    }

    let (r, offset) = block_at(position - seed_len);
    let index = seed_index(seed_len, 2 * r - offset, cache);
    cache.insert(position, index);
    index
}

fn build_password(seed: &str, start: usize, length: usize) -> String {
    let seed: Vec<char> = seed.chars().collect();
    let seed_len = seed.len();
    assert!(seed_len >= 2, "seed must contain at least two characters");

    let stop = start.checked_add(length).expect("range overflows usize");
    let mut cache = HashMap::new();
    let mut password = String::new();
    let mut pos = start;

    while pos < stop && pos < seed_len {
        password.push(seed[pos]);
        pos += 1;
    }

    if pos == stop {
        return password;
    }

    let (mut r, mut offset) = block_at(pos - seed_len);

    while pos < stop {
        let count = (stop - pos).min(r + 1 - offset);
        let source = 2 * r - offset;

        for j in 0..count {
            let index = seed_index(seed_len, source - j, &mut cache);
            password.push(seed[index]);
        }

        pos += count;
        r += 1;
        offset = 0;
    }

    password
}
