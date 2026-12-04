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
    0
}

fn part_2(reader: AocBufReader) -> usize {
    0
}


fn shortest_instruction(barcode: String) -> usize {
    0
}


#[cfg(test)]
mod tests {
    use rstest::rstest;
    use super::*;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??y", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_shortest_instruction(
        #[case] barcode: &str,
        #[case] expected: usize
    ) {
        assert_eq!(
            shortest_instruction(barcode.to_string()),
            expected
        )
    }
}
