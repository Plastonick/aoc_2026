use std::collections::HashSet;
use std::str::FromStr;

advent_of_code::solution!(5);

#[derive(Debug)]
enum Operation {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Backspace,
}

impl Operation {
    fn apply(&self, input: u64) -> u64 {
        match self {
            Operation::Append(digit) => {
                if input == 0 {
                    *digit
                } else {
                    input * 10 + digit
                }
            }
            Operation::Multiply(value) => input * value,
            Operation::Divide(value) => input / value,
            Operation::Replace { from, to } => input
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Operation::Oct => format!("{input:o}").parse().unwrap(),
            Operation::Backspace => input / 10,
        }
    }
}

impl FromStr for Operation {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s.trim_matches(['[', ']']);

        Ok(match inner {
            "oct" => Operation::Oct,
            "bksp" => Operation::Backspace,
            _ => match inner.split_at(1) {
                ("*", val) => Operation::Multiply(val.parse().unwrap()),
                ("/", val) => Operation::Divide(val.parse().unwrap()),
                _ => match inner.split_once("->").unwrap_or(("", inner)) {
                    ("", a) => Operation::Append(a.parse().unwrap()),
                    (a, b) => Operation::Replace {
                        from: a.parse().unwrap(),
                        to: b.parse().unwrap(),
                    },
                },
            },
        })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let operations = input
        .split_whitespace()
        .map(|op| op.parse().unwrap())
        .collect::<Vec<Operation>>();

    let mut all_values: HashSet<u64> = HashSet::from([0]);
    for _ in 0..3 {
        all_values = all_values
            .iter()
            .flat_map(|v| get_next_values(*v, &operations))
            .collect()
    }

    Some(all_values.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let operations = input
        .split_whitespace()
        .map(|op| op.parse().unwrap())
        .collect::<Vec<Operation>>();
    let mut all_values: HashSet<u64> = HashSet::from([0]);
    let mut prev_len = 1;

    loop {
        all_values = all_values
            .iter()
            .flat_map(|v| get_next_values(*v, &operations))
            .filter(|v| v < &10_000) // max 4-digit display
            .collect();

        // break as soon as we're not adding any new values; we've hit a dead-end
        if all_values.len() == prev_len {
            break;
        }

        prev_len = all_values.len()
    }

    Some(all_values.iter().sum())
}

fn get_next_values(val: u64, operations: &Vec<Operation>) -> HashSet<u64> {
    operations.iter().map(|op| op.apply(val)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }

    #[test]
    fn test_append_replaces_0() {
        let op = Operation::Append(5);

        assert_eq!(op.apply(0), 5)
    }

    #[test]
    fn test_append_appends_on_non_zero() {
        let op = Operation::Append(5);

        assert_eq!(op.apply(4), 45)
    }

    #[test]
    fn test_replace_digits() {
        let op = Operation::Replace { from: 5, to: 6 };

        assert_eq!(op.apply(372675655), 372676666)
    }

    #[test]
    fn test_bin_to_oct() {
        let op = Operation::Oct {};

        assert_eq!(op.apply(777), 1411)
    }
}
