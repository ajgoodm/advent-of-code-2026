use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use itertools::Itertools;
use regex::Regex;

use coord_2d::Coord2D;
use direction::CardinalDirection;
use grid::Grid;
use utils::{shortest_path_length, AocBufReader, DijkstraSearchable};

static ROOM_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^Room "(?<room>.)":$"#).unwrap());

fn main() {
    println!(
        "part 1: {}",
        part_1(parse_input(AocBufReader::from_string(
            "aoc/src/day_12/data/part_1.txt"
        )))
    );
}

/// In typical advent of code fashion, our input for day 12 is nice.
/// All of our mundane room templates have doors only in the middle
/// of each wall.
fn part_1(rooms: HashMap<char, Room>) -> usize {
    let mut abstract_rooms: HashMap<char, AbstractRoom> = rooms
        .iter()
        .map(|(c, r)| (*c, AbstractRoom::from_mundane_room(&r.mundane)))
        .collect();

    for _ in 0..9 {
        abstract_rooms = AbstractRoom::from_recursion_room(&abstract_rooms, &rooms);
    }

    abstract_rooms[&'T'].distances[&(CardinalDirection::West, CardinalDirection::East)].unwrap()
}

fn border_cells(grid: &Grid<char>) -> Vec<(Coord2D<usize>, CardinalDirection)> {
    let mut result: Vec<(Coord2D<usize>, CardinalDirection)> = vec![];
    for col in 0..grid.n_cols {
        result.push((Coord2D::new(0, col), CardinalDirection::North));
        result.push((Coord2D::new(grid.n_rows - 1, col), CardinalDirection::South));
    }
    for row in 0..grid.n_rows {
        result.push((Coord2D::new(row, 0), CardinalDirection::West));
        result.push((Coord2D::new(row, grid.n_cols - 1), CardinalDirection::East));
    }
    result
}

fn middle_cell(grid: &Grid<char>, dir: CardinalDirection) -> Coord2D<usize> {
    match dir {
        CardinalDirection::North => Coord2D::new(0, grid.n_cols / 2),
        CardinalDirection::South => Coord2D::new(grid.n_rows - 1, grid.n_cols / 2),
        CardinalDirection::West => Coord2D::new(grid.n_rows / 2, 0),
        CardinalDirection::East => Coord2D::new(grid.n_rows / 2, grid.n_cols - 1),
    }
}

#[derive(Debug)]
struct AbstractRoom {
    distances: HashMap<(CardinalDirection, CardinalDirection), Option<usize>>,
}

impl AbstractRoom {
    fn from_mundane_room(m: &Grid<char>) -> Self {
        let mundane_room = MundaneRoom(m.clone());

        let north_door: Coord2D<usize> = m
            .find('.')
            .into_iter()
            .filter(|c| c.row == 0)
            .exactly_one()
            .unwrap();
        let east_door: Coord2D<usize> = m
            .find('.')
            .into_iter()
            .filter(|c| c.col == m.n_cols - 1)
            .exactly_one()
            .unwrap();
        let south_door: Coord2D<usize> = m
            .find('.')
            .into_iter()
            .filter(|c| c.row == m.n_rows - 1)
            .exactly_one()
            .unwrap();
        let west_door = m
            .find('.')
            .into_iter()
            .filter(|c| c.col == 0)
            .exactly_one()
            .unwrap();

        let all_doors = [
            (north_door, CardinalDirection::North),
            (east_door, CardinalDirection::East),
            (south_door, CardinalDirection::South),
            (west_door, CardinalDirection::West),
        ];
        let mut distances: HashMap<(CardinalDirection, CardinalDirection), Option<usize>> =
            HashMap::new();
        for ii in 0..4 {
            for jj in 0..4 {
                if ii == jj {
                    continue;
                }

                let (from_door, from_dir) = all_doors[ii].clone();
                let (to_door, to_dir) = all_doors[jj].clone();

                distances.insert(
                    (from_dir, to_dir),
                    shortest_path_length(&mundane_room, from_door, HashSet::from([to_door])),
                );
            }
        }
        Self { distances }
    }

    fn is_live_door(&self, from: CardinalDirection) -> bool {
        CardinalDirection::ALL
            .into_iter()
            .filter(|to| to != &from)
            .any(|to| matches!(self.distances.get(&(from, to)), Some(Some(_))))
    }

    fn from_recursion_room(
        previous: &HashMap<char, AbstractRoom>,
        rooms: &HashMap<char, Room>,
    ) -> HashMap<char, AbstractRoom> {
        let mut result: HashMap<char, AbstractRoom> = HashMap::new();
        for (name, room) in rooms.iter() {
            let grid = &room.recursive;
            let recursive_room = RecursiveRoom {
                grid,
                abstract_rooms: previous,
            };

            // The input is very, very nice! Edge doors that are off center never even
            // leave the cell they're in. They dead-end early within their cell.
            for (coord, dir) in border_cells(grid) {
                if coord == middle_cell(grid, dir) {
                    continue;
                }
                let sub = grid.get(&coord).unwrap();
                if previous[&sub].is_live_door(dir) {
                    panic!();
                }
            }

            let all_doors = CardinalDirection::ALL.map(|dir| (middle_cell(grid, dir), dir));
            let mut distances: HashMap<(CardinalDirection, CardinalDirection), Option<usize>> =
                HashMap::new();
            for (from_coord, from_dir) in all_doors.iter() {
                for (to_coord, to_dir) in all_doors.iter() {
                    if from_coord == to_coord {
                        continue;
                    }
                    distances.insert(
                        (*from_dir, *to_dir),
                        shortest_path_length(
                            &recursive_room,
                            (from_coord.clone(), *from_dir),
                            HashSet::from([(to_coord.clone(), *to_dir)]),
                        ),
                    );
                }
            }

            result.insert(*name, AbstractRoom { distances });
        }

        result
    }
}

struct MundaneRoom(Grid<char>);

impl DijkstraSearchable for &MundaneRoom {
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
            .filter_map(|n| match self.0.get(&n) {
                Some(c) => {
                    if c == '.' {
                        Some((n, previous_cost + 1))
                    } else {
                        None
                    }
                }
                None => None,
            })
            .collect()
    }
}

struct RecursiveRoom<'a> {
    grid: &'a Grid<char>,
    abstract_rooms: &'a HashMap<char, AbstractRoom>,
}

impl DijkstraSearchable for &RecursiveRoom<'_> {
    // a position in the grid and which door we're at.
    type Node = (Coord2D<usize>, CardinalDirection);
    type Cost = usize;

    fn neighbors(
        &self,
        previous: &Self::Node,
        previous_cost: Self::Cost,
    ) -> Vec<(Self::Node, Self::Cost)> {
        let (coord, from_dir) = previous;
        let c = self.grid.get(coord).unwrap();
        let current_room = self.abstract_rooms.get(&c).unwrap();

        let mut result: Vec<(Self::Node, Self::Cost)> = vec![];
        for to_dir in CardinalDirection::ALL.into_iter().filter(|x| x != from_dir) {
            if let Some(Some(distance)) = current_room.distances.get(&(*from_dir, to_dir)) {
                result.push(((coord.clone(), to_dir), previous_cost + distance));
            }
        }

        if let Some(back) = coord.adjacent(from_dir) {
            if self.grid.get(&back).is_some() {
                result.push(((back, from_dir.reverse()), previous_cost + 1))
            }
        }

        result
    }
}

struct Room {
    name: char,
    recursive: Grid<char>,
    mundane: Grid<char>,
}

fn parse_input(mut lines: impl Iterator<Item = String>) -> HashMap<char, Room> {
    let mut rooms: Vec<Room> = vec![];
    let mut room_lines: Vec<String> = vec![lines.next().unwrap()];
    for line in lines {
        if ROOM_REGEX.is_match(&line) {
            rooms.push(parse_room(room_lines.into_iter()));
            room_lines = vec![line];
        } else {
            room_lines.push(line);
        }
    }
    rooms.push(parse_room(room_lines.into_iter()));
    rooms.into_iter().map(|r| (r.name, r)).collect()
}

fn parse_room(mut lines: impl Iterator<Item = String>) -> Room {
    let first = lines.next().unwrap();
    let room_str = &ROOM_REGEX.captures(&first).unwrap()["room"];
    let name = room_str.chars().next().unwrap();

    // clear a blank line
    lines.next();
    let mut recursive_lines: Vec<String> = vec![];
    loop {
        let l = lines.next().unwrap();
        if l.trim().is_empty() {
            break;
        }
        recursive_lines.push(l)
    }

    let recursive = Grid::from_line_iter(recursive_lines.into_iter());
    let mundane = Grid::from_line_iter(lines.filter(|l| !l.trim().is_empty()));

    Room {
        name,
        recursive,
        mundane,
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let rooms = parse_input([
            "Room \"T\":",
            "",
            "92tt9",
            "2929t",
            "TTt2T",
            "ttt29",
            "99t9t",
            "",
            "##.##",
            "##..#",
            "..#..",
            "#...#",
            "##.##",
            "",
            "",
            "Room \"t\":",
            "",
            "t9tt9",
            "9t2tt",
            "t9t9t",
            "tt22t",
            "9tt29",
            "",
            "##.##",
            "##..#",
            "..#..",
            "#..##",
            "##.##",
            "",
            "",
            "Room \"9\":",
            "",
            "92229",
            "ttt9t",
            "t2ttt",
            "t9t29",
            "9tt9t",
            "",
            "##.##",
            "###.#",
            "..#..",
            "#.###",
            "##.##",
            "",
            "",
            "Room \"2\":",
            "",
            "92299",
            "222t2",
            "222t2",
            "9t222",
            "29229",
            "",
            "##.##",
            "#..##",
            "..#..",
            "##..#",
            "##.##",
        ].into_iter().map(|x| x.to_string()));
        assert_eq!(part_1(rooms), 19472200);
    }
}
