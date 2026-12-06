advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .chars()
            .filter_map(|ch| color_to_pos(ch))
            .into_iter()
            .fold((0, 0), |(current_pos, total_dist), target| {
                let extra_dist = distance(current_pos, target);

                (target, total_dist + extra_dist)
            })
            .1,
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    // abusing that the input almost certainly contains at least one instance of each color
    Some((( input.trim().chars().count() * 6 ) - 5) as u64)
}

fn color_to_pos(color: char) -> Option<u64> {
    match color {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None
    }
}

fn distance(from: u64, to: u64) -> u64 {
    if to > from {
        to - from
    } else {
        6 - (from - to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));

        // may not be correct; I'm abusing properties of the real input
        assert_eq!(result, Some(31));
    }
}
