advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines().map(|l| min_segment_length(l)).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(min_segment_length(&input.replace("\n", "")))
}

fn min_segment_length(pattern: &str) -> u64 {
    // naively test each possible segment length from shortest to longest until we get a match
    for len in 1..pattern.len() {
        if pattern_satisfies_len(pattern, len) {
            return len as u64
        }
    }

    // the length of the pattern itself is always trivially valid, albeit maximal
    pattern.len() as u64
}

fn pattern_satisfies_len(pattern: &str, len: usize) -> bool {
    let mut req_ch = vec![None; len];

    for (i, ch) in pattern.chars().enumerate() {
        // trivially anything, just ignore it
        if ch == '?' {
            continue;
        }

        let window_index = i % len;

        match req_ch[window_index] {
            Some(req_ch) => {
                // we've got the wrong required character!
                if req_ch != ch {
                    return false;
                } else {
                    // do nothing, we match the required character, all is good in the world, continue searching
                }
            },
            // no required character yet, set it!
            None => req_ch[window_index] = Some(ch),
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_min_segment_length() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (pattern, expected) in cases {
            assert_eq!(min_segment_length(pattern), expected, "pattern: {pattern:?}");
        }
    }
}
