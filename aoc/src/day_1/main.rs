use std::collections::HashMap;

use utils::AocBufReader;

fn main() {
    println!(
        "part 1: {}",
        top_three(
            AocBufReader::from_string("aoc/src/day_1/data/part_1.txt")
                .map(|x| x.parse::<usize>().unwrap())
                .collect(),
            |&(_, count)| usize::MAX - count
        )
    );
    println!(
        "part 2: {}",
        top_three(
            AocBufReader::from_string("aoc/src/day_1/data/part_1.txt")
                .map(|x| x.parse::<usize>().unwrap())
                .collect(),
            |&(_, count)| count
        )
    );
}

fn top_three<F>(vals: Vec<usize>, sort: F) -> usize
where
    F: FnMut(&(usize, usize)) -> usize,
{
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for v in vals {
        *counts.entry(v).or_insert(0) += 1;
    }

    let mut val_to_count: Vec<(usize, usize)> = counts.into_iter().collect::<Vec<_>>();
    val_to_count.sort_by_key(sort);
    val_to_count[0].0 * val_to_count[1].0 * val_to_count[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generic() {
        assert_eq!(
            top_three(
                [
                    57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43,
                    76,
                ]
                .into_iter()
                .collect(),
                |&(_, count)| usize::MAX - count
            ),
            186276
        )
    }
}
