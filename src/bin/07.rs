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
    At(String, Vector),
    From(String, Vector, String),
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
    let _v = full_resolve(rules);

    None
}

fn full_resolve(rules: Vec<Rule>) -> HashMap<String, Vector> {
    let mut rules = rules;
    let mut positions = HashMap::new();
    let mut last_rule_cnt = rules.len();

    while !rules.is_empty() {
        let mut new_rules = vec![];

        for rule in rules {
            match rule {
                Rule::At(target, v) => {
                    positions.insert(target, v);
                }
                Rule::From(target, delta, relative_to) => {
                    if let Some(target_pos) = positions.get(&target) {
                        positions.insert(
                            relative_to,
                            (target_pos.0 - delta.0, target_pos.1 - delta.1),
                        );
                    } else if let Some(relative_pos) = positions.get(&relative_to) {
                        positions
                            .insert(target, (relative_pos.0 + delta.0, relative_pos.1 + delta.1));
                    } else {
                        new_rules.push(Rule::From(target, delta, relative_to));
                    }
                }
                Rule::SpacedRun(run) => {
                    let known = run
                        .iter()
                        .enumerate()
                        .filter_map(|(i, tag)| positions.get(tag).map(|pos| (i, tag, pos)))
                        .collect::<Vec<_>>();

                    if known.len() < 2 {
                        new_rules.push(Rule::SpacedRun(run));
                    } else {
                        let (a, b) = (known[0], known[1]);
                        let gaps_between = (a.0 as i32) - (b.0 as i32);
                        let run_gap = (
                            (a.2.0 - b.2.0) / gaps_between,
                            (a.2.1 - b.2.1) / gaps_between,
                        );

                        let first_pos = (
                            a.2.0 - run_gap.0 * a.0 as i32,
                            a.2.1 - run_gap.1 * a.0 as i32,
                        );
                        for (i, tag) in run.iter().enumerate() {
                            let pos = (
                                first_pos.0 + run_gap.0 * i as i32,
                                first_pos.1 + run_gap.1 * i as i32,
                            );

                            positions.insert(tag.to_owned(), pos);
                        }
                    }
                }
            }
        }

        if last_rule_cnt == new_rules.len() {
            // dbg!(&new_rules);
            break;
        }

        last_rule_cnt = new_rules.len();
        rules = new_rules;
    }

    positions
}

fn parse_rules(input: &str) -> Vec<Rule> {
    let lines = input.lines();
    let mut rules = vec![];

    for line in lines {
        let rule = parse_line(line);
        match rule {
            Rule::SpacedRun(run) => {
                // merge into existing rules that are SpacedRun and share contiguous pairs
                rules.push(Rule::SpacedRun(
                    rules
                        .iter()
                        .find_map(|r| match r {
                            Rule::SpacedRun(other_run) => merge_runs(&run, other_run),
                            _ => None,
                        })
                        .unwrap_or(run),
                ));
                // or just add to rules
            }
            _ => rules.push(rule),
        }
    }

    rules
}

fn merge_runs(a: &Vec<String>, b: &Vec<String>) -> Option<Vec<String>> {
    // determine if a and b share a run, in any order, and if so create a merged version of it.
    let matches = a
        .iter()
        .enumerate()
        .filter_map(|(i, el)| {
            let j = b.iter().position(|x| x == el)?;

            Some((i, j))
        })
        .collect::<Vec<_>>();

    if matches.len() < 2 {
        return None;
    }

    // either the overlay exactly, e.g. (a, b, c) and (a, b, d) in which case a = d,
    // or they overlay partially, e.g. (a, b, c) and (b, c, d) in which case we have (a, b, c, d) larger run

    dbg!(matches);

    None
}

fn parse_line(line: &str) -> Rule {
    parse_at(line)
        .or(parse_from(line))
        .or(parse_between(line))
        .unwrap()
}

// X is at 123,456
fn parse_at(line: &str) -> Option<Rule> {
    line.split_once(" is at ").map(|(left, right)| {
        let (x, y) = parse_vec(right);

        Rule::At(left.to_string(), (x, y))
    })
}

// Y is -2,+8 from X
fn parse_from(line: &str) -> Option<Rule> {
    line.split_once(" from ").map(|(left, right)| {
        let (tag, delta) = left.split_once(" is ").unwrap();

        let (x, y) = parse_vec(delta);

        Rule::From(tag.to_string(), (x, y), right.to_string())
    })
}

// Z is between X and Y
fn parse_between(line: &str) -> Option<Rule> {
    line.split_once(" is between ").map(|(tag, right)| {
        let (left, right) = right.split_once(" and ").unwrap();

        Rule::SpacedRun(vec![left.to_string(), tag.to_string(), right.to_string()])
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
