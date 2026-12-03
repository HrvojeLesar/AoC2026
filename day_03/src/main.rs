use std::{
    collections::HashSet,
    fs::read_to_string,
    ops::{Deref, DerefMut},
};

fn main() {
    part_1();
    part_2();
}

const INPUT_FILE_PATH: &str = "day_03/input.txt";
const TREE_SYMBOL: char = '#';

impl TreeMap {
    fn from_input() -> Self {
        let map = Self(Vec::new());

        read_to_string(INPUT_FILE_PATH)
            .unwrap()
            .lines()
            .enumerate()
            .fold(map, |mut map, (y, line)| {
                line.chars()
                    .enumerate()
                    .filter(|(_, tile)| *tile == TREE_SYMBOL)
                    .for_each(|(x, _)| {
                        let position = TreePosition {
                            x: x as i64,
                            y: y as i64,
                        };
                        map.push(position);
                    });

                map
            })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
struct TreePosition {
    x: i64,
    y: i64,
}

#[derive(Debug)]
struct TreeMap(Vec<TreePosition>);

impl DerefMut for TreeMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Deref for TreeMap {
    type Target = Vec<TreePosition>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn part_1() {
    let map = TreeMap::from_input();

    let mut squares = 0;
    for idx in 0..(map.len() - 3) {
        let top_left_tree = &map[idx];

        let skip = idx + 1;
        for top_right_tree in map
            .iter()
            .skip(skip)
            .filter(|other| other.y == top_left_tree.y)
        {
            let distance = top_right_tree.x - top_left_tree.x;
            for _bottom_left_tree in map
                .iter()
                .skip(skip)
                .filter(|other| other.x == top_left_tree.x && other.y - top_left_tree.y == distance)
            {
                for _bottom_right_tree in map.iter().skip(skip).filter(|other| {
                    other.x == top_right_tree.x && other.y - top_right_tree.y == distance
                }) {
                    squares += 1;
                }
            }
        }
    }

    println!("Part 1: {}", squares);
}

fn part_2() {
    let map = TreeMap::from_input();
    let mut seen_trees = HashSet::new();

    let mut squares = 0;
    for idx in 0..(map.len() - 3) {
        let top_left_tree = &map[idx];

        for top_right_tree in map
            .iter()
            .filter(|other| *other != top_left_tree && other.x >= top_left_tree.x)
        {
            let offset = TreePosition {
                x: top_right_tree.x - top_left_tree.x,
                y: top_right_tree.y - top_left_tree.y,
            };

            let bottom_left_tree_position = TreePosition {
                x: top_left_tree.x - offset.y,
                y: top_left_tree.y + offset.x,
            };

            let bottom_right_tree_position = TreePosition {
                x: bottom_left_tree_position.x + offset.x,
                y: bottom_left_tree_position.y + offset.y,
            };

            let bottom_left_tree_exists = map
                .iter()
                .find(|bottom_left_tree| **bottom_left_tree == bottom_left_tree_position)
                .is_some();

            let bottom_right_tree_exists = map
                .iter()
                .find(|bottom_right_tree| **bottom_right_tree == bottom_right_tree_position)
                .is_some();

            let mut square_positions = [
                *top_left_tree,
                *top_right_tree,
                bottom_left_tree_position,
                bottom_right_tree_position,
            ];
            square_positions.sort();

            if bottom_left_tree_exists
                && bottom_right_tree_exists
                && !seen_trees.contains(&square_positions)
            {
                squares += 1;
                seen_trees.insert(square_positions);
            }
        }
    }

    println!("Part 2: {}", squares);
}
