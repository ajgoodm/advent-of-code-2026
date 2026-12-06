use std::collections::{HashMap, HashSet};

use utils::AocBufReader;

fn main() {
    println!(
        "part 1: {}",
        part_1(Map::new(AocBufReader::from_string(
            "aoc/src/day_6/data/part_1.txt"
        )))
    );
    println!(
        "part 2: {}",
        part_2(AocBufReader::from_string("aoc/src/day_6/data/part_1.txt"))
    );
}

fn part_1(mut map: Map) -> usize {
    while map.n_nodes() > 1 {
        map.erode();
    }

    *map.to_from.keys().next().unwrap()
}

fn part_2(_reader: AocBufReader) -> usize {
    0
}

#[derive(Debug)]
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
            for (_, v) in self.to_from.iter_mut() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let map = Map::new(
            ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]
                .into_iter()
                .map(|x| x.to_string()),
        );
        assert_eq!(part_1(map), 6);
    }
}
