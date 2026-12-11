use std::sync::LazyLock;

use regex::Regex;

use utils::AocBufReader;

static ADD_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^acc = acc \+ (?<x>-?\d+)(?: if acc (?<gtlt>[<>]) (?<y>-?\d+))?$").unwrap()
});
static SUBTRACT_FROM_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^acc = (?<x>-?\d+) \- acc(?: if acc (?<gtlt>[<>]) (?<y>-?\d+))?$").unwrap()
});

fn main() {
    println!(
        "part 1: {}",
        part_1(AocBufReader::from_string("aoc/src/day_11/data/part_1.txt"))
    );
    println!(
        "part 2: {}",
        part_2(AocBufReader::from_string("aoc/src/day_11/data/part_1.txt"))
    );
}

fn part_1(reader: AocBufReader) -> usize {
    0
}

fn part_2(reader: AocBufReader) -> usize {
    0
}
#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    Add { x: isize },
    SubtractFrom { x: isize },
}
#[derive(Debug, PartialEq, Eq)]
enum Conditional {
    GreaterThan { y: isize },
    LessThan { y: isize },
}

#[derive(Debug, PartialEq, Eq)]
struct InstructionConditional {
    instruction: Instruction,
    conditional: Option<Conditional>,
}

impl From<String> for InstructionConditional {
    fn from(value: String) -> Self {
        if let Some(cap) = ADD_REGEX.captures(&value) {
            let x = cap["x"].parse::<isize>().unwrap();
            let conditional = match cap.name("gtlt") {
                Some(gtlt) => {
                    let y = cap["y"].parse::<isize>().unwrap();
                    match gtlt.as_str() {
                        ">" => Some(Conditional::GreaterThan { y }),
                        "<" => Some(Conditional::LessThan { y }),
                        _ => panic!(""),
                    }
                }
                None => None,
            };
            InstructionConditional {
                instruction: Instruction::Add { x },
                conditional,
            }
        } else if let Some(cap) = SUBTRACT_FROM_REGEX.captures(&value) {
            let x = cap["x"].parse::<isize>().unwrap();
            let conditional = match cap.name("gtlt") {
                Some(gtlt) => {
                    let y = cap["y"].parse::<isize>().unwrap();
                    match gtlt.as_str() {
                        ">" => Some(Conditional::GreaterThan { y }),
                        "<" => Some(Conditional::LessThan { y }),
                        _ => panic!(""),
                    }
                }
                None => None,
            };
            InstructionConditional {
                instruction: Instruction::SubtractFrom { x },
                conditional,
            }
        } else {
            panic!("Could not parse: {}", value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "acc = acc + 48 if acc < 460",
        InstructionConditional { instruction: Instruction::Add { x: 48 }, conditional: Some(Conditional::LessThan { y: 460 }) }
    )]
    #[case(
        "acc = acc + -359",
        InstructionConditional { instruction: Instruction::Add { x: -359 }, conditional: None }
    )]
    #[case(
        "acc = 4773 - acc if acc > 2385",
        InstructionConditional { instruction: Instruction::SubtractFrom { x: 4773 }, conditional: Some(Conditional::GreaterThan { y: 2385 }) }
    )]
    #[case(
        "acc = 3937 - acc",
        InstructionConditional { instruction: Instruction::SubtractFrom { x: 3937 }, conditional: None }
    )]
    fn test_parse_line(#[case] line: &str, #[case] expected: InstructionConditional) {
        assert_eq!(
            Into::<InstructionConditional>::into(line.to_string()),
            expected
        );
    }
}
