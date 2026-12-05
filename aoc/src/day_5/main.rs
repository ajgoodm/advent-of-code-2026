use std::collections::HashSet;
use std::iter::repeat_n;
use std::sync::LazyLock;

use itertools::Itertools;
use regex::Regex;

use utils::AocBufReader;

static DIGIT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(?<val>\d)\]$").unwrap());

static MULTIPLY_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[\*(?<val>\d)\]$").unwrap());

static DIVIDE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[/(?<val>\d)\]$").unwrap());

static REPLACE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(?<from>\d)->(?<to>\d)\]$").unwrap());

fn main() {
    println!(
        "part 1: {}",
        part_1(
            AocBufReader::from_string("aoc/src/day_5/data/part_1.txt")
                .next()
                .unwrap()
                .into()
        )
    );
    println!(
        "part 2: {}",
        part_2(
            AocBufReader::from_string("aoc/src/day_5/data/part_1.txt")
                .next()
                .unwrap()
                .into()
        )
    );
}

fn apply_button(mut start: String, button: &Button) -> String {
    match button {
        Button::Digit { val } => start.push(*val),
        Button::Multiply { val } => {
            let number = start.parse::<usize>().unwrap();
            start = (number * (val.to_digit(10u32).unwrap() as usize)).to_string();
        }
        Button::Divide { val } => {
            let number = start.parse::<usize>().unwrap();
            start = (number / (val.to_digit(10u32).unwrap() as usize)).to_string();
        }
        Button::Replace { from, to } => {
            start = start.replace(*from, &to.to_string());
        }
        Button::Octal => {
            let number = start.parse::<usize>().unwrap();
            start = format!("{number:o}");
        }
        Button::Backspace => {
            let n_chars = start.len();
            if n_chars <= 1 {
                start = "0".to_string();
            } else {
                start = start[..(n_chars - 1)].to_string()
            }
        }
    }
    start
}

fn apply_buttons(start: &str, buttons: Vec<&Button>) -> usize {
    let mut result = start.to_string();
    for button in buttons.into_iter() {
        result = apply_button(result, button);
    }
    result.parse::<usize>().unwrap()
}

fn part_1(microwave: Microwave) -> usize {
    repeat_n(0..microwave.n_buttons(), 3)
        .multi_cartesian_product()
        .map(|x| {
            let buttons = vec![
                &microwave.buttons[x[0]],
                &microwave.buttons[x[1]],
                &microwave.buttons[x[2]],
            ];
            apply_buttons("0", buttons)
        })
        .collect::<HashSet<usize>>()
        .into_iter()
        .sum()
}

fn part_2(microwave: Microwave) -> usize {
    let mut visited: HashSet<String> = HashSet::new();
    let mut to_visit: Vec<String> = vec!["0".to_string()];

    while let Some(next) = to_visit.pop() {
        for button in microwave.buttons.iter() {
            let mut candidate = apply_button(next.clone(), button);
            if candidate.len() > 4 {
                // the button didn't actually do anything
                candidate = next.clone();
            }

            if !visited.contains(&candidate) {
                visited.insert(candidate.clone());
                to_visit.push(candidate);
            }
        }
    }

    visited
        .into_iter()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<HashSet<usize>>()
        .into_iter()
        .sum()
}

#[derive(Debug)]
enum Button {
    Digit { val: char },
    Multiply { val: char },
    Divide { val: char },
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(s: &str) -> Self {
        if s == "[oct]" {
            Button::Octal
        } else if s == "[bksp]" {
            Button::Backspace
        } else if let Some(captures) = DIGIT_REGEX.captures(s) {
            Button::Digit {
                val: captures["val"].chars().next().unwrap(),
            }
        } else if let Some(captures) = MULTIPLY_REGEX.captures(s) {
            Button::Multiply {
                val: captures["val"].chars().next().unwrap(),
            }
        } else if let Some(captures) = DIVIDE_REGEX.captures(s) {
            Button::Divide {
                val: captures["val"].chars().next().unwrap(),
            }
        } else if let Some(captures) = REPLACE_REGEX.captures(s) {
            Button::Replace {
                from: captures["from"].chars().next().unwrap(),
                to: captures["to"].chars().next().unwrap(),
            }
        } else {
            panic!("could not match button {}", s)
        }
    }
}

struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn n_buttons(&self) -> usize {
        self.buttons.len()
    }
}

impl From<String> for Microwave {
    /// split and string and parse its buttons.
    /// here's an example:
    ///   [oct] [1->9] [*9] [*5] [/3] [6] [bksp] [9] [0->2]
    ///
    fn from(value: String) -> Self {
        Self {
            buttons: value.split_whitespace().map(|x| x.into()).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[9] [oct] [bksp]", 1)]
    #[case("[9] [/2] [/2]", 2)]
    fn test_apply_buttons(#[case] s: &str, #[case] expected: usize) {
        let microwave: Microwave = s.to_string().into();
        assert_eq!(
            apply_buttons("0", microwave.buttons.iter().collect()),
            expected
        );
    }

    #[test]
    fn test_part_1() {
        let microwave: Microwave = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string().into();
        assert_eq!(part_1(microwave), 4268)
    }

    #[test]
    fn test_part_2() {
        let microwave: Microwave = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string().into();
        assert_eq!(part_2(microwave), 35332647)
    }
}
