use std::{collections::HashMap, fmt::Display, str::FromStr};

pub fn part1(input: &str) -> String {
    let instructions = parse_input(input).unwrap();

    let matrix = Matrix::new(instructions);

    let shovel_location = matrix.solve(&Location::Shovel).unwrap();

    let output = format!("{},{}", shovel_location.x, shovel_location.y);

    output
}

pub fn part2(input: &str) -> String {
    let instructions = parse_input(input).unwrap();

    let matrix = Matrix::new(instructions);

    let shovel_location = matrix.solve(&Location::ID("X".into())).unwrap();

    let output = format!("{},{}", shovel_location.x, shovel_location.y);

    output
}

/// Represents a location or the hidden shovel.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Location {
    ID(String),
    Shovel,
}

fn parse_pair<T>(s: &str) -> Result<(T, T), ParseError>
where
    T: FromStr,
{
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != 2 {
        return Err(ParseError::InvalidFormat);
    }
    let first = parts[0]
        .parse::<T>()
        .map_err(|_| ParseError::InvalidFormat)?;
    let second = parts[1]
        .parse::<T>()
        .map_err(|_| ParseError::InvalidFormat)?;
    Ok((first, second))
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Coordinates {
    x: u32,
    y: u32,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Offset {
    dx: i32,
    dy: i32,
}

/// Represents an instruction for positioning a location, which can be absolute, relative, or between other locations.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Instruction {
    /// Represents a location as well as a fixed absolute position (x, y)
    Absolute(Location, Coordinates),
    /// Represents a location as well as a relative position (dx, dy) from another location
    Relative(Location, Offset, Location),
    /// Represents a location that is positioned between two other locations
    Between(Location, Location, Location),
}

impl Location {
    pub fn from_str(s: &str) -> Result<Location, ParseError> {
        match s {
            s if s.to_lowercase() == "shovel" => Ok(Location::Shovel),
            s if !s.is_empty() => Ok(Location::ID(s.to_string())),
            _ => Err(ParseError::InvalidLocation(s.to_string())),
        }
    }
}

impl Coordinates {
    pub fn from_str(s: &str) -> Result<Coordinates, ParseError> {
        let (x, y) = parse_pair::<u32>(s)?;
        Ok(Self { x, y })
    }
}

impl Offset {
    pub fn from_str(s: &str) -> Result<Offset, ParseError> {
        let (dx, dy) = parse_pair::<i32>(s)?;
        Ok(Self { dx, dy })
    }
}

impl Instruction {
    pub fn from_str(s: &str) -> Result<Instruction, ParseError> {
        if s.contains(" is at ") {
            let parts: Vec<&str> = s.split(" is at ").collect();
            if parts.len() != 2 {
                return Err(ParseError::InvalidFormat);
            }
            let target = Location::from_str(parts[0])?;
            let coords = Coordinates::from_str(parts[1])?;
            return Ok(Instruction::Absolute(target, coords));
        } else if s.contains(" from ") {
            let parts: Vec<&str> = s.split(" from ").collect();
            if parts.len() != 2 {
                return Err(ParseError::InvalidFormat);
            }
            let location_parts = parts[0].split(" is ").collect::<Vec<&str>>();
            if location_parts.len() != 2 {
                return Err(ParseError::InvalidFormat);
            }
            let source = Location::from_str(parts[1])?;
            let target = Location::from_str(location_parts[0])?;
            let offset = Offset::from_str(location_parts[1])?;
            return Ok(Instruction::Relative(target, offset, source));
        } else if s.contains(" is between ") {
            let parts: Vec<&str> = s.split(" is between ").collect();
            if parts.len() != 2 {
                return Err(ParseError::InvalidFormat);
            }
            let target = Location::from_str(parts[0])?;
            let between_parts: Vec<&str> = parts[1].split(" and ").collect();
            if between_parts.len() != 2 {
                return Err(ParseError::InvalidFormat);
            }
            let loc1 = Location::from_str(between_parts[0])?;
            let loc2 = Location::from_str(between_parts[1])?;
            return Ok(Instruction::Between(target, loc1, loc2));
        }
        Err(ParseError::InvalidFormat)
    }
}

#[derive(Debug, Clone)]
enum ParseError {
    InvalidFormat,
    InvalidLocation(String),
}

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::InvalidFormat => write!(f, "Invalid format"),
            ParseError::InvalidLocation(loc) => write!(f, "Invalid location: {}", loc),
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Instruction>, ParseError> {
    input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<Instruction>, ParseError>>()
}

struct Matrix {
    coefficients: HashMap<Location, usize>,
    vector_x: Vec<i64>,
    vector_y: Vec<i64>,
    buffer: Vec<Vec<i64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GaussianError {
    OutOfBounds,
    NoUniqueSolution,
    NonIntegralSolution,
    ArithmeticOverflow,
}

impl Matrix {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        let mut matrix = Self {
            coefficients: HashMap::new(),
            vector_x: Vec::new(),
            vector_y: Vec::new(),
            buffer: Vec::new(),
        };

        for instruction in instructions {
            // Process each instruction to populate the matrix
            matrix.append_instruction(instruction);
        }

        matrix
    }

    /// Widen all existing rows to accommodate the new variable
    /// and insert the new variable into the matrix
    fn insert_new_variable(&mut self, location: Location) {
        for row in &mut self.buffer {
            row.push(0);
        }

        let column = self.coefficients.len();
        self.coefficients.insert(location, column);
    }

    /// Get the column index of the specified variable, if it exists
    fn get_variable_column(&self, location: &Location) -> Option<&usize> {
        self.coefficients.get(location)
    }

    /// Append a new instruction to the matrix, expanding it as necessary
    fn append_instruction(&mut self, instruction: Instruction) {
        // Convert the instruction into a linear equation
        match instruction {
            Instruction::Absolute(target, value) => {
                if !self.coefficients.contains_key(&target) {
                    self.insert_new_variable(target.clone());
                }

                let mut row: Vec<i64> = vec![0; self.coefficients.len()];

                // Unwrap because we just inserted the variable. If it doesn't exist,
                // then the universe is imploding.
                let target_index = *self.get_variable_column(&target).unwrap();

                row[target_index] = 1;
                let x = i64::from(value.x);
                let y = i64::from(value.y);

                self.vector_x.push(x);
                self.vector_y.push(y);
                self.buffer.push(row);
            }
            Instruction::Between(target, start, end) => {
                if !self.coefficients.contains_key(&target) {
                    self.insert_new_variable(target.clone());
                }
                if !self.coefficients.contains_key(&start) {
                    self.insert_new_variable(start.clone());
                }
                if !self.coefficients.contains_key(&end) {
                    self.insert_new_variable(end.clone());
                }

                let mut row: Vec<i64> = vec![0; self.coefficients.len()];

                let target_index = self.get_variable_column(&target).unwrap();
                let start_index = self.get_variable_column(&start).unwrap();
                let end_index = self.get_variable_column(&end).unwrap();

                // "Between" places source exactly half-way between start and end
                // This should be representable by in integers by multiplying everything by 2
                // In other words, `target = (start + end) / 2` becomes `0 = (2 * target) - start - end`
                // ...if I'm not mistaken...
                row[*target_index] += 2;
                row[*start_index] -= 1;
                row[*end_index] -= 1;
                self.vector_x.push(0);
                self.vector_y.push(0);
                self.buffer.push(row);
            }
            Instruction::Relative(target, offset, source) => {
                if !self.coefficients.contains_key(&target) {
                    self.insert_new_variable(target.clone());
                }
                if !self.coefficients.contains_key(&source) {
                    self.insert_new_variable(source.clone());
                }

                let mut row: Vec<i64> = vec![0; self.coefficients.len()];
                let target_index = self.get_variable_column(&target).unwrap();
                let source_index = self.get_variable_column(&source).unwrap();

                // "Relative" places target at source + offset
                // In other words, `target = source + offset` becomes `-offset = -target + source`
                // There's probably an easier way to represent this, but this should work
                row[*target_index] -= 1;
                row[*source_index] += 1;
                let x = -i64::from(offset.dx);
                let y = -i64::from(offset.dy);

                self.vector_x.push(x);
                self.vector_y.push(y);
                self.buffer.push(row);
            }
        }
    }

    /// Solve only the requested location; other locations may remain undetermined.
    pub fn solve(&self, target: &Location) -> Result<Coordinates, GaussianError> {
        let n = self.coefficients.len();
        let target_column = *self
            .get_variable_column(target)
            .ok_or(GaussianError::NoUniqueSolution)?;

        // Build A|x|y: one coefficient column per location, followed by both RHS vectors.
        // Wider intermediates give exact integer row operations more room before overflow.
        let mut a: Vec<Vec<i128>> = self
            .buffer
            .iter()
            .map(|row| row.iter().copied().map(i128::from).collect())
            .collect();
        for (i, row) in a.iter_mut().enumerate() {
            // Eliminating the target last exposes whether it depends on any free variables.
            row.swap(target_column, n - 1);
            row.push(i128::from(self.vector_x[i]));
            row.push(i128::from(self.vector_y[i]));
        }

        // Forward elimination produces row-echelon form. Rank counts pivot rows,
        // which need not equal the number of location columns.
        let mut rank = 0;
        let mut target_row = None;
        for column in 0..n {
            // A column without a pivot represents a free variable, not a failed solve.
            let Some(pivot_row) = (rank..a.len()).find(|&k| a[k][column] != 0) else {
                continue;
            };
            a.swap(rank, pivot_row);
            let (pivots, remaining) = a.split_at_mut(rank + 1);
            for row in remaining {
                Self::eliminate(row, &pivots[rank], column)?;
            }
            if column == n - 1 {
                target_row = Some(rank);
            }
            rank += 1;
        }

        // Remaining rows have zero coefficients; a nonzero RHS means a contradiction.
        if a[rank..].iter().any(|row| row[n] != 0 || row[n + 1] != 0) {
            return Err(GaussianError::NoUniqueSolution);
        }

        // A pivot in the last (target) column leaves an equation containing only the target.
        // Without it, the target depends on free variables. No back substitution is needed.
        let row = &a[target_row.ok_or(GaussianError::NoUniqueSolution)?];
        let mut coordinates = [0; 2];
        for axis in 0..2 {
            let value = row[n + axis];
            let divisor = row[n - 1];
            // Coordinates must be integral; integer division alone would silently truncate.
            if value
                .checked_rem(divisor)
                .ok_or(GaussianError::ArithmeticOverflow)?
                != 0
            {
                return Err(GaussianError::NonIntegralSolution);
            }
            let value = value
                .checked_div(divisor)
                .ok_or(GaussianError::ArithmeticOverflow)?;
            coordinates[axis] = u32::try_from(value).map_err(|_| GaussianError::OutOfBounds)?;
        }
        Ok(Coordinates {
            x: coordinates[0],
            y: coordinates[1],
        })
    }

    fn eliminate(row: &mut [i128], pivot: &[i128], column: usize) -> Result<(), GaussianError> {
        if row[column] == 0 {
            return Ok(());
        }

        // Cross-multiply instead of dividing by the pivot, preserving fractional relationships.
        // Cancel the coefficients' GCD first to use the smallest integer multipliers.
        let divisor = Self::gcd(row[column].unsigned_abs(), pivot[column].unsigned_abs());
        let divisor = i128::try_from(divisor).map_err(|_| GaussianError::ArithmeticOverflow)?;
        let row_factor = pivot[column] / divisor;
        let pivot_factor = row[column] / divisor;
        for j in column..row.len() {
            row[j] = row[j]
                .checked_mul(row_factor)
                .and_then(|left| {
                    pivot[j]
                        .checked_mul(pivot_factor)
                        .and_then(|right| left.checked_sub(right))
                })
                .ok_or(GaussianError::ArithmeticOverflow)?;
        }

        // Remove common factors to keep exact integer elimination from inflating the rows.
        let divisor = row[column..]
            .iter()
            .fold(0, |divisor, value| Self::gcd(divisor, value.unsigned_abs()));
        if divisor > 1 {
            let divisor = i128::try_from(divisor).map_err(|_| GaussianError::ArithmeticOverflow)?;
            for value in &mut row[column..] {
                *value /= divisor;
            }
        }
        Ok(())
    }

    fn gcd(mut a: u128, mut b: u128) -> u128 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }
}
