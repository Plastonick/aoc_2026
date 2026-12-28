use crate::Tile::Vert;
use std::collections::HashMap;

advent_of_code::solution!(9);

type Position = (i32, i32);

pub fn part_one(input: &str) -> Option<u64> {
    let mut map = parse_map(input);
    let mut mutated = true;

    while mutated {
        // reset for loop
        mutated = false;
        let view_map = map.clone();

        map = map
            .into_iter()
            .map(|(pos, curr_tile)| {
                force_type(&view_map, &pos).map_or((pos, curr_tile), |new_tile| {
                    mutated = true;
                    (pos, new_tile)
                })
            })
            .collect::<HashMap<_, _>>()
    }

    Some(
        map.iter()
            .map(|(k, v)| cost_factor(k) * v.print_cost())
            .sum(),
    )
}

// F-7#F7
// L.....
// F..JF.
// L..7..
// F.....
// L-J#LJ

pub fn part_two(input: &str) -> Option<u64> {
    let mut map = parse_map(input);

    let mut mutated = true;

    while mutated {
        // reset for loop
        mutated = false;
        let view_map = map.clone();

        map = map
            .into_iter()
            .map(|(pos, curr_tile)| {
                force_type(&view_map, &pos).map_or((pos, curr_tile), |new_tile| {
                    mutated = true;
                    (pos, new_tile)
                })
            })
            .collect::<HashMap<_, _>>()
    }

    // need to make a single continuous loop, in theory there should only be one?
    // just do BFS? Probably fine...
    // start at (0, 0) and keep going until we're back to (0, 0) again and the path.len == map.len

    None
}

fn force_type(map: &HashMap<Position, Tile>, pos: &Position) -> Option<Tile> {
    if map.get(pos)?.is_known() {
        return None;
    }

    // up, down, left, right
    //  1,    2,    4,     8
    let feeding_in = [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let p = (pos.0 + d.0, pos.1 + d.1);

            let (decisive, can_come_from) = map.get(&p).unwrap_or(&Tile::Wall).can_come_from(&d);
            (
                decisive,
                if can_come_from {
                    (0..i).fold(1, |acc, _| acc * 2)
                } else {
                    0
                },
            )
        })
        .collect::<Vec<(bool, u8)>>();

    // if there are two that necessarily feed into this, then only consider them
    let must_be_decisive = feeding_in.iter().filter(|(decisive, _)| *decisive).count() >= 2;

    let neighbour_val = feeding_in
        .iter()
        .filter_map(|(decisive, val)| {
            if !must_be_decisive || *decisive {
                Some(val)
            } else {
                None
            }
        })
        .sum();

    match neighbour_val {
        3 => Some(Tile::Vert),
        5 => Some(Tile::UpLeft),
        9 => Some(Tile::UpRight),
        6 => Some(Tile::DownLeft),
        10 => Some(Tile::DownRight),
        12 => Some(Tile::Horz),
        _ => None,
    }
}

// without decisive logic
// F.7#F7
// L.....
// F..JF.
// L..7..
// F.....
// L.J#LJ

// with decisive logic
// F-7#F7
// L.....
// F...F.
// L..7..
// F.....
// L-J#LJ

#[derive(Debug, Clone, Copy)]
enum Tile {
    Empty,
    Wall,
    Vert,
    Horz,
    DownRight,
    UpRight,
    DownLeft,
    UpLeft,
}

impl Tile {
    fn is_known(&self) -> bool {
        match self {
            Tile::Empty => false,
            _ => true,
        }
    }

    fn as_char(&self) -> char {
        match self {
            Tile::Empty => '.',
            Tile::Wall => '#',
            Tile::Vert => '|',
            Tile::Horz => '-',
            Tile::DownRight => 'F',
            Tile::UpRight => 'L',
            Tile::DownLeft => '7',
            Tile::UpLeft => 'J',
        }
    }

    fn print_cost(&self) -> u64 {
        match self {
            Tile::Vert => 2,
            Tile::Horz => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
            _ => 0,
        }
    }

    fn can_come_from(&self, from: &Position) -> (bool, bool) {
        let can_come_from = self.comes_from(from);

        match self {
            Tile::Empty => (false, true),
            _ => (can_come_from, self.comes_from(from)),
        }
    }

    fn comes_from(&self, from: &Position) -> bool {
        let left = &(0, -1);
        let right = &(0, 1);
        let up = &(-1, 0);
        let down = &(1, 0);

        match self {
            Tile::Vert => from == up || from == down,
            Tile::Horz => from == left || from == right,
            Tile::UpLeft => from == down || from == right,
            Tile::UpRight => from == down || from == left,
            Tile::DownLeft => from == up || from == right,
            Tile::DownRight => from == up || from == left,
            _ => false,
        }
    }

    fn neighbours(&self) -> Vec<Position> {
        let left = (0, -1);
        let right = (0, 1);
        let up = (-1, 0);
        let down = (1, 0);

        match self {
            Tile::Vert => vec![up, down],
            Tile::Horz => vec![left, right],
            Tile::UpLeft => vec![up, left],
            Tile::UpRight => vec![up, right],
            Tile::DownLeft => vec![down, left],
            Tile::DownRight => vec![down, right],
            Tile::Empty => vec![up, down, left, right], // can feasibly reach any
            _ => vec![],
        }
    }

    fn heat(&self) -> u32 {
        match self {
            Tile::Empty => 1,
            Tile::Wall => 0,
            _ => 10,
        }
    }
}

fn cost_factor(pos: &Position) -> u64 {
    (1 + pos.0 + pos.1 * 1000) as u64
}

// | takes 2 microseconds to print.
// - takes 3 microseconds to print.
// F takes 5 microseconds to print.
// 7 takes 7 microseconds to print.
// L takes 11 microseconds to print.
// J takes 13 microseconds to print.

fn parse_map(input: &str) -> HashMap<Position, Tile> {
    let map = input
        .lines()
        .enumerate()
        .flat_map(|(r, row)| {
            row.chars().enumerate().filter_map(move |(c, el)| {
                match el {
                    '.' => Some(Tile::Empty),
                    '|' => Some(Tile::Vert),
                    '-' => Some(Tile::Horz),
                    'F' => Some(Tile::DownRight),
                    '7' => Some(Tile::DownLeft),
                    'L' => Some(Tile::UpRight),
                    'J' => Some(Tile::UpLeft),
                    _ => None,
                }
                .map(|t| ((r as i32, c as i32), t))
            })
        })
        .collect::<HashMap<_, _>>();

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
