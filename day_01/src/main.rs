use std::{collections::HashMap, fs::read_to_string};

fn main() {
    part_1();
    part_2();
}

const INPUT_FILE_PATH: &str = "day_01/input.txt";
const OCCURANCE_COUNT: usize = 3;

#[derive(Debug, Clone, Copy)]
struct Occurance {
    id: usize,
    count: usize,
}

impl Occurance {
    fn empty() -> Self {
        Self { id: 0, count: 0 }
    }

    fn empty_max_count() -> Self {
        Self {
            id: 0,
            count: usize::MAX,
        }
    }
}

impl PartialEq for Occurance {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl PartialOrd for Occurance {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.count.partial_cmp(&other.count)
    }
}

fn ids() -> Vec<usize> {
    read_to_string(INPUT_FILE_PATH)
        .unwrap()
        .lines()
        .map(|l| l.parse().unwrap())
        .collect()
}

fn part_1() {
    let result = get_result(Comparator::MostCommon);
    println!("Part 1: {}", result);
}

fn part_2() {
    let result = get_result(Comparator::LeastCommon);
    println!("Part 2: {}", result);
}

enum Comparator {
    MostCommon,
    LeastCommon,
}

fn get_result(comparator: Comparator) -> usize {
    let empty_occurances = match comparator {
        Comparator::MostCommon => gen_empty_occurances::<OCCURANCE_COUNT>(),
        Comparator::LeastCommon => gen_empty_max_count_occurances::<OCCURANCE_COUNT>(),
    };

    let compare_fn = match comparator {
        Comparator::MostCommon => |current: &Occurance, other: &Occurance| current > other,
        Comparator::LeastCommon => |current: &Occurance, other: &Occurance| current < other,
    };

    ids()
        .into_iter()
        .fold(HashMap::new(), |mut acc, id| {
            acc.entry(id)
                .and_modify(|occurance| *occurance += 1)
                .or_insert(1usize);

            acc
        })
        .into_iter()
        .fold(empty_occurances, |mut occurances, (id, count)| {
            let current_occurance = Occurance { id, count };
            occurances
                .iter_mut()
                .fold(current_occurance, |mut current, other| {
                    if compare_fn(&current, other) {
                        std::mem::swap(&mut current, other)
                    }

                    current
                });

            occurances
        })
        .into_iter()
        .map(|o| o.id)
        .product()
}

fn gen_empty_occurances<const S: usize>() -> [Occurance; S] {
    [Occurance::empty(); S]
}

fn gen_empty_max_count_occurances<const S: usize>() -> [Occurance; S] {
    [Occurance::empty_max_count(); S]
}
