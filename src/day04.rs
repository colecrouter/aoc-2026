pub fn part1(input: &str) -> String {
    let instructions = parse_input(input).unwrap();

    let mut total: u64 = 0;
    for sequence in &instructions {
        let best = find_optimal_sequence(sequence);
        total += best.len() as u64;
    }

    total.to_string()
}

pub fn part2(input: &str) -> String {
    let instructions = parse_input(input)
        .unwrap()
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();

    let best = find_optimal_sequence(&instructions);
    let total = best.len() as u64;

    total.to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl Instruction {
    fn from_char(c: char) -> Result<Self, &'static str> {
        match c {
            'r' => Ok(Instruction::Red),
            'o' => Ok(Instruction::Orange),
            'y' => Ok(Instruction::Yellow),
            'g' => Ok(Instruction::Green),
            'b' => Ok(Instruction::Blue),
            'v' => Ok(Instruction::Violet),
            '?' => Ok(Instruction::Unknown),
            _ => Err("Invalid character"),
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Vec<Instruction>>, &'static str> {
    input
        .lines()
        .map(|line| line.chars().map(Instruction::from_char).collect())
        .collect()
}

fn find_optimal_sequence(instructions: &[Instruction]) -> Vec<Instruction> {
    let mut optimal_sequence = Vec::new();

    // Try shorter repeating patterns, remembering the colour required at each slot.
    for i in (0..instructions.len()).rev() {
        let mut candidate = instructions[0..i + 1].to_vec();
        let mut valid = true;

        for (j, &label_instruction) in instructions.iter().enumerate() {
            let slot = j % candidate.len();

            match (candidate[slot], label_instruction) {
                // If the candidate slot is unknown, fill it with the colour from the instruction.
                // That way, subsequent comparisons won't match any colour mismatch due to unknown slots.
                (Instruction::Unknown, colour) => candidate[slot] = colour,
                (_, Instruction::Unknown) => (),
                (pattern_instruction, colour) => {
                    if pattern_instruction != colour {
                        valid = false;
                        break;
                    }
                }
            }
        }

        if valid {
            optimal_sequence = candidate;
        }
    }

    optimal_sequence
}
