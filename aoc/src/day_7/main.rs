use std::collections::HashMap;
use std::sync::LazyLock;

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
    instructions: HashMap<String, Instruction>,
}

impl Map {
    fn find(&self, needle: &String) -> (isize, isize) {
        let location = self.instructions.get(needle).unwrap();
        match location {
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
///       matrix X           Lights
///   A   B   C   D
/// | 1   0   0   0   ...|   | A |   | P |  "A is at P"
/// | 1  -1   0   0   ...|   | B |   | D |  "A is D from B"
/// | 0  -1   2  -1   ...| * | C | = | 0 |  "C is between B and D"
/// | ...                |   | D |   |...|
/// | ...                |   |...|   |...|
///
fn part_2(map: Map) -> (isize, isize) {
    map.find(&"X".to_string())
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
