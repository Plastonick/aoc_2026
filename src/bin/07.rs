use advent_of_code::gaussian_elimination;
use std::collections::{HashMap, HashSet};

advent_of_code::solution!(7);

// macro_rules! parse_line {
//     ($x:expr) => { $x };
//     ($x:expr, $($rest:expr),+) => {{
//         let a = $x;
//         let b = max!($($rest),+);
//         if a > b { a } else { b }
//     }};
// }

type Ordinate = f64;
type Vector = (Ordinate, Ordinate);

#[derive(Debug, Clone)]
enum Rule {
    At(String, Vector),
    From(String, Vector, String),
    Between(String, String, String),
}

pub fn part_one(input: &str) -> Option<String> {
    let (results, tags) = solve_rules(input);
    let shovel = results[*tags.get("SHOVEL")?].as_ref()?;

    Some(format!("{},{}", shovel[0].round(), shovel[1].round()))
}

pub fn part_two(input: &str) -> Option<String> {
    let (results, tags) = solve_rules(input);
    let shovel = results[*tags.get("X")?].as_ref()?;

    Some(format!("{},{}", shovel[0].round(), shovel[1].round()))
}

fn solve_rules(input: &str) -> (Vec<Option<Vec<Ordinate>>>, HashMap<String, usize>) {
    let rules = input.lines().map(parse_line).collect::<Vec<_>>();
    let tags = rules
        .iter()
        .flat_map(|r| match r {
            Rule::At(tag, _) => vec![tag],
            Rule::From(tag, _, other) => vec![tag, other],
            Rule::Between(a, b, c) => vec![a, c, b],
        })
        .collect::<HashSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(i, tag)| (tag.to_owned(), i))
        .collect::<HashMap<_, _>>();

    let mut mat = rules
        .iter()
        .map(|r| {
            let mut row = vec![0 as Ordinate; tags.len() + 2];

            match r {
                Rule::At(tag, (dx, dy)) => {
                    row[*tags.get(tag).unwrap()] = 1.0;
                    row[tags.len()] = *dx;
                    row[tags.len() + 1] = *dy;
                }
                Rule::From(a, (dx, dy), b) => {
                    // a = b + d
                    // a - b = d
                    row[*tags.get(a).unwrap()] = 1.0;
                    row[*tags.get(b).unwrap()] = -1.0;
                    row[tags.len()] = *dx;
                    row[tags.len() + 1] = *dy;
                }
                Rule::Between(a, b, c) => {
                    // a <==> b <==> c
                    // => (a + c) / 2 = b
                    // => a/2 + c/2 = b
                    // => a/2 -b + c/2 = 0

                    row[*tags.get(a).unwrap()] = 0.5;
                    row[*tags.get(b).unwrap()] = -1.0;
                    row[*tags.get(c).unwrap()] = 0.5;
                }
            }

            row
        })
        .collect::<Vec<_>>();

    (gaussian_elimination(&mut mat, tags.len()), tags)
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

        Rule::From(
            tag.to_string(),
            (x as Ordinate, y as Ordinate),
            right.to_string(),
        )
    })
}

// Z is between X and Y
fn parse_between(line: &str) -> Option<Rule> {
    line.split_once(" is between ").map(|(tag, right)| {
        let (left, right) = right.split_once(" and ").unwrap();

        Rule::Between(left.to_string(), tag.to_string(), right.to_string())
    })
}

fn parse_vec(expr: &str) -> Vector {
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
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
