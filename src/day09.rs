use std::{fmt::Debug, str::FromStr};

pub fn part1(input: &str) -> String {
    let mut grid = parse_input(input).unwrap();

    loop {
        let mut cloned = grid.clone();
        solve_iteration(&mut cloned);

        // Prevent infinite loop
        let changed = cloned != grid;
        if !changed {
            break;
        }

        // Reassign before I forget
        grid = cloned;

        // Check if solved
        if !grid.iter().any(|row| row.contains(&Trace::Damaged)) {
            break;
        }
    }

    // Print out grid
    for row in &grid {
        for cell in row {
            print!("{:?}", cell);
        }
        println!();
    }

    // Return the final score of the grid
    score_grid(&grid).to_string()
}

/// Repair damaged traces into a single circuit and return its print-time score.
pub fn part2(input: &str) -> String {
    let grid = parse_input(input).unwrap();
    let candidates = grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|trace| match trace {
                    Trace::Damaged => TRACE_SHAPES.to_vec(),
                    _ => vec![*trace],
                })
                .collect()
        })
        .collect();
    let solved = solve_circuit(candidates).expect("No single connected circuit exists");
    score_grid(&solved).to_string()
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum CornerTrace {
    F,
    Seven,
    L,
    J,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    Corner(CornerTrace),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

const DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];

const TRACE_SHAPES: [Trace; 6] = [
    Trace::Vertical,
    Trace::Horizontal,
    Trace::Corner(CornerTrace::F),
    Trace::Corner(CornerTrace::Seven),
    Trace::Corner(CornerTrace::L),
    Trace::Corner(CornerTrace::J),
];

impl Direction {
    fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug)]
enum ParseError {
    InvalidChar,
}

impl Trace {
    fn connects_to(&self, direction: Direction) -> bool {
        match direction {
            Direction::Up => {
                matches!(
                    self,
                    Trace::Vertical | Trace::Corner(CornerTrace::L | CornerTrace::J)
                )
            }
            Direction::Down => {
                matches!(
                    self,
                    Trace::Vertical | Trace::Corner(CornerTrace::F | CornerTrace::Seven)
                )
            }
            Direction::Left => matches!(
                self,
                Trace::Horizontal | Trace::Corner(CornerTrace::Seven | CornerTrace::J)
            ),
            Direction::Right => matches!(
                self,
                Trace::Horizontal | Trace::Corner(CornerTrace::F | CornerTrace::L)
            ),
        }
    }
}

fn neighbor_position<T>(
    grid: &[Vec<T>],
    row: usize,
    col: usize,
    direction: Direction,
) -> Option<(usize, usize)> {
    let (row, col) = match direction {
        Direction::Up => (row.checked_sub(1)?, col),
        Direction::Down => (row.checked_add(1)?, col),
        Direction::Left => (row, col.checked_sub(1)?),
        Direction::Right => (row, col.checked_add(1)?),
    };
    grid.get(row)?.get(col)?;
    Some((row, col))
}

fn neighbor<T>(grid: &[Vec<T>], row: usize, col: usize, direction: Direction) -> Option<&T> {
    let (row, col) = neighbor_position(grid, row, col, direction)?;
    Some(&grid[row][col])
}

impl FromStr for CornerTrace {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "F" => Ok(CornerTrace::F),
            "7" => Ok(CornerTrace::Seven),
            "L" => Ok(CornerTrace::L),
            "J" => Ok(CornerTrace::J),
            _ => Err(ParseError::InvalidChar),
        }
    }
}

impl FromStr for Trace {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "#" => Ok(Trace::Obstruction),
            "." => Ok(Trace::Damaged),
            "|" => Ok(Trace::Vertical),
            "-" => Ok(Trace::Horizontal),
            "F" | "7" | "L" | "J" => Ok(Trace::Corner(s.parse()?)),
            _ => Err(ParseError::InvalidChar),
        }
    }
}

impl Debug for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trace::Obstruction => write!(f, "#"),
            Trace::Damaged => write!(f, "."),
            Trace::Vertical => write!(f, "|"),
            Trace::Horizontal => write!(f, "-"),
            Trace::Corner(corner) => write!(f, "{:?}", corner),
        }
    }
}

impl Debug for CornerTrace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CornerTrace::F => write!(f, "F"),
            CornerTrace::Seven => write!(f, "7"),
            CornerTrace::L => write!(f, "L"),
            CornerTrace::J => write!(f, "J"),
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Vec<Trace>>, ParseError> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c.to_string().parse()).collect())
        .collect()
}

fn solve_iteration(grid: &mut [Vec<Trace>]) {
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid[row_idx].len() {
            // Only care about damaged cells
            if !matches!(grid[row_idx][col_idx], Trace::Damaged) {
                continue;
            }

            let mut candidates = TRACE_SHAPES.into_iter().filter(|candidate| {
                DIRECTIONS.into_iter().all(|direction| {
                    match neighbor(grid, row_idx, col_idx, direction) {
                        Some(Trace::Damaged) => true,
                        Some(trace) => {
                            candidate.connects_to(direction)
                                == trace.connects_to(direction.opposite())
                        }
                        None => !candidate.connects_to(direction),
                    }
                })
            });

            let candidate = candidates
                .next()
                .unwrap_or_else(|| panic!("No valid trace at row {row_idx}, column {col_idx}"));
            if candidates.next().is_none() {
                grid[row_idx][col_idx] = candidate;
            }
        }
    }
}

/// Propagate local constraints, then backtrack until all traces form one loop.
fn solve_circuit(mut candidates: Vec<Vec<Vec<Trace>>>) -> Option<Vec<Vec<Trace>>> {
    loop {
        let mut changed = false;
        for row in 0..candidates.len() {
            for col in 0..candidates[row].len() {
                let remaining: Vec<_> = candidates[row][col]
                    .iter()
                    .copied()
                    .filter(|candidate| {
                        DIRECTIONS.into_iter().all(|direction| {
                            match neighbor(&candidates, row, col, direction) {
                                Some(neighbors) => neighbors.iter().any(|trace| {
                                    candidate.connects_to(direction)
                                        == trace.connects_to(direction.opposite())
                                }),
                                None => !candidate.connects_to(direction),
                            }
                        })
                    })
                    .collect();
                if remaining.is_empty() {
                    return None;
                }
                if remaining.len() != candidates[row][col].len() {
                    candidates[row][col] = remaining;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    if has_separate_loop(&candidates) {
        return None;
    }

    let unresolved = candidates
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .filter(|(_, shapes)| shapes.len() > 1)
                .map(move |(col, shapes)| (row, col, shapes.len()))
        })
        .min_by_key(|&(_, _, count)| count);

    if let Some((row, col, _)) = unresolved {
        for trace in candidates[row][col].iter().copied() {
            let mut branch = candidates.clone();
            branch[row][col] = vec![trace];
            if let Some(solved) = solve_circuit(branch) {
                return Some(solved);
            }
        }
        None
    } else {
        if !candidates
            .iter()
            .flatten()
            .any(|shapes| shapes[0] != Trace::Obstruction)
        {
            return None;
        }
        Some(
            candidates
                .into_iter()
                .map(|row| row.into_iter().map(|shapes| shapes[0]).collect())
                .collect(),
        )
    }
}

// Local constraints must already be propagated before checking fixed components.
fn has_separate_loop(candidates: &[Vec<Vec<Trace>>]) -> bool {
    let trace_count = candidates
        .iter()
        .flatten()
        .filter(|shapes| shapes.as_slice() != [Trace::Obstruction])
        .count();
    let mut visited: Vec<Vec<bool>> = candidates
        .iter()
        .map(|row| vec![false; row.len()])
        .collect();

    for (row, cells) in candidates.iter().enumerate() {
        for (col, shapes) in cells.iter().enumerate() {
            if visited[row][col] || shapes.len() != 1 || shapes[0] == Trace::Obstruction {
                continue;
            }
            let mut stack = vec![(row, col)];
            visited[row][col] = true;
            let mut size = 0;
            let mut closed = true;
            while let Some((row, col)) = stack.pop() {
                size += 1;
                for direction in DIRECTIONS {
                    if !candidates[row][col][0].connects_to(direction) {
                        continue;
                    }
                    let Some((next_row, next_col)) =
                        neighbor_position(candidates, row, col, direction)
                    else {
                        return true;
                    };
                    if candidates[next_row][next_col].len() != 1 {
                        closed = false;
                    } else if !visited[next_row][next_col] {
                        visited[next_row][next_col] = true;
                        stack.push((next_row, next_col));
                    }
                }
            }
            // A closed component has no free connections to reach other traces.
            if closed && size != trace_count {
                return true;
            }
        }
    }
    false
}

/// Score the grid based on whatever nonsense heuristic this is:
///
/// - `|` takes 2 microseconds to print.
/// - `-` takes 3 microseconds to print.
/// - `F` takes 5 microseconds to print.
/// - `7` takes 7 microseconds to print.
/// - `L` takes 11 microseconds to print.
/// - `J` takes 13 microseconds to print.
///
/// However, these are only the base print times; to find the actual print time of a tile, you need to multiply the base print time by the tile's position factor. The position factor starts at 1; it goes up by 1 for each tile between this tile and the top edge of the board, and it goes up by 1000 for each tile between this tile and the left edge of the board.
///
/// So, the print time of a tile in the top-left corner would be multiplied by a position factor of 1 (1 + 0 + 0), whereas the print time of a tile in the bottom-right corner of a board which is 26 tiles tall and 3 tiles wide would be multiplied by a position factor of 2026 (1 + 25 + 2000). (If that bottom-right tile were a J shape, it would take a total of 26338 microseconds (13 * 2026) to print that one trace.)
fn score_grid(grid: &[Vec<Trace>]) -> u64 {
    let mut score = 0;
    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, trace) in row.iter().enumerate() {
            let base_time = match trace {
                Trace::Vertical => 2,
                Trace::Horizontal => 3,
                Trace::Corner(CornerTrace::F) => 5,
                Trace::Corner(CornerTrace::Seven) => 7,
                Trace::Corner(CornerTrace::L) => 11,
                Trace::Corner(CornerTrace::J) => 13,
                _ => 0,
            };
            let position_factor = 1 + row_idx as u64 + col_idx as u64 * 1000;
            score += base_time * position_factor;
        }
    }
    score
}
