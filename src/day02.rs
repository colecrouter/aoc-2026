pub fn part1(input: &str) -> String {
    let instructions = parse_input(input);

    let mut total_distance = 0;
    let mut prev = Checkpoint::Red;
    for checkpoint in instructions {
        let checkpoint = checkpoint.unwrap();
        total_distance += distance_to_colour(prev, checkpoint) as u32;
        prev = checkpoint;
    }

    total_distance.to_string()
}

pub fn part2(input: &str) -> String {
    let instructions = parse_input(input);

    // Build counts for each checkpoint type
    let mut ledger: [u16; 6] = [0; 6];
    for checkpoint in instructions {
        let checkpoint = checkpoint.unwrap();
        // Copy the checkpoint here, since we don't want the ledger to hold references to the original vector elements
        ledger[checkpoint.index() as usize] += 1;
    }

    // Longest path is RRRRR VVVVVV BBBBB...
    // —always translates to: Red -> Violet -> Blue -> Green -> Yellow -> Orange
    let longest_path_order = Checkpoint::ALL
        .iter()
        .take(1) // Start with red
        .chain(Checkpoint::ALL.iter().skip(1).rev()); // Then do the rest in reverse minus red

    // Since we know the solution is a grouped repetition, don't bother iterating over each instruction.
    // Instead, iterate over the optimal order (6 length) & add entire blocks at once.
    let mut output = String::new();
    for checkpoint in longest_path_order {
        // If checkout exists in the ledger, get the count.
        let count = ledger[checkpoint.index() as usize];
        // Build the entire block and append it to the output string.
        output.push_str(&checkpoint.to_char().to_string().repeat(count as usize));
    }

    part1(&output)
}

#[derive(Eq, PartialEq, Hash, Debug, Copy, Clone)]
enum Checkpoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Checkpoint {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    fn index(self) -> u8 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn to_char(self) -> char {
        match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
        }
    }
}

impl TryFrom<char> for Checkpoint {
    type Error = &'static str;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Checkpoint::Red),
            'o' => Ok(Checkpoint::Orange),
            'y' => Ok(Checkpoint::Yellow),
            'g' => Ok(Checkpoint::Green),
            'b' => Ok(Checkpoint::Blue),
            'v' => Ok(Checkpoint::Violet),
            _ => Err("Invalid checkpoint character"),
        }
    }
}

fn parse_input(input: &str) -> impl Iterator<Item = Result<Checkpoint, &'static str>> {
    input.chars().map(|c| Checkpoint::try_from(c))
}

/// Calculates the distance between two checkpoints in the color order.
/// The order is Red -> Orange -> Yellow -> Green -> Blue -> Violet.
/// Distance wraps around from Violet to Red if necessary.
fn distance_to_colour(curr: Checkpoint, next: Checkpoint) -> u8 {
    (next.index() + 5 - curr.index()) % 6 + 1
}
