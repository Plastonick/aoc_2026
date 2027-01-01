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

    fn reverse_range(&self, (min, max): (i64, i64)) -> Vec<(i64, i64)> {
        // hypothetically, take the two different ranges as fully transformed, and fully not-transformed
        let (a, b) = (self.expression.reverse(min), self.expression.reverse(max));
        // negating flips the range, so put the ends back in order
        let as_transformed = (a.min(b), a.max(b));
        let as_left = (min, max);

        // then trim the ranges based on what should/should not have been transformed

        vec![
            self.condition.passing_range(as_transformed),
            self.condition.failing_range(as_left),
        ]
        .into_iter()
        .flatten()
        .collect()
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
        let (min, max) = match self {
            Condition::GreaterThan(val) => (min.max(val + 1), max),
            Condition::LessThan(val) => (min, max.min(val - 1)),
            Condition::None => (min, max),
        };

        // min == max is still a range, holding a single value
        (min <= max).then_some((min, max))
    }

    fn failing_range(&self, range: (i64, i64)) -> Option<(i64, i64)> {
        // failing a condition is the same as passing its opposite
        match self {
            Condition::GreaterThan(val) => Condition::LessThan(val + 1).passing_range(range),
            Condition::LessThan(val) => Condition::GreaterThan(val - 1).passing_range(range),
            Condition::None => None,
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

fn reverse_commands(commands: &[Evaluation], number: i64) -> Vec<(i64, i64)> {
    commands
        .iter()
        .rev()
        .fold(
            vec![(number, number)],
            |acc: Vec<(i64, i64)>, evaluation| {
                // TODO need to find the minimal union of the ranges
                let mut ranges = acc.iter()
                    .flat_map(|num| evaluation.reverse_range(*num))
                    .collect::<Vec<_>>();

                // sort by their minimum values first
                ranges.sort_by(|(a, _), (b, _)| a.cmp(b));

                let (mut merged_ranges, last_range) = ranges.into_iter().fold((Vec::new(), None), |(mut ranges, up_to), range| {
                    let Some(up_to) = up_to else {
                        return (ranges, Some(range))
                    };

                    // ranges are inclusive
                    if up_to.1 + 1 >= range.0 {
                        // these ranges are contiguous/overlap, so pass them through as a single range
                        (ranges, Some((up_to.0, range.1)))
                    } else {
                        // no overlap, push the last range
                        ranges.push(up_to);

                        (ranges, Some(range))
                    }
                });

                // the last range never gets added, so do that!
                merged_ranges.extend(last_range);

                merged_ranges
            },
        )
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

    type Range = (i64, i64);

    /// Builds an instruction from puzzle syntax, to keep the cases readable.
    fn instruction(line: &str) -> Evaluation {
        parse(line).remove(0)
    }

    /// Every value covered by the ranges. Comparing values rather than ranges
    /// means it doesn't matter how they're ordered, split or merged, while
    /// double counted values still show up as duplicates.
    fn values_in(ranges: &[Range]) -> Vec<i64> {
        let mut values = ranges
            .iter()
            .flat_map(|&(min, max)| min..=max)
            .collect::<Vec<_>>();
        values.sort();
        values
    }

    fn assert_reverses(line: &str, range: Range, expected: &[Range]) {
        let actual = instruction(line).reverse_range(range);

        assert_eq!(
            values_in(&actual),
            values_in(expected),
            "`{line}` reversing {range:?}: got {actual:?}, expected {expected:?}"
        );
    }

    #[test]
    fn test_reverse_range_without_condition() {
        // always runs, so the untransformed range should never be included
        assert_reverses("acc = acc + 3", (5, 8), &[(2, 5)]);
        assert_reverses("acc = 10 - acc", (5, 8), &[(2, 5)]);
    }

    #[test]
    fn test_reverse_range_single_value() {
        // part two starts from a range holding just one value
        assert_reverses("acc = acc + 26", (2026, 2026), &[(2000, 2000)]);
    }

    #[test]
    fn test_reverse_range_greater_than() {
        let line = "acc = acc + -3 if acc > 50";

        // entirely above, so can only have been transformed
        assert_reverses(line, (90, 95), &[(93, 98)]);
        // entirely below, so can only have been left alone
        assert_reverses(line, (12, 14), &[(12, 14)]);
        // mixed
        assert_reverses(line, (41, 63), &[(41, 50), (51, 66)]);
    }

    #[test]
    fn test_reverse_range_less_than() {
        let line = "acc = acc + 3 if acc < 50";

        // entirely below, so can only have been transformed
        assert_reverses(line, (12, 14), &[(9, 11)]);
        // entirely above, so can only have been left alone
        assert_reverses(line, (90, 95), &[(90, 95)]);
        // mixed
        assert_reverses(line, (41, 63), &[(38, 49), (50, 63)]);
    }

    #[test]
    fn test_reverse_range_reached_both_ways() {
        // each target is hit by one value that ran and another that didn't
        assert_reverses(
            "acc = acc + -3 if acc > 50",
            (48, 50),
            &[(48, 50), (51, 53)],
        );
        assert_reverses(
            "acc = acc + 10 if acc < 50",
            (50, 52),
            &[(40, 42), (50, 52)],
        );
    }

    #[test]
    fn test_reverse_range_unreachable() {
        // the instruction jumps over these values, so nothing can produce them
        assert_reverses("acc = acc + 3 if acc > 50", (51, 53), &[]);
        assert_reverses("acc = acc + -3 if acc < 50", (47, 49), &[]);
    }

    #[test]
    fn test_reverse_range_excludes_the_threshold() {
        // 50 itself is neither > 50 nor < 50, so it's always left alone
        assert_reverses("acc = acc + 1 if acc > 50", (50, 51), &[(50, 50)]);
        assert_reverses("acc = acc + -1 if acc < 50", (49, 50), &[(50, 50)]);
    }

    #[test]
    fn test_reverse_range_with_negate() {
        // negating swaps the ends of the range, on top of the trimming
        assert_reverses(
            "acc = 10 - acc if acc > 50",
            (-60, -40),
            &[(-60, -40), (51, 70)],
        );
        assert_reverses(
            "acc = 100 - acc if acc < 30",
            (60, 80),
            &[(20, 29), (60, 80)],
        );
    }

    #[test]
    fn test_reverse_range_matches_evaluating_every_value() {
        let lines = [
            "acc = acc + 7",
            "acc = 7 - acc",
            "acc = acc + 7 if acc > 5",
            "acc = acc + 7 if acc < 5",
            "acc = acc + -7 if acc > 5",
            "acc = acc + -7 if acc < 5",
            "acc = 7 - acc if acc > 5",
            "acc = 7 - acc if acc < 5",
        ];

        for line in lines {
            let evaluation = instruction(line);

            for (min, max) in (-20..=20).flat_map(|min| (min..=20).map(move |max| (min, max))) {
                // wide enough to hold anything that could land in the range
                let expected = (-50..=50)
                    .filter(|&value| (min..=max).contains(&evaluation.evaluate(value)))
                    .collect::<Vec<_>>();
                let actual = evaluation.reverse_range((min, max));

                assert_eq!(
                    values_in(&actual),
                    expected,
                    "`{line}` reversing {:?}: got {actual:?}",
                    (min, max)
                );
            }
        }
    }
}
