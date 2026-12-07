use std::collections::{HashMap, HashSet};

use utils::{shortest_path_length, AocBufReader, DijkstraSearchable};

fn main() {
    println!(
        "part 1: {}",
        part_1(Map::new(AocBufReader::from_string(
            "aoc/src/day_6/data/part_1.txt"
        )))
    );
    let (row, col) = part_2(
        Map::new(AocBufReader::from_string("aoc/src/day_6/data/part_1.txt")),
        2026,
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
    );

    println!("part 2: {},{}", row, col);
}

fn part_1(mut map: Map) -> usize {
    while map.n_nodes() > 1 {
        map.erode();
    }

    *map.to_from.keys().next().unwrap()
}

fn part_2(map: Map, needle: usize, three_points: [(usize, (usize, usize)); 3]) -> (usize, usize) {
    let mut known_points: Vec<(usize, (usize, usize))> = three_points.into();

    for xx in map.to_from.keys() {
        if let Some((row, col)) = part_2_inner(&map, *xx, &known_points) {
            known_points.push((*xx, (row, col)))
        }

        if let Some((row, col)) = part_2_inner(&map, needle, &known_points) {
            return (row, col);
        }
    }

    panic!("we've reached the end");
}

fn part_2_inner(
    map: &Map,
    needle: usize,
    points: &[(usize, (usize, usize))],
) -> Option<(usize, usize)> {
    let mut points_iter = points.iter();
    let (first, coords_1) = points_iter.next().unwrap();
    let mut candidates = part_2_candidates(
        *coords_1,
        shortest_path_length(map, *first, [needle].into()).unwrap(),
    );

    for (next, coords) in points_iter {
        let to_intersect = part_2_candidates(
            *coords,
            shortest_path_length(map, *next, [needle].into()).unwrap(),
        );
        candidates.retain(|x| to_intersect.contains(x));
    }

    if candidates.len() != 1 {
        None
    } else {
        Some(candidates.into_iter().next().unwrap())
    }
}

fn part_2_candidates(origin: (usize, usize), manhattan_dist: usize) -> HashSet<(usize, usize)> {
    let start_row = origin.0 as isize;
    let start_col = origin.1 as isize;
    let dist = manhattan_dist as isize;

    (0..=dist)
        .flat_map(|rise| {
            let run = dist - rise;
            [
                (start_row + rise, start_col + run),
                (start_row + rise, start_col - run),
                (start_row - rise, start_col + run),
                (start_row - rise, start_col - run),
            ]
            .into_iter()
            .filter(|(row, col)| *row >= 0 && *col >= 0)
            .collect::<HashSet<_>>()
        })
        .map(|(row, col)| (row as usize, col as usize))
        .collect()
}

#[derive(Debug, Clone)]
struct Map {
    to_from: HashMap<usize, HashSet<usize>>,
}

impl Map {
    fn n_nodes(&self) -> usize {
        self.to_from.keys().len()
    }

    fn erode(&mut self) {
        let edge_nodes: HashSet<usize> = self
            .to_from
            .iter()
            .filter_map(|(k, v)| if v.len() != 4 { Some(*k) } else { None })
            .collect();

        for n in edge_nodes {
            self.to_from.remove(&n);
            for v in self.to_from.values_mut() {
                v.remove(&n);
            }
        }
    }

    fn new(lines: impl Iterator<Item = String>) -> Self {
        let mut to_from = HashMap::new();
        for line in lines {
            let mut left_right = line.split('-');
            let left: usize = left_right.next().unwrap().parse().unwrap();
            let right = left_right
                .next()
                .unwrap()
                .split(',')
                .map(|x| x.parse::<usize>().unwrap());
            for val in right {
                to_from.entry(left).or_insert(HashSet::new()).insert(val);
                to_from.entry(val).or_insert(HashSet::new()).insert(left);
            }
        }
        Self { to_from }
    }
}

impl DijkstraSearchable for &Map {
    type Node = usize;
    type Cost = usize;

    fn neighbors(
        &self,
        previous: &Self::Node,
        previous_cost: Self::Cost,
    ) -> Vec<(Self::Node, Self::Cost)> {
        self.to_from
            .get(previous)
            .unwrap()
            .iter()
            .map(|x| (*x, previous_cost + 1))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    use utils::shortest_path_length;

    #[test]
    fn test_part_1() {
        let map = Map::new(
            ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]
                .into_iter()
                .map(|x| x.to_string()),
        );
        assert_eq!(part_1(map), 6);
    }

    #[rstest]
    #[case(4, 4, 0)]
    #[case(4, 7, 4)]
    #[case(3, 8, 1)]
    fn test_shortest_path(#[case] start: usize, #[case] end: usize, #[case] expected: usize) {
        let map = Map::new(
            ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]
                .into_iter()
                .map(|x| x.to_string()),
        );
        assert_eq!(
            shortest_path_length(&map, start, [end].into()),
            Some(expected)
        );
    }

    #[test]
    fn test_part_2() {
        let map = Map::new(
            ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]
                .into_iter()
                .map(|x| x.to_string()),
        );
        let row_col = part_2(map, 7, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);

        assert_eq!(row_col, (12, 22));
    }
}
