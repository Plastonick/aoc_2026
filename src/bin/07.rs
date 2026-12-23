use cached::cached;
use std::collections::HashMap;

advent_of_code::solution!(7);

// macro_rules! parse_line {
//     ($x:expr) => { $x };
//     ($x:expr, $($rest:expr),+) => {{
//         let a = $x;
//         let b = max!($($rest),+);
//         if a > b { a } else { b }
//     }};
// }

type Vector = (i32, i32);

#[derive(Debug, Clone)]
enum Rule {
    At(Vector),
    From(Vector, String),
    SpacedRun(Vec<String>),
}

pub fn part_one(input: &str) -> Option<String> {
    let rules = parse_rules(input);

    let positions = full_resolve(rules);
    let v = positions.get("SHOVEL")?;

    Some(format!("{},{}", v.0, v.1))
}

pub fn part_two(input: &str) -> Option<String> {
    let rules = parse_rules(input);

    let v = full_resolve(rules);

    dbg!(v);
    None
}

fn full_resolve(rules: HashMap<String, Rule>) -> HashMap<String, Vector> {
    let mut rules = rules.into_iter().collect::<Vec<_>>();
    let mut positions = HashMap::new();
    let mut last_rule_cnt = rules.len();

    while !rules.is_empty() {
        let mut new_rules = vec![];

        for (target, rule) in rules {
            match rule {
                Rule::At(v) => {
                    positions.insert(target, v);
                }
                Rule::From(delta, relative_to) => {
                    if let Some(target_pos) = positions.get(&relative_to) {
                        positions.insert(
                            relative_to,
                            (target_pos.0 - delta.0, target_pos.1 - delta.1),
                        );
                    } else if let Some(relative_pos) = positions.get(&relative_to) {
                        positions
                            .insert(target, (relative_pos.0 + delta.0, relative_pos.1 + delta.1));
                    } else {
                        new_rules.push((target, Rule::From(delta, relative_to)));
                    }
                }
                Rule::SpacedRun(run) => {
                    let known = run
                        .iter()
                        .enumerate()
                        .filter_map(|(i, tag)| positions.get(tag).map(|pos| (i, tag, pos)))
                        .collect::<Vec<_>>();

                    if known.len() < 2 {
                        new_rules.push((target, Rule::SpacedRun(run)));
                    } else {
                        let (a, b) = (known[0], known[1]);
                        let gaps_between = (a.0 as i32) - (b.0 as i32);
                        let run_gap = (
                            (a.2.0 - b.2.0) / gaps_between,
                            (a.2.1 - b.2.1) / gaps_between,
                        );

                        let first_pos = (a.2.0 - run_gap.0 * a.0 as i32, a.2.1 - run_gap.1 * a.0 as i32);
                        for (i, tag) in run.iter().enumerate() {
                            let pos = (first_pos.0 + run_gap.0 * i as i32, first_pos.1 + run_gap.1 * i as i32);

                            positions.insert(tag.to_owned(), pos);
                        }
                    }
                }
            }
        }

        if last_rule_cnt == new_rules.len() {
            dbg!(&new_rules);
            break;
        }

        last_rule_cnt = new_rules.len();
        rules = new_rules;
    }

    positions
}

fn parse_rules(input: &str) -> HashMap<String, Rule> {
    let rules = input
        .lines()
        .map(parse_line)
        .collect::<HashMap<String, Rule>>();

    // find pairs of SpacedRun rules that share

    rules
}

fn parse_line(line: &str) -> (String, Rule) {
    parse_at(line)
        .or(parse_from(line))
        .or(parse_between(line))
        .unwrap()
}

// X is at 123,456
fn parse_at(line: &str) -> Option<(String, Rule)> {
    line.split_once(" is at ").map(|(left, right)| {
        let (x, y) = parse_vec(right);

        (left.to_string(), Rule::At((x, y)))
    })
}

// Y is -2,+8 from X
fn parse_from(line: &str) -> Option<(String, Rule)> {
    line.split_once(" from ").map(|(left, right)| {
        let (tag, delta) = left.split_once(" is ").unwrap();

        let (x, y) = parse_vec(delta);

        (tag.to_string(), Rule::From((x, y), right.to_string()))
    })
}

// Z is between X and Y
fn parse_between(line: &str) -> Option<(String, Rule)> {
    line.split_once(" is between ").map(|(tag, right)| {
        let (left, right) = right.split_once(" and ").unwrap();

        (
            tag.to_string(),
            Rule::SpacedRun(vec![left.to_string(), tag.to_string(), right.to_string()]),
        )
    })
}

fn parse_vec(expr: &str) -> (i32, i32) {
    expr.split_once(',')
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
