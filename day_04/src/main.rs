use std::ops::Deref;

fn main() {
    part_1();
    part_2();
}

#[derive(Debug, Clone)]
struct Barcode(Vec<Colour>);
impl From<Vec<Colour>> for Barcode {
    fn from(value: Vec<Colour>) -> Self {
        Self(value)
    }
}

impl Deref for Barcode {
    type Target = Vec<Colour>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn read_file() -> String {
    const INPUT_FILE_PATH: &str = "day_04/input.txt";
    std::fs::read_to_string(INPUT_FILE_PATH).unwrap()
}

fn barcodes(input: &str) -> impl Iterator<Item = Barcode> {
    input.lines().map(|line| {
        line.chars()
            .map(|c| c.into())
            .collect::<Vec<Colour>>()
            .into()
    })
}

#[derive(Debug, Clone, Copy)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl PartialEq for Colour {
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (_, Self::Any) => true,
            (Self::Any, _) => true,
            (_, _) => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl From<char> for Colour {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Any,
            v => unreachable!("unexpected colour: {}", v),
        }
    }
}

impl Colour {
    fn is_any(&self) -> bool {
        matches!(self, &Colour::Any)
    }
}

impl Barcode {
    fn pattern_len(&self) -> usize {
        let len = 1;
        for last_pattern_index in 1..=self.len() {
            let mut pattern = self[..last_pattern_index].to_vec();
            let mut is_valid_pattern = true;
            for check_against_idx in (last_pattern_index..self.len()).step_by(pattern.len()) {
                let max_check_against_index =
                    usize::min(check_against_idx + pattern.len(), self.len());
                let check_against = &self[check_against_idx..max_check_against_index];
                let sub_pattern = &pattern[..check_against.len()];

                if sub_pattern != check_against {
                    is_valid_pattern = false;
                    break;
                } else {
                    for idx in 0..check_against.len() {
                        if pattern[idx].is_any() {
                            pattern[idx] = check_against[idx];
                        }
                    }
                }
            }

            if is_valid_pattern {
                return pattern.len();
            }
        }

        len
    }
}

fn part_1() {
    let raw_barcodes = read_file();
    let barcodes = barcodes(&raw_barcodes);
    let total_instructions_count = barcodes.fold(0usize, |count, colours| {
        let min = colours.pattern_len();
        count + min
    });

    println!("Part 1: {}", total_instructions_count);
}

fn part_2() {
    let raw_barcodes = read_file();
    let barcode: Barcode = barcodes(&raw_barcodes)
        .fold(Vec::new(), |mut acc, colours| {
            acc.extend(colours.0);
            acc
        })
        .into();

    println!("Part 2: {}", barcode.pattern_len());
}
