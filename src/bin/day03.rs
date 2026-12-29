use std::collections::HashSet;

const TREE: u8 = b'#';

fn main() {
    let input = include_str!("../../inputs/day03.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Point {
    row: usize,
    col: usize,
}

struct Grid {
    cells: Vec<u8>,
    width: usize,
    height: usize,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let mut cells = Vec::new();
        let mut width = None;
        let mut height = 0;

        for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let bytes = line.as_bytes();
            match width {
                Some(w) => assert_eq!(w, bytes.len(), "grid rows must have equal length"),
                None => width = Some(bytes.len()),
            }
            cells.extend_from_slice(bytes);
            height += 1;
        }

        Self {
            cells,
            width: width.unwrap_or(0),
            height,
        }
    }

    fn get(&self, row: usize, col: usize) -> Option<u8> {
        if row < self.height && col < self.width {
            self.cells.get(row * self.width + col).copied()
        } else {
            None
        }
    }

    fn contains_tree(&self, p: Point) -> bool {
        self.get(p.row, p.col) == Some(TREE)
    }

    fn tree_points(&self) -> Vec<Point> {
        self.cells
            .iter()
            .enumerate()
            .filter_map(|(idx, &cell)| {
                if cell == TREE {
                    Some(Point {
                        row: idx / self.width,
                        col: idx % self.width,
                    })
                } else {
                    None
                }
            })
            .collect()
    }
}

fn check_square(grid: &Grid, row: usize, col1: usize, col2: usize) -> bool {
    let d = col2 - col1;
    let row2 = row + d;
    if row2 >= grid.height {
        return false;
    }

    grid.contains_tree(Point { row: row2, col: col1 })
        && grid.contains_tree(Point { row: row2, col: col2 })
}

fn check_line(grid: &Grid, row: usize) -> usize {
    let mut count = 0;
    for col1 in 0..grid.width {
        if !grid.contains_tree(Point { row, col: col1 }) {
            continue;
        }
        for col2 in (col1 + 1)..grid.width {
            if !grid.contains_tree(Point { row, col: col2 }) {
                continue;
            }
            if check_square(grid, row, col1, col2) {
                count += 1;
            }
        }
    }
    count
}

fn part1(input: &str) -> usize {
    let grid = Grid::parse(input);
    (0..grid.height).map(|row| check_line(&grid, row)).sum()
}

fn check_tilted_square(grid: &Grid, p1: Point, p2: Point) -> Option<[Point; 4]> {
    let dr = p2.row as isize - p1.row as isize;
    let dc = p2.col as isize - p1.col as isize;

    // Rotate (dr, dc) by 90 degrees -> (-dc, dr)
    let p3 = Point {
        row: p1.row.checked_add_signed(-dc)?,
        col: p1.col.checked_add_signed(dr)?,
    };
    let p4 = Point {
        row: p2.row.checked_add_signed(-dc)?,
        col: p2.col.checked_add_signed(dr)?,
    };

    if grid.contains_tree(p3) && grid.contains_tree(p4) {
        let mut points = [p1, p2, p3, p4];
        points.sort_unstable();
        Some(points)
    } else {
        None
    }
}

fn part2(input: &str) -> usize {
    let grid = Grid::parse(input);
    let points = grid.tree_points();
    let mut squares = HashSet::new();

    for (i, &p1) in points.iter().enumerate() {
        for &p2 in &points[(i + 1)..] {
            if let Some(square) = check_tilted_square(&grid, p1, p2) {
                squares.insert(square);
            }
        }
    }

    squares.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
    const EXAMPLE2: &str = "\
#####
#####
#####
#####
#####
";
    const EXAMPLE3: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
    const EXAMPLE4: &str = "\
.#...
....#
.....
#....
...#.
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE1), 5);
        assert_eq!(part1(EXAMPLE2), 30);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE4), 1);
        assert_eq!(part2(EXAMPLE3), 6);
    }
}
