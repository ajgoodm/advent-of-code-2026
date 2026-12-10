use std::collections::HashSet;

use coord_2d::Coord2D;
use direction::CardinalDirection;
use grid::Grid;
use utils::{shortest_path_length, AocBufReader, DijkstraSearchable};

fn main() {
    println!(
        "part 1: {}",
        part_1(parse_input(AocBufReader::from_string(
            "aoc/src/day_10/data/part_1.txt"
        )))
    );
    println!(
        "part 2: {}",
        part_2(parse_input(AocBufReader::from_string(
            "aoc/src/day_10/data/part_1.txt"
        )))
    );
}

/// By manually inspecting the inputs, the
/// robots are all in their own zone and can't
/// actually interfere with each other so
/// this part is just finding the minimum path
/// for each robot and summing their lengths.
/// Phew.
fn part_1(maps: Vec<Map>) -> usize {
    maps.into_iter()
        .map(|map| {
            map.robots
                .iter()
                .map(|r| {
                    shortest_path_length(
                        map.clone(),
                        r.clone(),
                        map.shelters.iter().cloned().collect(),
                    )
                    .unwrap()
                })
                .sum::<usize>()
        })
        .product()
}

fn part_2(maps: Vec<Map>) -> usize {
    maps.into_iter()
        .map(|map| {
            let start = map.robots.clone();
            let shelters = map.shelters.clone();

            let end: Vec<Coord2D<usize>> = start
                .iter()
                .map(|r| {
                    shelters
                        .iter()
                        .filter_map(|s| {
                            shortest_path_length(map.clone(), r.clone(), HashSet::from([s.clone()]))
                                .map(|_| s.clone())
                        })
                        .next()
                        .unwrap()
                })
                .collect();

            println!("{:?}", end);
            shortest_path_length(map.to_part_2(), start, HashSet::from([end])).unwrap()
        })
        .product()
}

fn parse_input(input: impl Iterator<Item = String>) -> Vec<Map> {
    let mut result = vec![];
    let mut lines: Vec<String> = vec![];
    for line in input {
        if line.trim().is_empty() {
            result.push(Map::new(lines.into_iter()));
            lines = vec![];
        } else {
            lines.push(line);
        }
    }

    result.push(Map::new(lines.into_iter()));
    result
}

#[derive(Debug, Clone)]
struct Map {
    map: Grid<char>,
    robots: Vec<Coord2D<usize>>,
    shelters: Vec<Coord2D<usize>>,
}

impl Map {
    fn new(lines: impl Iterator<Item = String>) -> Self {
        let mut map = Grid::from_line_iter(lines);
        let robots: Vec<_> = map.find('@').into_iter().collect();
        for coord in robots.iter() {
            map.set('.', coord.row, coord.col);
        }

        let shelters: Vec<_> = map.find('S').into_iter().collect();
        Self {
            map,
            robots,
            shelters,
        }
    }

    fn to_part_2(&self) -> MapPart2 {
        MapPart2 {
            map: self.map.clone(),
        }
    }
}

impl DijkstraSearchable for Map {
    type Node = Coord2D<usize>;
    type Cost = usize;

    fn neighbors(
        &self,
        previous: &Self::Node,
        previous_cost: Self::Cost,
    ) -> Vec<(Self::Node, Self::Cost)> {
        previous
            .cardinal_neighbors()
            .into_iter()
            .filter_map(|x| match self.map.get(&x) {
                None => None,
                Some(c) => {
                    if matches!(c, '.' | 'S') {
                        Some((x, previous_cost + 1))
                    } else {
                        None
                    }
                }
            })
            .collect()
    }
}

#[derive(Clone)]
struct MapPart2 {
    map: Grid<char>,
}

impl DijkstraSearchable for MapPart2 {
    type Node = Vec<Coord2D<usize>>;
    type Cost = usize;

    fn neighbors(
        &self,
        previous: &Self::Node,
        previous_cost: Self::Cost,
    ) -> Vec<(Self::Node, Self::Cost)> {
        CardinalDirection::ALL
            .into_iter()
            .map(|dir| {
                let result = previous
                    .clone()
                    .into_iter()
                    .map(|r| match r.adjacent(&dir) {
                        Some(new) => match self.map.get(&new) {
                            Some(c) => {
                                if matches!(c, '.' | 'S') {
                                    new
                                } else {
                                    r
                                }
                            }
                            None => r,
                        },
                        None => r,
                    })
                    .collect();
                (result, previous_cost + 1)
            })
            .collect()
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let maps = parse_input(
            [
                "###################",
                "#@#...#@....#@....#",
                "#.#.#.#.###.#.#####",
                "#...#.#.#.#.#.#...#",
                "#.#####.#.#.#.#.#.#",
                "#....S#...#S#...#S#",
                "###################",
                "",
                "#########################",
                "#@..#.#@....#@..#.#@....#",
                "#.###.#.#####.#.#.#####.#",
                "#.....#.#...#.#.#.#.#...#",
                "#####.#.#.###.###.#.#.###",
                "#....S#....S#....S#....S#",
                "#########################",
                "",
                "#########################",
                "#@..#...#@....#.#@......#",
                "#.#.#.#.#.#####.#.#.#####",
                "#.#...#.#.#.....#.#.....#",
                "#.#######.#.###.#.#####.#",
                "#...#...#.#...#.#.#...#.#",
                "#.#.#.###.###.#.#.###.#.#",
                "#.#....S#.....#S#...#..S#",
                "#########################",
            ].into_iter().map(|x| x.to_string())
        );

        assert_eq!(part_1(maps), 48384);
    }

    #[test]
    fn test_part_2() {
        let maps = parse_input(
            [
                "###################",
                "#@#...#@....#@....#",
                "#.#.#.#.###.#.#####",
                "#...#.#.#.#.#.#...#",
                "#.#####.#.#.#.#.#.#",
                "#....S#...#S#...#S#",
                "###################",
                "",
                "#########################",
                "#@..#.#@....#@..#.#@....#",
                "#.###.#.#####.#.#.#####.#",
                "#.....#.#...#.#.#.#.#...#",
                "#####.#.#.###.###.#.#.###",
                "#....S#....S#....S#....S#",
                "#########################",
                "",
                "#########################",
                "#@..#...#@....#.#@......#",
                "#.#.#.#.#.#####.#.#.#####",
                "#.#...#.#.#.....#.#.....#",
                "#.#######.#.###.#.#####.#",
                "#...#...#.#...#.#.#...#.#",
                "#.#.#.###.###.#.#.###.#.#",
                "#.#....S#.....#S#...#..S#",
                "#########################",
            ].into_iter().map(|x| x.to_string())
        );

        assert_eq!(part_2(maps), 11424);
    }
}
