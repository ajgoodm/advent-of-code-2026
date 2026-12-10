use coord_2d::Coord2D;
use grid::Grid;
use utils::AocBufReader;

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

fn part_1(maps: Vec<Map>) -> usize {
    0
}

fn part_2(maps: Vec<Map>) -> usize {
    0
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
}

#[rustfmt::skip]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1() {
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

        for map in maps {
            println!("\n\n***");
            map.map.print();
        }

        assert!(true)
    }
}
