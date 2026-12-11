use std::cmp::{max, min};
use std::collections::HashSet;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let trees = find_trees(input);

    // don't need to search past this point for a bottom-right vertex
    let (max_x, max_y) = trees_limit(&trees);

    Some(
        trees
            .iter()
            .map(|pos| count_squares(pos, &trees, &(max_x, max_y), 0))
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let trees = find_trees(input);

    // don't need to search past this point for a bottom-right vertex
    let (max_x, max_y) = trees_limit(&trees);

    Some(
        trees
            .iter()
            .map(|pos| count_squares(pos, &trees, &(max_x, max_y), i32::MAX))
            .sum(),
    )
}

fn trees_limit(trees: &HashSet<(i32, i32)>) -> (i32, i32) {
    trees.iter().fold((0, 0), |(max_r, max_c), (r, c)| {
        (max(max_r, *r), max(max_c, *c))
    })
}

fn count_squares(
    bottom_left: &(i32, i32),
    trees: &HashSet<(i32, i32)>,
    limit: &(i32, i32),
    dx_lim: i32,
) -> u64 {
    let upper_bound = (limit.0 - bottom_left.0, limit.1 - bottom_left.1);

    let mut total = 0;
    for dy in 1..=upper_bound.1 {
        for dx in 0..=min(upper_bound.0, dx_lim) {
            if dy == 0 && dx == 0 {
                continue;
            }

            total += if is_square(trees, &(dx, dy), &bottom_left) {
                1
            } else {
                0
            };
        }
    }

    total
}

fn is_square(trees: &HashSet<(i32, i32)>, vector: &(i32, i32), bottom_left: &(i32, i32)) -> bool {
    let mut delta = *vector;
    let mut check = *bottom_left;
    let mut all_checks = vec![check];
    let mut all_deltas = vec![];

    for _ in 0..3 {
        check = (check.0 + delta.0, check.1 + delta.1);
        all_checks.push(check);
        all_deltas.push(delta);

        if !trees.contains(&check) {
            return false;
        }

        delta = (-delta.1, delta.0);
    }

    true
}

fn find_trees(input: &str) -> HashSet<(i32, i32)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars().enumerate().filter_map(move |(col, ch)| {
                if ch == '#' {
                    Some((row as i32, col as i32))
                } else {
                    None
                }
            })
        })
        .collect::<HashSet<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
