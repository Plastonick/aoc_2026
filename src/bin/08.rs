advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let lines = input.lines().collect::<Vec<_>>();
    let seed = lines[0].chars().skip("Seed: ".len()).collect::<String>();
    let start = lines[1]
        .chars()
        .skip("Password start: ".len())
        .collect::<String>()
        .parse::<_>()
        .unwrap();
    let length = lines[2]
        .chars()
        .skip("Password length: ".len())
        .collect::<String>()
        .parse::<_>()
        .unwrap();

    Some(elf_encryption(&seed, start, length))
}

pub fn part_two(input: &str) -> Option<String> {
    let lines = input.lines().collect::<Vec<_>>();
    let seed = lines[0].chars().skip("Seed: ".len()).collect::<String>();
    let start = lines[1]
        .chars()
        .skip("Password start: ".len())
        .collect::<String>()
        .parse::<i64>()
        .unwrap()
        + 100000000000000;
    let length = lines[2]
        .chars()
        .skip("Password length: ".len())
        .collect::<String>()
        .parse::<_>()
        .unwrap();

    let result = (0..length)
        .map(|i| elf_encryption_char(&seed, start + i))
        .collect::<String>();

    Some(result)
}

fn elf_encryption_char(seed: &str, char_index: i64) -> char {
    if (char_index as usize) < seed.len() {
        println!("returning char {char_index}");
        return seed.as_bytes()[char_index as usize] as char;
    }

    // ignoring the seed, the length of the password will be a triangular number
    let extra_chars = char_index - seed.len() as i64;

    // which step (n) in the elf_encryption did `char_index` get placed?
    let step_n = triangle_n_inverted(extra_chars as f64);

    // placed on step 'n', which took characters from `n-1`..=`2n-1`

    // and of stage n, when was this placed (first, second, etc.)
    let placed_at = extra_chars - triangle_n(step_n - 1);
    println!(
        "checking char {char_index} ({}). Placed on step {step_n} and placed at {placed_at} after start of {step_n}th triangular number {}",
        if char_index < 1000 {
            elf_encryption(&seed, char_index.try_into().unwrap(), 1)
        } else {
            "?".to_string()
        },
        triangle_n(step_n),
    );

    // Step 3:
    // abcdeacb
    //   ^^^   vvv
    // abcdeacbedc
    // 123456789
    //      <-----

    // the characters are placed in reverse order, so count back
    elf_encryption_char(seed, (step_n * 2) - placed_at)
}

// computes the n for which nth triangular number the given number falls in
fn triangle_n_inverted(total: f64) -> i64 {
    // (-b ± (b^2 - 4ac)^0.5) / 2a

    (-0.5 + ((0.25) + 2.0 * total).sqrt()).ceil() as i64
}

// computed triangular number
fn triangle_n(n: i64) -> i64 {
    (n * (n + 1)) / 2
}

fn elf_encryption(seed: &str, start: usize, length: usize) -> String {
    let mut password = seed.chars().collect::<Vec<_>>();
    let mut from = 0;

    while password.len() < start + length {
        let to = from * 2;
        for i in from..=to {
            let grab = from + (to - i);
            password.push(password[grab]);
        }

        from += 1;
    }

    password
        .iter()
        .skip(start - 1)
        .take(length)
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }

    #[test]
    fn test_per_char() {
        let start_at = 100_000_000_000_060;
        let result = (0..8)
            .map(|i| elf_encryption_char("abcde", start_at + i))
            .collect::<String>();

        assert_eq!(result, "edebcaac".to_string());
    }

    #[test]
    fn test_single_char() {
        let result = elf_encryption_char("abcde", 60);

        assert_eq!(result, ' ');
        // assert_eq!(result, 'd');
    }

    #[test]
    fn test_triangle_inv() {
        // check test_triangle_inv rounds the way I'd expect!
        assert_eq!(triangle_n_inverted(2.0), 2);
        assert_eq!(triangle_n_inverted(3.0), 2);
        assert_eq!(triangle_n_inverted(4.0), 3);
        assert_eq!(triangle_n_inverted(6.0), 3);
        assert_eq!(triangle_n_inverted(7.0), 4);
    }
}
