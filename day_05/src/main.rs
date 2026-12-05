use std::collections::HashSet;

fn main() {
    part_1();
    part_2();
}

#[derive(Debug, Clone)]
enum MicrowaveButtonOperation {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

impl From<&str> for MicrowaveButtonOperation {
    fn from(value: &str) -> Self {
        match value {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            s if s.starts_with("*") => Self::Multiply(
                s.replace('*', "")
                    .parse()
                    .expect("couldn't convert multiply string to number"),
            ),
            s if s.starts_with("/") => Self::Divide(
                s.replace('/', "")
                    .parse()
                    .expect("couldn't convert divide string to number"),
            ),
            s if s.contains("->") => {
                let parts = s.split("->").collect::<Vec<&str>>();
                Self::Replace {
                    from: parts[0].to_string(),
                    to: parts[1].to_string(),
                }
            }
            s => Self::Digit(s.parse().expect("couldn't convert digit into number")),
        }
    }
}

fn micorwave_buttons() -> Vec<MicrowaveButtonOperation> {
    const INPUT_FILE_PATH: &str = "day_05/input.txt";
    std::fs::read_to_string(INPUT_FILE_PATH)
        .unwrap()
        .split('[')
        .filter_map(|s| s.split_once(']').map(|(value, _)| value.into()))
        .collect()
}

#[derive(Debug)]
enum DisplayStateChanged {
    Unchanged,
    Changed { from: usize, to: usize },
}

#[derive(Clone)]
struct MicrowaveDisplay(usize);
impl MicrowaveDisplay {
    fn press_button(&mut self, button: &MicrowaveButtonOperation) -> DisplayStateChanged {
        let previous_state = self.0;
        match button {
            MicrowaveButtonOperation::Digit(digit) => {
                self.0 = self.0 * 10 + digit;
            }
            MicrowaveButtonOperation::Multiply(multiplier) => {
                self.0 *= multiplier;
            }
            MicrowaveButtonOperation::Divide(divisor) => {
                self.0 /= divisor;
            }

            MicrowaveButtonOperation::Replace { from, to } => {
                self.0 = self.0.to_string().replace(from, to).parse().unwrap();
            }
            MicrowaveButtonOperation::Octal => {
                self.0 = format!("{:o}", self.0).parse().unwrap();
            }
            MicrowaveButtonOperation::Backspace => {
                self.0 /= 10;
            }
        }

        if previous_state == self.0 {
            DisplayStateChanged::Unchanged
        } else {
            DisplayStateChanged::Changed {
                from: previous_state,
                to: self.0,
            }
        }
    }

    fn read(&self) -> usize {
        self.0
    }

    fn press_button_with_max_digit_count(
        &self,
        button: &MicrowaveButtonOperation,
    ) -> DisplayStateChanged {
        const MAX_NUMBER_WITH_4_DIGITS: usize = 9999;
        let result = Self(self.0).press_button(button);

        match result {
            DisplayStateChanged::Unchanged => DisplayStateChanged::Unchanged,
            DisplayStateChanged::Changed { from, to } => {
                if to > MAX_NUMBER_WITH_4_DIGITS {
                    DisplayStateChanged::Unchanged
                } else {
                    DisplayStateChanged::Changed { from, to }
                }
            }
        }
    }
}

fn part_1() {
    let buttons = micorwave_buttons();
    let mut results = HashSet::new();

    for first_button_idx in 0..buttons.len() {
        let mut display = MicrowaveDisplay(0);

        let first_button = &buttons[first_button_idx];
        display.press_button(first_button);
        results.insert(display.read());

        for second_button_idx in 0..buttons.len() {
            let second_button = &buttons[second_button_idx];
            let mut display = display.clone();
            display.press_button(second_button);
            results.insert(display.read());

            #[allow(clippy::needless_range_loop)]
            for third_button_idx in 0..buttons.len() {
                let third_button = &buttons[third_button_idx];
                let mut display = display.clone();
                display.press_button(third_button);
                results.insert(display.read());
            }
        }
    }

    println!("Part 1: {:?}", results.iter().sum::<usize>());
}

fn part_2() {
    let buttons = micorwave_buttons();
    let mut results = HashSet::new();

    for initial_button in buttons
        .iter()
        .filter(|b| matches!(b, MicrowaveButtonOperation::Digit(_)))
    {
        let digit = match initial_button {
            MicrowaveButtonOperation::Digit(d) => *d,
            _ => panic!("Are you retard ?"),
        };
        let display = MicrowaveDisplay(digit);

        let mut displays = vec![display];

        while let Some(display) = displays.pop() {
            let value = display.read();
            if results.contains(&value) {
                continue;
            }
            results.insert(value);

            for button in &buttons {
                match display.press_button_with_max_digit_count(button) {
                    DisplayStateChanged::Unchanged => continue,
                    DisplayStateChanged::Changed { to, .. } => {
                        if !results.contains(&to) {
                            displays.push(MicrowaveDisplay(to));
                        }
                    }
                }
            }
        }
    }

    println!("Part 2: {:?}", results.iter().sum::<usize>());
}
