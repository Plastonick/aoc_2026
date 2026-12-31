use std::cmp::PartialEq;
use std::collections::HashSet;
use std::iter;

advent_of_code::solution!(11);

pub fn part_one(input: &str) -> Option<i64> {
    let commands = parse(input);

    Some(evaluate_commands(&commands, 2026))
}

pub fn part_two(input: &str) -> Option<usize> {
    let commands = parse(input);

    let set = reverse_commands(&commands, 2026);
    // dbg!(&set);

    Some(set.len())
}

#[derive(Debug, PartialEq)]
enum Op {
    Add,
    Subtract,
}

#[derive(Debug)]
struct Evaluation {
    expression: Expression,
    condition: Condition,
}

impl Evaluation {
    fn evaluate(&self, acc: i64) -> i64 {
        if self.condition.passes(acc) {
            self.expression.evaluate(acc)
        } else {
            acc
        }
    }
}

#[derive(Debug)]
struct Expression {
    op: Op,
    value: i64,
    negate: bool,
}

impl Expression {
    fn evaluate(&self, acc: i64) -> i64 {
        let acc = if self.negate { -acc } else { acc };

        match self.op {
            Op::Add => acc + self.value,
            Op::Subtract => acc - self.value,
        }
    }

    fn reverse(&self, acc: i64) -> i64 {
        let val = match self.op {
            Op::Add => acc - self.value,
            Op::Subtract => acc + self.value,
        };

        if self.negate { -val } else { val }
    }
}

#[derive(Debug)]
enum Condition {
    GreaterThan(i64),
    LessThan(i64),
    None,
}

impl Condition {
    fn passes(&self, acc: i64) -> bool {
        match self {
            Condition::GreaterThan(val) => &acc > val,
            Condition::LessThan(val) => &acc < val,
            Condition::None => true,
        }
    }
}

fn parse(input: &str) -> Vec<Evaluation> {
    input
        .lines()
        .map(|line| {
            if let Some((expression, condition)) = line.split_once(" if ") {
                Evaluation {
                    expression: parse_expression(expression),
                    condition: parse_condition(condition),
                }
            } else {
                Evaluation {
                    expression: parse_expression(line),
                    condition: Condition::None,
                }
            }
        })
        .collect::<Vec<_>>()
}

fn evaluate_commands(commands: &[Evaluation], id: i64) -> i64 {
    commands.iter().fold(id, |acc, eval| eval.evaluate(acc))
}

fn reverse_commands(commands: &[Evaluation], number: i64) -> HashSet<i64> {
    commands
        .iter()
        .rev()
        .fold(HashSet::from_iter(iter::once(number)), |acc: HashSet<i64>, evaluation| {
            acc.iter()
                .flat_map(|num| reverse_command(&evaluation.expression, &evaluation.condition, *num))
                .collect()
        })
        .into_iter()
        .collect::<HashSet<_>>()
}

fn reverse_command(expr: &Expression, condition: &Condition, number: i64) -> Vec<i64> {
    let original_val = expr.reverse(number);

    let mut values = vec![];
    if condition.passes(original_val) {
        values.push(original_val)
    }

    if !condition.passes(number) {
        values.push(number)
    }

    values
}

fn parse_expression(expression: &str) -> Expression {
    let pieces = expression.split(' ').collect::<Vec<_>>();
    let (first, operation, second) = (pieces[2], pieces[3], pieces[4]);

    let negate = second == "acc" && operation == "-";
    let value = if second == "acc" { first } else { second }
        .parse()
        .unwrap();

    let op = if first == "acc" && operation == "-" {
        Op::Subtract
    } else {
        Op::Add
    };

    Expression { op, value, negate }
}

fn parse_condition(condition: &str) -> Condition {
    let pieces = condition.split(' ').take(3).collect::<Vec<_>>();

    match pieces[1] {
        ">" => Condition::GreaterThan(pieces[2].parse().unwrap()),
        "<" => Condition::LessThan(pieces[2].parse().unwrap()),
        _ => panic!("Unexpected operation: {}", pieces[1]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }

    #[test]
    fn test_evaluate() {
        assert_eq!(
            -12,
            Expression {
                op: Op::Add,
                value: 111,
                negate: true
            }
            .evaluate(123)
        )
    }

    #[test]
    fn test_reverse_expr() {
        let expressions = [
            Expression {
                op: Op::Add,
                value: 111,
                negate: true,
            },
            Expression {
                op: Op::Add,
                value: 222,
                negate: false,
            },
            Expression {
                op: Op::Subtract,
                value: 333,
                negate: true,
            },
            Expression {
                op: Op::Subtract,
                value: 444,
                negate: false,
            },
        ];

        let seed = 123;

        for expr in expressions {
            let ans = expr.evaluate(seed);

            // sanity check to make sure they're not no-op
            assert_ne!(seed, ans);

            // check reverse takes our ans back to the seed
            assert_eq!(seed, expr.reverse(ans))
        }
    }

    #[test]
    fn test_reverse_command() {
        let expr = Expression {
            op: Op::Add,
            value: 3,
            negate: false,
        };
        let condition = Condition::LessThan(5);

        let cases = [
            (vec![0], 3),
            (vec![1], 4),
            (vec![2, 5], 5),
            (vec![4, 7], 7),
            (vec![8], 8),
        ];

        for (mut exp, number) in cases {
            let mut actual = reverse_command(&expr, &condition, number);

            // ensure consistent ordering
            exp.sort();
            actual.sort();

            assert_eq!(exp, actual)
        }
    }

    #[test]
    fn test_reverse_command2() {
        let expr = Expression {
            op: Op::Add,
            value: 3,
            negate: false,
        };
        let condition = Condition::LessThan(5);

        for i in 0..20 {
            println!(
                "{} => {}",
                i,
                if condition.passes(i) {
                    expr.evaluate(i)
                } else {
                    i
                }
            )
        }
    }
}
