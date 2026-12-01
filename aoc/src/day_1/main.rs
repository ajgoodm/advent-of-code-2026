use std::cmp::Reverse;
use std::collections::HashMap;

use utils::AocBufReader;

fn main() {
    println!(
        "part 1: {}",
        part_1(
            AocBufReader::from_string("aoc/src/day_1/data/part_1.txt")
                .map(|x| x.parse::<usize>().unwrap())
                .collect()
        )
    );
    println!(
        "part 2: {}",
        part_2(
            AocBufReader::from_string("aoc/src/day_1/data/part_1.txt")
                .map(|x| x.parse::<usize>().unwrap())
                .collect()
        )
    );
}

fn part_1(vals: Vec<usize>) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for v in vals {
        *counts.entry(v).or_insert(0) += 1;
    }

    let mut val_to_count: Vec<(usize, usize)> = counts.into_iter().collect::<Vec<_>>();
    val_to_count.sort_by_key(|&(_, count)| Reverse(count));
    val_to_count[0].0 * val_to_count[1].0 * val_to_count[2].0
}

fn part_2(vals: Vec<usize>) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for v in vals {
        *counts.entry(v).or_insert(0) += 1;
    }

    let mut val_to_count: Vec<(usize, usize)> = counts.into_iter().collect::<Vec<_>>();
    val_to_count.sort_by_key(|&(_, count)| count);
    val_to_count[0].0 * val_to_count[1].0 * val_to_count[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(
            part_1(
                [
                    57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43,
                    76,
                ]
                .into_iter()
                .collect(),
            ),
            186276
        );
    }

    #[test]
    fn test_part_2() {
        assert_eq!(
            part_2(
                [
                    57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43,
                    76,
                ]
                .into_iter()
                .collect(),
            ),
            193050
        );
    }
}
