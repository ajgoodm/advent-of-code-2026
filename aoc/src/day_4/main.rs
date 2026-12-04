use std::collections::HashSet;

use utils::AocBufReader;

fn main() {
    println!(
        "part 1: {}",
        part_1(AocBufReader::from_string("aoc/src/day_4/data/part_1.txt"))
    );
    println!(
        "part 2: {}",
        part_2(AocBufReader::from_string("aoc/src/day_4/data/part_1.txt"))
    );
}

fn part_1(reader: AocBufReader) -> usize {
    reader.map(shortest_instruction).sum()
}

fn part_2(reader: AocBufReader) -> usize {
    shortest_instruction(reader.collect::<Vec<_>>().concat())
}

fn shortest_instruction(barcode: String) -> usize {
    let barcode_chars = barcode.chars().collect::<Vec<_>>();
    let barcode_len = barcode.len();
    for instruction_len in 1..=barcode.len() {
        if (0..instruction_len).all(|instruction_idx| {
            let mut chars = (0usize..barcode_len.div_ceil(instruction_len))
                .map(|ith_chunk| {
                    barcode_chars
                        .get(ith_chunk * instruction_len + instruction_idx)
                        .copied()
                        .unwrap_or('?')
                })
                .collect::<HashSet<char>>();

            chars.remove(&'?');
            chars.len() <= 1
        }) {
            return instruction_len;
        }
    }
    panic!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??y", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_shortest_instruction(#[case] barcode: &str, #[case] expected: usize) {
        assert_eq!(shortest_instruction(barcode.to_string()), expected)
    }
}
