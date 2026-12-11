use std::sync::LazyLock;

use regex::Regex;

use span_1d::Span1D;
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
        part_1(
            AocBufReader::from_string("aoc/src/day_11/data/part_1.txt")
                .map(|x| x.into())
                .collect()
        )
    );
    println!(
        "part 2: {}",
        part_2(
            AocBufReader::from_string("aoc/src/day_11/data/part_1.txt")
                .map(|x| x.into())
                .collect()
        )
    );
}

fn part_1(conditional_instructions: Vec<ConditionalInstruction>) -> isize {
    let mut acc: isize = 2026;
    for ci in conditional_instructions {
        if let Some(conditional) = ci.conditional {
            if !conditional.evaluate(&acc) {
                continue;
            }
        }
        acc = ci.instruction.evaluate(acc);
    }

    acc
}

fn part_2(conditional_instructions: Vec<ConditionalInstruction>) -> usize {
    let mut intervals: Vec<Span1D<isize>> = vec![Span1D::new(2026, 1)];
    for ci in conditional_instructions.into_iter().rev() {
        let mut new_intervals: Vec<Span1D<isize>> = vec![];
        if let Some(conditional) = ci.conditional {
            for interval in intervals {
                let preimage = ci.instruction.preimage(&interval);
                if let Some(trimmed) = conditional.trim_interval(preimage) {
                    new_intervals.push(trimmed);
                }

                if let Some(trimmed) = conditional.negation().trim_interval(interval) {
                    new_intervals.push(trimmed)
                }
            }
        } else {
            for interval in intervals {
                new_intervals.push(ci.instruction.preimage(&interval))
            }
        }

        intervals = Span1D::coalesce(new_intervals);
    }
    intervals.iter().map(|i| i.len).sum()
}

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    Add { x: isize },
    SubtractFrom { x: isize },
}

impl Instruction {
    fn evaluate(&self, acc: isize) -> isize {
        match self {
            Self::Add { x } => acc + *x,
            Self::SubtractFrom { x } => x - acc,
        }
    }

    fn preimage(&self, i: &Span1D<isize>) -> Span1D<isize> {
        match self {
            Self::Add { x } => Span1D::new(i.start - x, i.len),
            Self::SubtractFrom { x } => Span1D::new(x - (i.end() - 1), i.len),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Conditional {
    GreaterThan { y: isize },
    LessThan { y: isize },
}

impl Conditional {
    fn evaluate(&self, acc: &isize) -> bool {
        match self {
            Self::GreaterThan { y } => acc > y,
            Self::LessThan { y } => acc < y,
        }
    }

    fn negation(&self) -> Self {
        match self {
            Self::GreaterThan { y } => Self::LessThan { y: *y + 1 },
            Self::LessThan { y } => Self::GreaterThan { y: *y - 1 },
        }
    }

    /// return the part of interval (if any) for which self is true
    fn trim_interval(&self, interval: Span1D<isize>) -> Option<Span1D<isize>> {
        match self {
            Self::LessThan { y } => {
                if interval.start >= *y {
                    None
                } else {
                    let new_end = interval.end().min(*y);
                    let new_len = new_end - interval.start;
                    Some(Span1D {
                        start: interval.start,
                        len: new_len as usize,
                    })
                }
            }
            Self::GreaterThan { y } => {
                if (interval.end() - 1) <= *y {
                    None
                } else {
                    let new_start = interval.start.max(*y + 1);
                    let new_len = interval.end() - new_start;
                    Some(Span1D {
                        start: new_start,
                        len: new_len as usize,
                    })
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ConditionalInstruction {
    instruction: Instruction,
    conditional: Option<Conditional>,
}

impl From<String> for ConditionalInstruction {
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
            ConditionalInstruction {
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
            ConditionalInstruction {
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
        ConditionalInstruction { instruction: Instruction::Add { x: 48 }, conditional: Some(Conditional::LessThan { y: 460 }) }
    )]
    #[case(
        "acc = acc + -359",
        ConditionalInstruction { instruction: Instruction::Add { x: -359 }, conditional: None }
    )]
    #[case(
        "acc = 4773 - acc if acc > 2385",
        ConditionalInstruction { instruction: Instruction::SubtractFrom { x: 4773 }, conditional: Some(Conditional::GreaterThan { y: 2385 }) }
    )]
    #[case(
        "acc = 3937 - acc",
        ConditionalInstruction { instruction: Instruction::SubtractFrom { x: 3937 }, conditional: None }
    )]
    fn test_parse_line(#[case] line: &str, #[case] expected: ConditionalInstruction) {
        assert_eq!(
            Into::<ConditionalInstruction>::into(line.to_string()),
            expected
        );
    }

    #[test]
    fn test_part_2() {
        let conditional_instructions: Vec<ConditionalInstruction> = [
            "acc = acc + 48 if acc < 460",
            "acc = 1538 - acc",
            "acc = 2109 - acc if acc > 1055",
            "acc = acc + 513",
            "acc = acc + -8 if acc > 1554",
            "acc = 3937 - acc",
            "acc = 4773 - acc if acc > 2385",
            "acc = acc + 1 if acc > 2380",
            "acc = 4765 - acc if acc < 2382",
            "acc = acc + -1 if acc < 2384",
            "acc = 4769 - acc if acc < 2385",
            "acc = acc + -359",
        ]
        .into_iter()
        .map(|x| x.to_string().into())
        .collect();
        assert_eq!(part_2(conditional_instructions), 40);
    }

    #[rstest]
    #[case(Instruction::Add {x: 2}, Span1D::new(0, 4), Span1D::new(-2, 4))]
    #[case(Instruction::SubtractFrom { x: 2 }, Span1D::new(0, 4), Span1D::new(-1, 4))]
    fn test_preimage(
        #[case] instruction: Instruction,
        #[case] interval: Span1D<isize>,
        #[case] expected: Span1D<isize>,
    ) {
        assert_eq!(instruction.preimage(&interval), expected);
    }
}
