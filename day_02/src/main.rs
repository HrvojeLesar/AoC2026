use std::{collections::HashMap, fs::read_to_string};

fn main() {
    part_1();
    part_2();
}

const INPUT_FILE_PATH: &str = "day_02/input.txt";

fn read_file() -> String {
    read_to_string(INPUT_FILE_PATH).unwrap()
}

fn program(raw_input: &str) -> impl Iterator<Item = Waypoint> {
    raw_input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.into())
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn distance_between(&self, other: Waypoint) -> usize {
        match (self, other) {
            (Waypoint::Red, Waypoint::Orange) => 1,
            (Waypoint::Red, Waypoint::Yellow) => 2,
            (Waypoint::Red, Waypoint::Green) => 3,
            (Waypoint::Red, Waypoint::Blue) => 4,
            (Waypoint::Red, Waypoint::Violet) => 5,
            (Waypoint::Red, Waypoint::Red) => 6,
            (Waypoint::Orange, Waypoint::Yellow) => 1,
            (Waypoint::Orange, Waypoint::Green) => 2,
            (Waypoint::Orange, Waypoint::Blue) => 3,
            (Waypoint::Orange, Waypoint::Violet) => 4,
            (Waypoint::Orange, Waypoint::Red) => 5,
            (Waypoint::Orange, Waypoint::Orange) => 6,
            (Waypoint::Yellow, Waypoint::Green) => 1,
            (Waypoint::Yellow, Waypoint::Blue) => 2,
            (Waypoint::Yellow, Waypoint::Violet) => 3,
            (Waypoint::Yellow, Waypoint::Red) => 4,
            (Waypoint::Yellow, Waypoint::Orange) => 5,
            (Waypoint::Yellow, Waypoint::Yellow) => 6,
            (Waypoint::Green, Waypoint::Blue) => 1,
            (Waypoint::Green, Waypoint::Violet) => 2,
            (Waypoint::Green, Waypoint::Red) => 3,
            (Waypoint::Green, Waypoint::Orange) => 4,
            (Waypoint::Green, Waypoint::Yellow) => 5,
            (Waypoint::Green, Waypoint::Green) => 6,
            (Waypoint::Blue, Waypoint::Violet) => 1,
            (Waypoint::Blue, Waypoint::Red) => 2,
            (Waypoint::Blue, Waypoint::Orange) => 3,
            (Waypoint::Blue, Waypoint::Yellow) => 4,
            (Waypoint::Blue, Waypoint::Green) => 5,
            (Waypoint::Blue, Waypoint::Blue) => 6,
            (Waypoint::Violet, Waypoint::Red) => 1,
            (Waypoint::Violet, Waypoint::Orange) => 2,
            (Waypoint::Violet, Waypoint::Yellow) => 3,
            (Waypoint::Violet, Waypoint::Green) => 4,
            (Waypoint::Violet, Waypoint::Blue) => 5,
            (Waypoint::Violet, Waypoint::Violet) => 6,
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            v => unreachable!("unexpected robot program value: {}", v),
        }
    }
}

struct Robot {
    position: Waypoint,
    distance_traveled: usize,
}

impl Robot {
    fn new() -> Self {
        Robot {
            position: Waypoint::Red,
            distance_traveled: 0,
        }
    }

    fn move_to(mut self, waypoint: Waypoint) -> Self {
        let distance = self.position.distance_between(waypoint);
        self.distance_traveled += distance;
        self.position = waypoint;

        self
    }

    fn move_maximum_distance(&mut self, mut waypoints: HashMap<Waypoint, usize>) {
        loop {
            let max_distance_waypoint = waypoints.keys().copied().reduce(|acc, key| {
                if self.position.distance_between(acc) >= self.position.distance_between(key) {
                    acc
                } else {
                    key
                }
            });

            let max_distance_waypoint = match max_distance_waypoint {
                Some(w) => w,
                None => break,
            };

            if let Some(count) = waypoints.remove(&max_distance_waypoint) {
                let one_move_distance = self.position.distance_between(max_distance_waypoint);
                self.position = max_distance_waypoint;
                let other_moves_distance =
                    self.position.distance_between(max_distance_waypoint) * (count - 1);
                let total_distance = one_move_distance + other_moves_distance;
                self.distance_traveled += total_distance;
            }
        }
    }
}

fn part_1() {
    let data = read_file();
    let robot = program(&data).fold(Robot::new(), |robot, next_waypoint| {
        robot.move_to(next_waypoint)
    });

    println!("Part 1: {}", robot.distance_traveled);
}

fn part_2() {
    let data = read_file();
    let waypoint_count = program(&data).fold(HashMap::new(), |mut map, waypoint| {
        map.entry(waypoint)
            .and_modify(|count| *count += 1usize)
            .or_insert(1);

        map
    });

    let mut robot = Robot::new();
    robot.move_maximum_distance(waypoint_count);

    println!("Part 2: {}", robot.distance_traveled);
}
