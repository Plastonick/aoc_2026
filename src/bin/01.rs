use std::cmp::Ordering;
use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    Some(freqs_top_product(input, |a, b| b.cmp(a)))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(freqs_top_product(input, |a, b| a.cmp(b)))
}

fn freqs_top_product<F>(input: &str, mut compare: F) -> u64
where
    F: FnMut(&u64, &u64) -> Ordering,
{
    let mut frequencies = input
        .lines()
        .fold(HashMap::new(), |mut freqs, num_str| {
            let num = num_str.parse::<u64>().unwrap();
            *freqs.entry(num).or_insert(0) += 1;

            freqs
        })
        .into_iter()
        .collect::<Vec<_>>();

    frequencies.sort_by(|(_, a), (_, b)| compare(a, b));

    frequencies.iter().take(3).map(|(x, _)| x).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
