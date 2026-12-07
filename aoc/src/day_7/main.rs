use std::collections::HashMap;
use std::sync::LazyLock;

use itertools::Itertools;
use nalgebra::DMatrix;
use regex::Regex;

use coord_2d::Coord2D;
use utils::AocBufReader;

static IS_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?<result>[a-zA-Z]+) is at (?<row>\d+),(?<col>\d+)$").unwrap());

static RELATIVE_TO_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?<result>[a-zA-Z]+) is (?<drow>[\+\-]\d+),(?<dcol>[\+\-]\d+) from (?<from>[a-zA-Z]+)$",
    )
    .unwrap()
});

static BETWEEN_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<result>[a-zA-Z]+) is between (?<x>[a-zA-Z]+) and (?<y>[a-zA-Z]+)$").unwrap()
});

fn main() {
    let (row, col) = part_1(Map::new(AocBufReader::from_string(
        "aoc/src/day_7/data/part_1.txt",
    )));
    println!("part 1: {},{}", row, col);

    let (row, col) = part_2(Map::new(AocBufReader::from_string(
        "aoc/src/day_7/data/part_1.txt",
    )));
    println!("part 2: {},{}", row, col);
}

#[derive(Debug)]
enum Instruction {
    Is { coord: Coord2D<isize> },
    RelativeTo { from: String, delta: Coord2D<isize> },
    Between { x: String, y: String },
}

#[derive(Debug)]
struct Map {
    instructions: Vec<(String, Instruction)>,
}

impl Map {
    fn find(&self, needle: &String) -> (isize, isize) {
        let (_, instruction) = self
            .instructions
            .iter()
            .rev()
            .find(|(x, _)| x == needle)
            .unwrap();
        match instruction {
            Instruction::Is { coord } => (coord.row, coord.col),
            Instruction::Between { x, y } => {
                let (r1, c1) = Map::find(self, x);
                let (r2, c2) = Map::find(self, y);
                ((r1 + r2) / 2, (c1 + c2) / 2)
            }
            Instruction::RelativeTo { from, delta } => {
                let (r, c) = Map::find(self, from);
                (r + delta.row, c + delta.col)
            }
        }
    }

    fn parse_line(line: String) -> (String, Instruction) {
        if let Some(captures) = IS_REGEX.captures(&line) {
            (
                captures["result"].to_string(),
                Instruction::Is {
                    coord: Coord2D::new(
                        captures["row"].parse::<isize>().unwrap(),
                        captures["col"].parse::<isize>().unwrap(),
                    ),
                },
            )
        } else if let Some(captures) = RELATIVE_TO_REGEX.captures(&line) {
            (
                captures["result"].to_string(),
                Instruction::RelativeTo {
                    from: captures["from"].to_string(),
                    delta: Coord2D::new(
                        captures["drow"].parse::<isize>().unwrap(),
                        captures["dcol"].parse::<isize>().unwrap(),
                    ),
                },
            )
        } else if let Some(captures) = BETWEEN_REGEX.captures(&line) {
            (
                captures["result"].to_string(),
                Instruction::Between {
                    x: captures["x"].to_string(),
                    y: captures["y"].to_string(),
                },
            )
        } else {
            panic!("Couldn't parse line: {}", line);
        }
    }

    /// A sorted list of all location strings represented by
    /// a map of string to its position in the sorted list.
    fn all_locations(&self) -> HashMap<String, usize> {
        let mut locations: Vec<String> = self
            .instructions
            .iter()
            .flat_map(|(k, instruction)| {
                let mut to_add = vec![k.to_string()];
                match instruction {
                    Instruction::Is { coord: _ } => (),
                    Instruction::Between { x, y } => {
                        to_add.push(x.to_string());
                        to_add.push(y.to_string());
                    }
                    Instruction::RelativeTo { from, delta: _ } => {
                        to_add.push(from.to_string());
                    }
                }

                to_add
            })
            .unique()
            .collect();
        locations.sort();

        locations
            .into_iter()
            .enumerate()
            .map(|(idx, location)| (location, idx))
            .collect()
    }

    fn new(lines: impl Iterator<Item = String>) -> Self {
        Map {
            instructions: lines.map(Map::parse_line).collect(),
        }
    }
}

fn part_1(map: Map) -> (isize, isize) {
    map.find(&"SHOVEL".to_string())
}

/// Doing this the ssame way as part 1 doesn't work.
/// There are some locations that are not directly defined.
/// Even if we consider inverting instructions:
///   * A is DELTA from B -> B is -DELTA from A
///   * A is between B and C -> we can solve for
///     the third's location if we know the two others.
///
/// We don't have enough information to directly track down X.
/// The list of rules is also a large system of linear equations;
/// We'll just make the relevant matrix and use an off-the-shelf solver.
///   * A is at P -> A = P
///   * A is DELTA from B -> A = B + DELTA -> A - B = DELTA
///   * A is between B and C -> B + C = 2 A -> 2A - B - C = 0 (A is the average of B and C)
///
/// We'll build our matrix to represent these equations:
///   X * Lights = P,
///
/// where X is a matrix of coefficients with one row per instruction and
/// one column per light. Lights is a column vector whose elements are
/// the light's locations. P is a column vector representing the solutions
/// of the equations implied by each instruction. As an example, consider
/// equations for lights A, B, C, and D (for illustration, this might not
/// admit a solution):
///
///       matrix X           Lights    P
///   A   B   C   D
/// | 1   0   0   0   ...|   | A |   | Q |  "A is at Q"
/// | 1  -1   0   0   ...|   | B |   | D |  "A is D from B"
/// | 0  -1   2  -1   ...| * | C | = | 0 |  "C is between B and D"
/// | ...                |   | D |   |...|
/// | ...                |   |...|   |...|
///
/// So this problem is the yak-shaving of translating instructions into
/// this matrix and vectors, using an off-the-shelf solver and then
/// reporting the element of Lights corresponding to X.
#[allow(non_snake_case)]
fn part_2(map: Map) -> (isize, isize) {
    let all_locations = map.all_locations();
    let n_locations = all_locations.len();
    let n_instructions = map.instructions.len();

    let mut X = DMatrix::<f64>::zeros(n_instructions, n_locations);
    let mut P = DMatrix::<f64>::zeros(n_instructions, 2);

    for (row_idx, (location, instruction)) in map.instructions.into_iter().enumerate() {
        let location_col = *all_locations.get(&location).unwrap();

        match instruction {
            Instruction::Is { coord } => {
                X[(row_idx, location_col)] = 1.0;
                P[(row_idx, 0)] = coord.row as f64;
                P[(row_idx, 1)] = coord.col as f64;
            }
            Instruction::Between { x, y } => {
                let x_col = *all_locations.get(&x).unwrap();
                let y_col = *all_locations.get(&y).unwrap();
                X[(row_idx, location_col)] = 2.0;
                X[(row_idx, x_col)] = -1.0;
                X[(row_idx, y_col)] = -1.0;
                // P is already zero for this row.
            }
            Instruction::RelativeTo { from, delta } => {
                let from_col = *all_locations.get(&from).unwrap();
                X[(row_idx, location_col)] = 1.0;
                X[(row_idx, from_col)] = -1.0;
                P[(row_idx, 0)] = delta.row as f64;
                P[(row_idx, 1)] = delta.col as f64;
            }
        }
    }

    let Lights = X.svd(true, true).solve(&P, 1e-9).unwrap();
    let X_row = *all_locations.get("X").unwrap();
    let (row, col) = (Lights[(X_row, 0)], Lights[(X_row, 1)]);

    let row_int: isize = row.round() as isize;
    let col_int: isize = col.round() as isize;
    let tolerance: f64 = 0.001;
    if (row - row_int as f64).abs() > tolerance || (col - col_int as f64).abs() > tolerance {
        panic!(
            "something went wrong; found a non-integer solution: {},{}",
            row, col
        )
    }

    (row_int, col_int)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let map = Map::new(
            [
                "A is at 10606,13707",
                "B is +17,-161 from A",
                "C is -91,+60 from D",
                "E is at 10379,13888",
                "G is +0,-0 from H",
                "SHOVEL is between F and C",
                "F is at 9960,13817",
                "D is between E and B",
            ]
            .into_iter()
            .map(|x| x.to_string()),
        );

        assert_eq!(part_1(map), (10185, 13797));
    }
}
