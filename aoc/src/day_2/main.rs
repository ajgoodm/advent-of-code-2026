use std::collections::HashMap;
use std::iter;
use std::sync::LazyLock;

use utils::AocBufReader;

static COLOR_MAP: LazyLock<HashMap<char, usize>> =
    LazyLock::new(|| HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));

fn main() {
    println!(
        "part 1: {}",
        part_1(
            AocBufReader::from_string("aoc/src/day_2/data/part_1.txt")
                .next()
                .unwrap()
                .into()
        )
    );
    println!(
        "part 2: {}",
        part_2(
            AocBufReader::from_string("aoc/src/day_2/data/part_1.txt")
                .next()
                .unwrap()
                .into()
        )
    );
}

struct Program {
    steps: Vec<char>,
}

impl Program {
    fn char_to_int(c: &char) -> usize {
        *COLOR_MAP.get(c).unwrap()
    }

    fn execute_part_1(self) -> usize {
        self.steps
            .windows(2)
            .map(|to_from| {
                let from: usize = Program::char_to_int(&to_from[0]);
                let to: usize = Program::char_to_int(&to_from[1]);

                if to > from {
                    to - from
                } else {
                    6 - (from - to)
                }
            })
            .sum()
    }
}

impl From<String> for Program {
    fn from(value: String) -> Self {
        Self {
            steps: iter::once('r').chain(value.chars()).collect(),
        }
    }
}

fn part_1(program: Program) -> usize {
    program.execute_part_1()
}

fn part_2(_program: Program) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("obbvb".to_string().into()), 16)
    }
}
