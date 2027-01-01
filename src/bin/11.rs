use std::cmp::PartialEq;

advent_of_code::solution!(11);

pub fn part_one(input: &str) -> Option<i64> {
    let commands = parse(input);

    Some(evaluate_commands(&commands, 2026))
}

pub fn part_two(input: &str) -> Option<i64> {
    let commands = parse(input);
    let ranges = reverse_commands(&commands, 2026);

    Some(ranges.iter().map(|(min, max)| 1 + max - min).sum::<i64>())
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

    fn reverse_value(&self, value: i64) -> Vec<i64> {
        let original_val = self.expression.reverse(value);
        let mut values = vec![];

        // could the naively reversed value map to our target value?
        if self.condition.passes(original_val) {
            values.push(original_val)
        }

        // could our target value have failed the condition and so stayed as is?
        if !self.condition.passes(value) {
            values.push(value)
        }

        values
    }

    fn reverse_range(&self, (min, max): (i64, i64)) -> Vec<(i64, i64)> {
        // hypothetically, take the two different ranges as fully transformed, and fully not-transformed
        let as_transformed = (self.expression.reverse(min), self.expression.reverse(max));
        let as_left = (min, max);

        // then trim the ranges based on what should/should not have been transformed

        vec![
            self.condition.passing_range(as_transformed),
            self.condition.failing_range(as_left),
        ]
        .into_iter()
        .filter_map(|x| x)
        .collect()

        //
        //
        // let (Condition::GreaterThan(comp) | Condition::LessThan(comp)) = self.condition else {
        //     return vec![(rmin[0], rmax[0])];
        // };
        //
        // // println!("comp: {comp}");
        //
        // let rcomp = self.reverse_value(comp);
        // let rcompsubone = self.reverse_value(comp - 1);
        // let rcompplusone = self.reverse_value(comp + 1);
        //
        // let ans = rmin
        //     .iter()
        //     .flat_map(|min| rmax.iter().map(|max| (*min.min(max), *max.max(min))))
        //     .collect::<Vec<_>>();
        //
        // ans

        // vec![
        //     (rmin[0], rcomp[0]),
        //     (rcomp[0], rmax[0]),
        // ]
        // match condition {
        //     Condition::GreaterThan(comp) => {
        //         let turning_point = expr.reverse(*comp);
        //
        //         //
        //         if min < turning_point && turning_point < max {
        //             vec![(min, max)]
        //         } else {
        //             vec![(min, max)]
        //         }
        //     },
        //     Condition::LessThan(comp) => vec![],
        //     Condition::None => vec![(min, max)],
        // }
        // let (rmin, rmax) = (self.expression.reverse(min), self.expression.reverse(max));
        // let (rmin, rmax) = (rmin.min(rmax), rmin.max(rmax));
        //
        // match self.condition {
        //     Condition::GreaterThan(comp) => {
        //         let turning_point = self.expression.reverse(comp);
        //         if turning_point > rmax {
        //             return vec![(rmin, turning_point), (comp, max)];
        //         }
        //     }
        //     Condition::LessThan(comp) => {
        //         let turning_point = self.expression.reverse(comp);
        //         if turning_point < rmin {
        //             return vec![(min, comp), (turning_point, rmax)];
        //         }
        //     }
        //     Condition::None => {}
        // };
        //
        // vec![(rmin, rmax)]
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

    fn passing_range(&self, (min, max): (i64, i64)) -> Option<(i64, i64)> {
        let new_range = match self {
            Condition::GreaterThan(val) => (min.min(*val), max.min(*val)),
            Condition::LessThan(val) => (min.max(*val), max.max(*val)),
            Condition::None => (min, max),
        };

        if new_range.1 == new_range.0 {
            None
        } else {
            Some(new_range)
        }
    }

    fn failing_range(&self, (min, max): (i64, i64)) -> Option<(i64, i64)> {
        self.passing_range((-max, -min))
            .map(|(min, max)| (-max, -min))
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

fn reverse_commands(commands: &[Evaluation], number: i64) -> Vec<(i64, i64)> {
    commands
        .iter()
        .rev()
        .fold(
            vec![(number, number)],
            |acc: Vec<(i64, i64)>, evaluation| {
                // TODO need to find the minimal union of the ranges
                acc.iter()
                    .flat_map(|num| evaluation.reverse_range(*num))
                    .collect::<Vec<_>>()
            },
        )
        .into_iter()
        .collect::<Vec<_>>()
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
    fn test_reverse_range() {
        let evaluation = Evaluation {
            expression: Expression {
                op: Op::Subtract,
                value: 3,
                negate: false,
            },
            condition: Condition::GreaterThan(50),
        };

        let cases = [
            (vec![(93, 98)], (90, 95), "entirely above"), // so should get a reverse transformation applied!
            (vec![(12, 14)], (12, 14), "entirely below"), // so shouldn't get any transformation applied
            (vec![(41, 66)], (41, 63), "mixed"),
        ];

        for (mut exp, range, descr) in cases {
            let mut actual = evaluation.reverse_range(range);

            // ensure consistent ordering
            exp.sort();
            actual.sort();

            assert_eq!(exp, actual, "{descr}")
        }
    }

    #[test]
    fn test_reverse_range_with_negate() {
        let evaluation = Evaluation {
            expression: Expression {
                op: Op::Add,
                value: 10,
                negate: true,
            },
            condition: Condition::GreaterThan(50),
        };

        let cases = [(vec![(-40, -60), (51, 70)], (-60, -40), "")];

        for (mut exp, range, descr) in cases {
            let mut actual = evaluation.reverse_range(range);

            // ensure consistent ordering
            exp.sort();
            actual.sort();

            assert_eq!(exp, actual, "{descr}")
        }
    }

    fn test_reverse_range_matches_reverse_value_element_wise() {
        let evaluation = Evaluation {
            expression: Expression {
                op: Op::Add,
                value: 3,
                negate: false,
            },
            condition: Condition::GreaterThan(50),
        };

        let range = (0, 10);
        let reversed_range = evaluation.reverse_range(range);
    }

    #[test]
    fn cases() {
        let evaluation = Evaluation {
            expression: Expression {
                op: Op::Add,
                value: 10,
                negate: true,
            },
            condition: Condition::GreaterThan(50),
        };

        // for i in 0..10 {
        //     let mapped = evaluation.evaluate(i);
        //
        //     println!("{i} => {mapped}");
        // }
        //
        // println!();
        // println!("and reversed");
        // println!();

        println!("original => reversed");

        // GREATER THAN case
        // 0 => 0
        // 1 => 1
        // 2 => 2
        // 3 => 3
        // 4 => 4
        // 5 => 5
        // 6 =>
        // 7 =>
        // 8 =>
        // 9 => 6
        //
        // (0..=10) should map to (0..=5) ⋃ (6..=7)

        // LESS THAN case
        // 0 => -3
        // 1 => -2
        // 2 => -1
        // 3 => 0
        // 4 => 1
        // 5 => 2, 5
        // 6 => 3, 6
        // 7 => 4, 7
        // 8 => 8
        // 9 => 9
        //
        // (0..=10) should map to (-3..=10)

        for i in -60..=-40 {
            let rev = evaluation
                .reverse_value(i)
                .iter()
                .map(|v| format!(", {v}"))
                .collect::<String>()
                .chars()
                .skip(2)
                .collect::<String>();

            println!("{i} => {rev}");
        }
    }
}
