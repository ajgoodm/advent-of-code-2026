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

/// The index is obviously too big compute directly via the algorithm
/// We need to find either a linear or logarithmic algorithm for computing
/// the character at an index or we have no chance. If we know what step
/// produced our code we can start to work backwards to make our input much
/// smaller. Our start position is actually 100000000001457 (1457 more than
/// one hundred trillion!). The length of our input after the Nth step is
/// the length of the seed + (1 + 2 + ... + N). The series of ascending
/// natural numbers is a triangular number with a closed-form equation:
/// (1 + 2 + ... + N) = ((N + 1) * N) / 2 === triangle(N)
///
/// Our sequence of interest lies in the characters added by step N0 where:
///   seed_len + triangle(N0 - 1) < ~100T < seed_len + triangle(N0)
///
/// For the character at idx i, we can find which step added it (n0) by solving:
///      i = triangle(n0) + seed_length
///   => 0 = 0.5 * n0^2 + .5 * n0 + (seed_length - idx)
///
/// which can be solved directly for n0 using the quadratic formula and
/// brute-forcing our way through the ensuing off-by-one errors. Once we
/// know what step added the character at idx, i and which character it
/// was in the full sequence added at that step (e.g. character at idx i
/// was the 3rd character added in the 5th step), then we know its source
/// relative to an index much earlier in the sequence. For the 3rd character
/// added in the 5th step, start at the fifth letter, go five letters forward
/// and then back 3 (again off-by-one errors abound). That gives us a new
/// much smaller index and we can recurse until we arrive at a character
/// in the seed. In the end through recursion we reduce the problem by
/// a factor of sqrt (halving the exponent). At ~100 trillion, we recurse
/// 6-7 times per character search:
///   10^14 -> 10^7 -> ...
fn part_2(input: Input) -> String {
    let start = 100_000_000_000_000 + input.start;
    (start - 1..(start + input.length - 1))
        .map(|idx| find_char(&input, idx))
        .collect()
}

/// Which step was this idx's character added in? Which character is it in that step - e.g.:
///   * the first character appended in the 5th step returns (5, 1)
///   * the third character appended in the 4th step returns (4, 3)
fn step_for_idx(idx: usize, seed_len: usize) -> (usize, usize) {
    let step =
        (-0.5_f64 + (0.25 - 2.0 * (seed_len as f64 - idx as f64)).sqrt()).floor() as usize + 1;

    let step_idx = step - 1;
    let first_idx_in_step = ((step_idx + 1) * step_idx) / 2 + seed_len;
    (step, idx - first_idx_in_step + 1)
}

fn find_char(input: &Input, idx: usize) -> char {
    if idx < input.seed.len() {
        return input.seed.chars().nth(idx).unwrap();
    }

    let (ith_step, idx_in_step) = step_for_idx(idx, input.seed.len());
    find_char(input, ith_step - 1 + ith_step - idx_in_step)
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

    use rstest::rstest;

    #[test]
    fn test_part_1() {
        let input = Input::new(
            ["Seed: abcde", "Password start: 60", "Password length: 8"]
                .into_iter()
                .map(|x| x.to_string()),
        );

        assert_eq!(part_1(input), "dceacbed".to_string())
    }

    #[test]
    fn test_part_2() {
        let input = Input::new(
            ["Seed: abcde", "Password start: 60", "Password length: 8"]
                .into_iter()
                .map(|x| x.to_string()),
        );

        assert_eq!(part_2(input), "edebcaac".to_string())
    }

    #[rstest]
    #[case(22, 5, (6, 3))]
    #[case(5, 5, (1, 1))]
    #[case(6, 5, (2, 1))]
    #[case(7, 5, (2, 2))]
    #[case(8, 5, (3, 1))]
    fn test_step_for_idx(
        #[case] idx: usize,
        #[case] seed_len: usize,
        #[case] expected: (usize, usize),
    ) {
        assert_eq!(step_for_idx(idx, seed_len), expected)
    }
}
