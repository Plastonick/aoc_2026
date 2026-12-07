use std::cmp::{max, min};
use std::collections::HashSet;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let trees = find_trees(input);

    // don't need to search past this point for a bottom-right vertex
    let (max_r, max_c) = trees.iter().fold((0, 0), |(max_r, max_c), (r, c)| {
        (max(max_r, *r), max(max_c, *c))
    });

    Some(
        trees
            .iter()
            .map(|pos| count_squares(pos, &trees, &(max_r, max_c)))
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let trees = find_trees(input);

    // don't need to search past this point for a bottom-right vertex
    let (max_r, max_c) = trees.iter().fold((0, 0), |(max_r, max_c), (r, c)| {
        (max(max_r, *r), max(max_c, *c))
    });

    Some(
        trees
            .iter()
            .map(|pos| count_squares(pos, &trees, &(max_r, max_c)))
            .sum(),
    )
}

fn count_squares(
    top_left: &(usize, usize),
    trees: &HashSet<(usize, usize)>,
    limit: &(usize, usize),
) -> u64 {
    let upper_bound = min(limit.0 - top_left.0, limit.1 - top_left.1);

    let mut total = 0;
    for d1 in 1..=upper_bound {
        // check bottom right
        if !trees.contains(&(top_left.0 + d1, top_left.1 + d1)) {
            continue;
        }

        // and bottom left
        if !trees.contains(&(top_left.0 + d1, top_left.1)) {
            continue;
        }

        // and top right
        if !trees.contains(&(top_left.0, top_left.1 + d1)) {
            continue;
        }

        total += 1;
    }

    total
}

fn find_trees(input: &str) -> HashSet<(usize, usize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars().enumerate().filter_map(
                move |(col, ch)| {
                    if ch == '#' { Some((row, col)) } else { None }
                },
            )
        })
        .collect::<HashSet<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
