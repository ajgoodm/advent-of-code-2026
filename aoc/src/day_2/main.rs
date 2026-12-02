use std::collections::{HashMap, HashSet};
use std::iter;
use std::sync::LazyLock;

use itertools::Itertools;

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

    fn dist(from: &char, to: &char) -> usize {
        let from: usize = Program::char_to_int(from);
        let to: usize = Program::char_to_int(to);
        if to > from {
            to - from
        } else {
            6 - (from - to)
        }
    }

    fn total_distance(self) -> usize {
        self.steps
            .windows(2)
            .map(|from_to| Program::dist(&from_to[0], &from_to[1]))
            .sum()
    }

    fn rearrange_longest(self) -> Self {
        let mut count: HashMap<char, usize> = HashMap::new();
        for c in self.steps.into_iter() {
            *count.entry(c).or_insert(0) += 1;
        }

        let mut colors = count.keys().cloned().collect::<HashSet<_>>();
        colors.remove(&'r');
        let n_colors = colors.len();
        let mut permutations: Vec<Vec<char>> = colors.into_iter().permutations(n_colors).collect();
        permutations.sort_by_key(|seq| {
            (Program {
                steps: iter::once('r').chain(seq.iter().cloned()).collect(),
            })
            .total_distance()
        });
        let longest_seq = permutations.last().unwrap();

        let mut steps: Vec<char> = iter::repeat_n('r', *count.get(&'r').unwrap()).collect();
        for c in longest_seq {
            steps.extend(iter::repeat_n(*c, *count.get(c).unwrap()));
        }

        Program { steps }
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
    program.total_distance()
}

fn part_2(program: Program) -> usize {
    program.rearrange_longest().total_distance()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("obbvb".to_string().into()), 16)
    }

    #[test]
    fn test_part_2_ex1() {
        assert_eq!(part_2("rybryb".to_string().into()), 32);
    }

    #[test]
    fn test_part_2_ex2() {
        assert_eq!(part_2("vrvbvg".to_string().into()), 33);
    }

    #[test]
    fn test_part_2_ex3() {
        assert_eq!(part_2("groovyyoyo".to_string().into()), 55);
    }

    #[test]
    fn test_part_2_ex4() {
        assert_eq!(part_2("roygbvroygbvroygbv".to_string().into()), 103);
    }
}
