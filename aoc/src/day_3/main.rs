use std::collections::HashSet;

use coord_2d::Coord2D;
use grid::Grid;
use utils::AocBufReader;

fn main() {
    println!(
        "part 1: {}",
        part_1(Map::new(AocBufReader::from_string(
            "aoc/src/day_3/data/part_1.txt"
        )))
    );
    println!(
        "part 2: {}",
        part_2(Map::new(AocBufReader::from_string(
            "aoc/src/day_3/data/part_1.txt"
        )))
    );
}

fn part_1(map: Map) -> usize {
    map.count_aligned_squares()
}

fn part_2(map: Map) -> usize {
    map.count_all_squares()
}

struct Map {
    grid: Grid<char>,
    trees: HashSet<Coord2D<usize>>,
}

impl Map {
    fn new(reader: impl Iterator<Item = String>) -> Self {
        let grid = Grid::from_line_iter(reader);
        let trees = grid.find('#');
        Self { grid, trees }
    }

    fn count_aligned_squares(&self) -> usize {
        self.trees
            .iter()
            .map(|nw| {
                let max_horizontal_edge_len = self.grid.n_cols - nw.col - 1;
                let max_vertical_edge_len = self.grid.n_rows - nw.row - 1;
                let max_edge_len = max_horizontal_edge_len.min(max_vertical_edge_len);

                (1usize..=max_edge_len)
                    .filter(|edge_length| {
                        let ne = Coord2D::new(nw.row, nw.col + edge_length);
                        let sw = Coord2D::new(nw.row + edge_length, nw.col);
                        let se = Coord2D::new(nw.row + edge_length, nw.col + edge_length);

                        self.trees.contains(&ne)
                            && self.trees.contains(&sw)
                            && self.trees.contains(&se)
                    })
                    .count()
            })
            .sum()
    }

    fn count_all_squares(&self) -> usize {
        self.trees
            .iter()
            .map(|nw| {
                let max_edge_len = self.grid.n_rows + self.grid.n_cols;

                (1usize..=max_edge_len)
                    .map(|edge_length| {
                        (0usize..edge_length)
                            .filter(|top_rise| {
                                let top_run = edge_length - top_rise;
                                if (nw.col + top_run >= *top_rise) && (nw.col >= *top_rise) {
                                    let ne = Coord2D::new(nw.row + top_rise, nw.col + top_run);
                                    let se = Coord2D::new(
                                        nw.row + top_rise + top_run,
                                        nw.col + top_run - top_rise,
                                    );
                                    let sw = Coord2D::new(nw.row + top_run, nw.col - top_rise);

                                    self.trees.contains(&ne)
                                        && self.trees.contains(&sw)
                                        && self.trees.contains(&se)
                                } else {
                                    false
                                }
                            })
                            .count()
                    })
                    .sum::<usize>()
            })
            .sum()
    }
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;

    #[test]
    fn test_part1_ex1() {
        assert_eq!(
            part_1(Map::new(
                [
                    "#.###",
                    ".##.#",
                    "##.##",
                    ".#.#.",
                    ".##.#",
                ].into_iter()
                .map(|x| x.to_string())
            )),
            1
        );
    }

    #[test]
    fn test_part1_ex2() {
        assert_eq!(
            part_1(Map::new(
                [
                    ".##..",
                    ".##.#",
                    ".....",
                    "#.##.",
                    "..##.",
                ].into_iter()
                .map(|x| x.to_string())
            )),
            2
        );
    }

    #[test]
    fn test_part1_ex3() {
        assert_eq!(
            part_1(Map::new(
                [
                    "#####",
                    "#####",
                    "#####",
                    "#####",
                    "#####",
                ]
                .into_iter()
                .map(|x| x.to_string())
            )),
            30
        );
    }

    #[test]
    fn test_part2_ex1() {
        assert_eq!(
            part_2(Map::new(
                [
                    ".#...",
                    "....#",
                    ".....",
                    "#....",
                    "...#.",
                ].into_iter()
                .map(|x| x.to_string())
            )),
            1
        );
    }

    #[test]
    fn test_part2_ex2() {
        assert_eq!(
            part_2(Map::new(
                [
                    "..#....",
                    "....#..",
                    ".#....#",
                    "...#...",
                    "#....#.",
                    "..#....",
                    "....#..",
                ].into_iter()
                .map(|x| x.to_string())
            )),
            6
        );
    }

    #[test]
    fn test_part2_ex3() {
        assert_eq!(
            part_2(Map::new(
                [
                    "#######",
                    "#######",
                    "#######",
                    "#######",
                    "#######",
                    "#######",
                    "#######",
                ].into_iter()
                .map(|x| x.to_string())
            )),
            196
        );
    }
}
