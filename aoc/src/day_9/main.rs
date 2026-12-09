use std::collections::HashMap;
use std::sync::LazyLock;

use coord_2d::Coord2D;
use direction::CardinalDirection;
use grid::Grid;
use utils::AocBufReader;

static BASE_PRINT_TIMES: LazyLock<HashMap<char, usize>> =
    LazyLock::new(|| HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]));

fn main() {
    println!(
        "part 1: {}",
        part_1(Mainboard::new(AocBufReader::from_string(
            "aoc/src/day_9/data/part_1.txt"
        )))
    );
    println!(
        "part 2: {}",
        part_2(Mainboard::new(AocBufReader::from_string(
            "aoc/src/day_9/data/part_1.txt"
        )))
    );
}

fn part_1(mut mb: Mainboard) -> usize {
    mb.deduce();
    mb.print_time()
}

fn part_2(mut mb: Mainboard) -> usize {
    mb.deduce();
    mb.part_2().unwrap()
}

#[derive(Clone)]
struct Mainboard {
    grid: Grid<char>,
}

impl Mainboard {
    fn new(lines: impl Iterator<Item = String>) -> Self {
        Self {
            grid: Grid::from_line_iter(lines),
        }
    }

    fn part_2(&self) -> Option<usize> {
        if self.verify() {
            return Some(self.print_time());
        }

        if let Some((next, chars)) = self.to_end() {
            let candidates = BoardCandidates {
                board: self,
                to_mutate: next,
                chars,
            };
            candidates.filter_map(|c| c.part_2()).next()
        } else {
            None
        }
    }

    fn to_end(&self) -> Option<(Coord2D<usize>, Vec<char>)> {
        let start = Coord2D::new(0usize, 0);
        let mut current_coord = start.clone();
        let mut dir_to = CardinalDirection::East;
        loop {
            if !self.can_go(&current_coord, &dir_to) {
                return None;
            }

            current_coord = current_coord.adjacent(&dir_to).unwrap();
            if current_coord == start {
                return None;
            }

            let current_char = self.grid.get(&current_coord).unwrap();
            if current_char == '.' {
                match dir_to {
                    CardinalDirection::North => return Some((current_coord, vec!['|', '7', 'F'])),
                    CardinalDirection::East => return Some((current_coord, vec!['-', 'J', '7'])),
                    CardinalDirection::South => return Some((current_coord, vec!['|', 'J', 'L'])),
                    CardinalDirection::West => return Some((current_coord, vec!['-', 'F', 'L'])),
                }
            }

            dir_to = match (current_char, dir_to) {
                ('L', CardinalDirection::South) => CardinalDirection::East,
                ('L', CardinalDirection::West) => CardinalDirection::North,
                ('F', CardinalDirection::North) => CardinalDirection::East,
                ('F', CardinalDirection::West) => CardinalDirection::South,
                ('7', CardinalDirection::East) => CardinalDirection::South,
                ('7', CardinalDirection::North) => CardinalDirection::West,
                ('J', CardinalDirection::South) => CardinalDirection::West,
                ('J', CardinalDirection::East) => CardinalDirection::North,
                ('-', CardinalDirection::East) => CardinalDirection::East,
                ('-', CardinalDirection::West) => CardinalDirection::West,
                ('|', CardinalDirection::North) => CardinalDirection::North,
                ('|', CardinalDirection::South) => CardinalDirection::South,
                _ => panic!(),
            };
        }
    }

    fn verify(&self) -> bool {
        if !self.grid.find('.').is_empty() {
            return false;
        };

        let start = Coord2D::new(0usize, 0);

        let n_tiles = self.grid.n_rows * self.grid.n_cols - self.grid.find('#').len();
        let mut n_visited: usize = 0;
        let mut current_coord = start.clone();
        let mut dir_to = CardinalDirection::East;
        loop {
            if !self.can_go(&current_coord, &dir_to) {
                break;
            }
            n_visited += 1;
            current_coord = current_coord.adjacent(&dir_to).unwrap();

            if current_coord == start {
                break;
            }
            let current_char = self.grid.get(&current_coord).unwrap();
            dir_to = match (current_char, dir_to) {
                ('L', CardinalDirection::South) => CardinalDirection::East,
                ('L', CardinalDirection::West) => CardinalDirection::North,
                ('F', CardinalDirection::North) => CardinalDirection::East,
                ('F', CardinalDirection::West) => CardinalDirection::South,
                ('7', CardinalDirection::East) => CardinalDirection::South,
                ('7', CardinalDirection::North) => CardinalDirection::West,
                ('J', CardinalDirection::South) => CardinalDirection::West,
                ('J', CardinalDirection::East) => CardinalDirection::North,
                ('-', CardinalDirection::East) => CardinalDirection::East,
                ('-', CardinalDirection::West) => CardinalDirection::West,
                ('|', CardinalDirection::North) => CardinalDirection::North,
                ('|', CardinalDirection::South) => CardinalDirection::South,
                _ => panic!(),
            };
        }

        n_visited == n_tiles
    }

    fn can_go(&self, from: &Coord2D<usize>, dir: &CardinalDirection) -> bool {
        if let Some(to) = from.adjacent(dir) {
            if let Some(c) = self.grid.get(&to) {
                match dir {
                    CardinalDirection::North => matches!(c, '.' | '|' | 'F' | '7'),
                    CardinalDirection::East => matches!(c, '.' | '-' | '7' | 'J'),
                    CardinalDirection::South => matches!(c, '.' | '|' | 'L' | 'J'),
                    CardinalDirection::West => matches!(c, '.' | '-' | 'F' | 'L'),
                }
            } else {
                false
            }
        } else {
            false
        }
    }

    fn must_go(&self, from: &Coord2D<usize>, dir: &CardinalDirection) -> bool {
        if let Some(to) = from.adjacent(dir) {
            if let Some(c) = self.grid.get(&to) {
                match dir {
                    CardinalDirection::North => matches!(c, '|' | 'F' | '7'),
                    CardinalDirection::East => matches!(c, '-' | '7' | 'J'),
                    CardinalDirection::South => matches!(c, '|' | 'L' | 'J'),
                    CardinalDirection::West => matches!(c, '-' | 'F' | 'L'),
                }
            } else {
                false
            }
        } else {
            false
        }
    }

    fn deduce(&mut self) {
        loop {
            let unknowns = self.grid.find('.');
            let mut to_update: Vec<(Coord2D<usize>, char)> = vec![];
            for coord in unknowns {
                let (can_go_up, must_go_up): (bool, bool) = (
                    self.can_go(&coord, &CardinalDirection::North),
                    self.must_go(&coord, &CardinalDirection::North),
                );
                let (can_go_right, must_go_right): (bool, bool) = (
                    self.can_go(&coord, &CardinalDirection::East),
                    self.must_go(&coord, &CardinalDirection::East),
                );
                let (can_go_down, must_go_down): (bool, bool) = (
                    self.can_go(&coord, &CardinalDirection::South),
                    self.must_go(&coord, &CardinalDirection::South),
                );
                let (can_go_left, must_go_left): (bool, bool) = (
                    self.can_go(&coord, &CardinalDirection::West),
                    self.must_go(&coord, &CardinalDirection::West),
                );

                match (can_go_up, can_go_right, can_go_down, can_go_left) {
                    (true, true, false, false) => {
                        to_update.push((coord.clone(), 'L'));
                    }
                    (false, true, true, false) => {
                        to_update.push((coord.clone(), 'F'));
                    }
                    (false, false, true, true) => {
                        to_update.push((coord.clone(), '7'));
                    }
                    (true, false, false, true) => {
                        to_update.push((coord.clone(), 'J'));
                    }
                    (true, false, true, false) => {
                        to_update.push((coord.clone(), '|'));
                    }
                    (false, true, false, true) => {
                        to_update.push((coord.clone(), '-'));
                    }
                    _ => (),
                }

                match (must_go_up, must_go_right, must_go_down, must_go_left) {
                    (true, true, false, false) => {
                        to_update.push((coord, 'L'));
                    }
                    (false, true, true, false) => {
                        to_update.push((coord, 'F'));
                    }
                    (false, false, true, true) => {
                        to_update.push((coord, '7'));
                    }
                    (true, false, false, true) => {
                        to_update.push((coord, 'J'));
                    }
                    (true, false, true, false) => {
                        to_update.push((coord, '|'));
                    }
                    (false, true, false, true) => {
                        to_update.push((coord, '-'));
                    }
                    _ => (),
                }
            }

            if to_update.is_empty() {
                break;
            }

            for (coord, c) in to_update {
                self.grid.set(c, coord.row, coord.col);
            }
        }
    }

    fn print_time(&self) -> usize {
        self.grid
            .coords_and_vals::<usize>()
            .filter(|(_, c)| c != &'#' && c != &'.')
            .map(|(coord, c)| {
                let base = *BASE_PRINT_TIMES.get(&c).unwrap();
                let position_factor: usize = 1 + coord.row + coord.col * 1_000;
                base * position_factor
            })
            .sum()
    }
}

struct BoardCandidates<'a> {
    board: &'a Mainboard,
    to_mutate: Coord2D<usize>,
    chars: Vec<char>,
}

impl Iterator for BoardCandidates<'_> {
    type Item = Mainboard;

    fn next(&mut self) -> Option<Mainboard> {
        match self.chars.pop() {
            Some(c) => {
                let mut mb = self.board.clone();
                mb.grid.set(c, self.to_mutate.row, self.to_mutate.col);
                Some(mb)
            }
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_time_1() {
        let mb = Mainboard::new(["F-7", "|#|", "L-J"].into_iter().map(|x| x.to_string()));
        assert_eq!(mb.print_time(), 50104)
    }

    #[test]

    fn test_print_time_2() {
        let mb = Mainboard::new(
            [
                "F7F-.....7",
                "|||F..|L..",
                "..||FJL-..",
                "...LJF-..J",
                "L..7#L..-7",
                "F..JF-.F7|",
                "|F7#L..|||",
                "|||F...JLJ",
                "||||..---7",
                "LJLJL----J",
            ]
            .into_iter()
            .map(|x| x.to_string()),
        );
        assert_eq!(mb.print_time(), 1853455)
    }

    #[test]
    fn test_part_1() {
        let mb = Mainboard::new(
            [
                "..........",
                ".|.F..|...",
                "..|....-..",
                "...L.F-..J",
                "L...#...-.",
                ".....-...|",
                "..7#L..|..",
                "|.........",
                "..||..-.-.",
                "..........",
            ]
            .into_iter()
            .map(|x| x.to_string()),
        );
        assert_eq!(part_1(mb), 1853455);
    }

    #[test]
    fn test_part_2() {
        let mb = Mainboard::new(
            [
                "..........",
                ".|.F..|...",
                "..|....-..",
                "...L.F-..J",
                "L...#...-.",
                ".....-...|",
                "..7#L..|..",
                "|.........",
                "..||..-.-.",
                "..........",
            ]
            .into_iter()
            .map(|x| x.to_string()),
        );
        assert_eq!(part_2(mb), 2663193);
    }

    #[test]
    fn test_verify_1() {
        let mb = Mainboard::new(["F-7", "|#|", "L-J"].into_iter().map(|x| x.to_string()));
        assert!(mb.verify());
    }

    #[test]
    fn test_verify_2() {
        let mb = Mainboard::new(["F-L", "|#|", "L-J"].into_iter().map(|x| x.to_string()));
        assert!(!mb.verify());
    }

    #[test]
    fn test_verify_3() {
        let mb = Mainboard::new(["F-L", "L-J", "---"].into_iter().map(|x| x.to_string()));
        assert!(!mb.verify());
    }

    #[test]
    fn test_verify_4() {
        let mb = Mainboard::new(
            [
                "F7F-7F7F-7",
                "|||FJ||L7|",
                "||||FJL-J|",
                "|LJLJF---J",
                "L--7#L---7",
                "F--JF-7F7|",
                "|F7#L7||||",
                "|||F7|LJLJ",
                "|||||L---7",
                "LJLJL----J",
            ]
            .into_iter()
            .map(|x| x.to_string()),
        );
        assert!(mb.verify());
    }
}
