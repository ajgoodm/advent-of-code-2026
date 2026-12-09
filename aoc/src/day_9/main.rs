use std::collections::HashMap;
use std::sync::LazyLock;

use coord_2d::Coord2D;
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
    mb.solve_part_1();
    mb.print_time()
}

fn part_2(mut mb: Mainboard) -> usize {
    mb.solve_part_1();
    println!("there are {} remaining unknowns", mb.grid.find('.').len());
    mb.print_time()
}

struct Mainboard {
    grid: Grid<char>,
}

impl Mainboard {
    fn new(lines: impl Iterator<Item = String>) -> Self {
        Self {
            grid: Grid::from_line_iter(lines),
        }
    }

    fn solve_part_1(&mut self) {
        loop {
            let unknowns = self.grid.find('.');
            let mut to_update: Vec<(Coord2D<usize>, char)> = vec![];
            for coord in unknowns {
                let (can_go_up, must_go_up): (bool, bool) = {
                    if let Some(n) = coord.north() {
                        match self.grid.get(&n) {
                            Some(c) => {
                                if c == '.' {
                                    (true, false)
                                } else if matches!(c, '|' | 'F' | '7') {
                                    (true, true)
                                } else {
                                    (false, false)
                                }
                            }
                            None => (false, false),
                        }
                    } else {
                        (false, false)
                    }
                };
                let (can_go_right, must_go_right): (bool, bool) = {
                    let e = coord.east();
                    match self.grid.get(&e) {
                        Some(e) => {
                            if e == '.' {
                                (true, false)
                            } else if matches!(e, '-' | '7' | 'J') {
                                (true, true)
                            } else {
                                (false, false)
                            }
                        }
                        None => (false, false),
                    }
                };
                let (can_go_down, must_go_down): (bool, bool) = {
                    let s = coord.south();
                    match self.grid.get(&s) {
                        Some(s) => {
                            if s == '.' {
                                (true, false)
                            } else if matches!(s, '|' | 'L' | 'J') {
                                (true, true)
                            } else {
                                (false, false)
                            }
                        }
                        None => (false, false),
                    }
                };
                let (can_go_left, must_go_left): (bool, bool) = {
                    if let Some(w) = coord.west() {
                        match self.grid.get(&w) {
                            Some(w) => {
                                if w == '.' {
                                    (true, false)
                                } else if matches!(w, '-' | 'F' | 'L') {
                                    (true, true)
                                } else {
                                    (false, false)
                                }
                            }
                            None => (false, false),
                        }
                    } else {
                        (false, false)
                    }
                };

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
}
