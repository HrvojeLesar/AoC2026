use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

fn main() {
    let grid = LightsGrid::new();
    let mut calculated_distances: HashMap<Id, HashMap<Id, usize>> = HashMap::new();
    part_1(&grid, &mut calculated_distances);
    part_2(&calculated_distances);
}

fn part_1(grid: &LightsGrid, calculated_distances: &mut HashMap<Id, HashMap<Id, usize>>) {
    let search_from = [
        grid.corner_ids[0],
        grid.corner_ids[1],
        grid.corner_ids[2],
        grid.corner_ids[3],
        TARGET_ID,
    ];
    for search_from in search_from {
        calculated_distances.insert(search_from, HashMap::from([(search_from, 0)]));

        let calculated_distances = calculated_distances.get_mut(&search_from).unwrap();

        let mut ids_to_search = vec![search_from];
        while let Some(next_id) = ids_to_search.pop() {
            let distance = *calculated_distances.get(&next_id).unwrap();

            grid.lights
                .get(&next_id)
                .unwrap()
                .connections
                .iter()
                .copied()
                .for_each(|id| {
                    if id != next_id
                        && (calculated_distances.get(&id).is_none()
                            || *calculated_distances.get(&id).unwrap() > distance + 1)
                    {
                        calculated_distances.insert(id, distance + 1);
                        ids_to_search.push(id);
                    }
                });
        }
    }

    for candidate_middle_node in grid.candidate_middle_nodes.iter().copied() {
        let corner_ids: Vec<Id> = calculated_distances
            .keys()
            .copied()
            .filter(|id| {
                if calculated_distances.len() > 4 {
                    *id != TARGET_ID
                } else {
                    true
                }
            })
            .collect();
        let expected_distance = *calculated_distances
            .get(&corner_ids[0])
            .unwrap()
            .get(&candidate_middle_node)
            .unwrap();

        if expected_distance
            == *calculated_distances
                .get(&corner_ids[1])
                .unwrap()
                .get(&candidate_middle_node)
                .unwrap()
            && expected_distance
                == *calculated_distances
                    .get(&corner_ids[2])
                    .unwrap()
                    .get(&candidate_middle_node)
                    .unwrap()
            && expected_distance
                == *calculated_distances
                    .get(&corner_ids[3])
                    .unwrap()
                    .get(&candidate_middle_node)
                    .unwrap()
        {
            println!("Part 1: {}", candidate_middle_node.0);
            return;
        }
    }

    unreachable!("Are you retard ?")
}

const LIGHT_1_POINT: Point = Point { x: 47, y: 30 };
const LIGHT_2_POINT: Point = Point { x: 29, y: 59 };
const LIGHT_3_POINT: Point = Point { x: 56, y: 35 };
const TARGET_ID: Id = Id(2026);

// const LIGHT_1_POINT: Point = Point { x: 11, y: 20 };
// const LIGHT_2_POINT: Point = Point { x: 10, y: 22 };
// const LIGHT_3_POINT: Point = Point { x: 12, y: 20 };
// const TARGET_ID: Id = Id(7);

fn part_2(calculated_distances: &HashMap<Id, HashMap<Id, usize>>) {
    let distances = calculated_distances.get(&TARGET_ID).unwrap();
    let get_distance = |first: Id, other: Id| -> i64 {
        let first = *distances.get(&first).unwrap() as i64;
        let other = *distances.get(&other).unwrap() as i64;

        if first > other {
            first - other
        } else {
            other - first
        }
    };
    let one_to_2026 = get_distance(Id(1), TARGET_ID);
    let two_to_2026 = get_distance(Id(2), TARGET_ID);
    let three_to_2026 = get_distance(Id(3), TARGET_ID);

    let possible_points_one = get_points(LIGHT_1_POINT, one_to_2026);
    let possible_points_two = get_points(LIGHT_2_POINT, two_to_2026);
    let possible_points_three = get_points(LIGHT_3_POINT, three_to_2026);

    let mut possible_results = Vec::new();
    for point in possible_points_one {
        if possible_points_two.contains(&point) && possible_points_three.contains(&point) {
            possible_results.push(point);
        }
    }

    println!(
        "Its one of these... Good luck guessing: {:#?}",
        possible_results
    );

    unreachable!("Are you retard ?")
}

fn get_points(point: Point, distance: i64) -> HashSet<Point> {
    let mut points = HashSet::new();

    let start_distance = if distance < 0 { distance } else { -distance };

    for x in start_distance..=distance.abs() {
        let y = distance - x.abs();
        points.insert(Point {
            x: point.x + x,
            y: point.y + y,
        });
        points.insert(Point {
            x: point.x + x,
            y: point.y - y,
        });
    }

    points
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Id(usize);
impl FromStr for Id {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Id(s.parse()?))
    }
}

#[derive(Debug)]
struct Light {
    connections: HashSet<Id>,
}

impl Light {
    fn connections_count(&self) -> usize {
        self.connections.len()
    }
}

#[derive(Debug)]
struct LightsGrid {
    lights: HashMap<Id, Light>,
    corner_ids: [Id; 4],
    candidate_middle_nodes: Vec<Id>,
}

impl LightsGrid {
    fn new() -> Self {
        const INPUT_FILE_PATH: &str = "day_06/input.txt";
        let lights = std::fs::read_to_string(INPUT_FILE_PATH)
            .unwrap()
            .lines()
            .fold(HashMap::new(), |mut acc, line| {
                let split = line.split("-").collect::<Vec<&str>>();
                let id = Id::from_str(split[0]).unwrap();
                split[1].split(",").for_each(|o| {
                    let other_id: Id = o.parse().unwrap();
                    acc.entry(id)
                        .and_modify(|ids: &mut Light| {
                            ids.connections.insert(other_id);
                        })
                        .or_insert(Light {
                            connections: HashSet::from([other_id]),
                        });
                    acc.entry(other_id)
                        .and_modify(|ids: &mut Light| {
                            ids.connections.insert(id);
                        })
                        .or_insert(Light {
                            connections: HashSet::from([id]),
                        });
                });

                acc
            });

        let (_, corner_ids) = lights.iter().fold(
            (0usize, [Id(0); 4]),
            |(mut count, mut corner_ids), (id, light)| {
                const CORNER_ID_CONNECTION_COUNT: usize = 2;
                if light.connections_count() == CORNER_ID_CONNECTION_COUNT {
                    corner_ids[count] = *id;
                    count += 1;
                }

                (count, corner_ids)
            },
        );

        let candidate_middle_nodes = lights
            .iter()
            .filter_map(|l| {
                const MAX_CONNECTIONS_COUNT: usize = 4;
                if l.1.connections_count() == MAX_CONNECTIONS_COUNT {
                    Some(*l.0)
                } else {
                    None
                }
            })
            .collect();

        Self {
            lights,
            corner_ids,
            candidate_middle_nodes,
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, PartialOrd, Eq, Ord)]
struct Point {
    x: i64,
    y: i64,
}
