pub fn part1(input: &str) -> String {
    let grid = parse_grid(input);

    let squares_found = iterate_squares(&grid, |square| square.has_tree_corners(&grid, 0) as usize);

    squares_found.to_string()
}

pub fn part2(input: &str) -> String {
    let grid = parse_grid(input);

    let squares_found = iterate_squares(&grid, |square| {
        (0..square.size - 1)
            .filter(|&offset| square.has_tree_corners(&grid, offset))
            .count()
    });

    squares_found.to_string()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Tile {
    Ground,
    Tree,
}

impl Tile {
    fn from_char(c: char) -> Result<Self, &'static str> {
        match c {
            '.' => Ok(Tile::Ground),
            '#' => Ok(Tile::Tree),
            _ => Err("Invalid tile character"),
        }
    }

    #[allow(dead_code)]
    fn to_char(self) -> char {
        match self {
            Tile::Ground => '.',
            Tile::Tree => '#',
        }
    }
}

/// Parses the input string into a 2D grid of tiles.
fn parse_grid(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(Tile::from_char)
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

struct Square {
    row: usize,
    col: usize,
    size: usize,
}

impl Square {
    /// An offset of zero checks the axis-aligned square; larger offsets rotate its corners.
    fn has_tree_corners(&self, grid: &[Vec<Tile>], offset: usize) -> bool {
        let top = self.row;
        let left = self.col;
        let bottom = top + self.size - 1;
        let right = left + self.size - 1;

        grid[top][left + offset] == Tile::Tree
            && grid[top + offset][right] == Tile::Tree
            && grid[bottom - offset][left] == Tile::Tree
            && grid[bottom][right - offset] == Tile::Tree
    }
}

/// Sums the callback's counts over all bounding squares of size two or larger.
fn iterate_squares(grid: &[Vec<Tile>], callback: impl Fn(Square) -> usize) -> usize {
    let mut squares_found = 0;
    let max_square = grid.len().min(grid[0].len());

    for size in 2..=max_square {
        for row in 0..=grid.len() - size {
            for col in 0..=grid[0].len() - size {
                squares_found += callback(Square { row, col, size });
            }
        }
    }

    squares_found
}
