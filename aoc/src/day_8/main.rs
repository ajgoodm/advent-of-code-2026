use utils::AocBufReader;

fn main() {
    println!(
        "part 1: {}",
        part_1(Input::new(AocBufReader::from_string(
            "aoc/src/day_8/data/part_1.txt"
        )))
    );
    println!(
        "part 2: {}",
        part_2(Input::new(AocBufReader::from_string(
            "aoc/src/day_8/data/part_1.txt"
        )))
    );
}

fn part_1(input: Input) -> String {
    let minimum_length = input.start + input.length - 1;
    let mut s = input.seed.clone();
    let mut step: usize = 1;

    while s.len() < minimum_length {
        let start = step - 1;
        let end = start + step;

        let to_add: String = s[start..end].chars().rev().collect();
        s.push_str(&to_add);

        step += 1;
    }

    s[input.start - 1..(input.start + input.length - 1)].to_string()
}

fn part_2(_input: Input) -> usize {
    0
}

struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl Input {
    fn new(mut lines: impl Iterator<Item = String>) -> Self {
        Self {
            seed: lines
                .next()
                .unwrap()
                .split_whitespace()
                .last()
                .unwrap()
                .to_string(),
            start: lines
                .next()
                .unwrap()
                .split_whitespace()
                .last()
                .unwrap()
                .parse()
                .unwrap(),
            length: lines
                .next()
                .unwrap()
                .split_whitespace()
                .last()
                .unwrap()
                .parse()
                .unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = Input::new(
            ["Seed: abcde", "Password start: 60", "Password length: 8"]
                .into_iter()
                .map(|x| x.to_string()),
        );

        assert_eq!(part_1(input), "dceacbed".to_string())
    }
}
