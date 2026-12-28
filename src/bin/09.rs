use std::collections::HashMap;

advent_of_code::solution!(9);

type Position = (i32, i32);
type Board = HashMap<Position, Tile>;

/// Each direction gets its own bit, so a set of them fits in one number.
const DIRECTIONS: [(u8, Position); 4] = [
    (0b0001, (-1, 0)), // up
    (0b0010, (1, 0)),  // down
    (0b0100, (0, -1)), // left
    (0b1000, (0, 1)),  // right
];

pub fn part_one(input: &str) -> Option<u64> {
    let cost = repair(parse_map(input))
        .iter()
        .map(|(pos, tile)| cost_factor(pos) * tile.print_cost())
        .sum();

    Some(cost)
}

// F-7#F7
// L.....
// F..JF.
// L..7..
// F.....
// L-J#LJ

pub fn part_two(input: &str) -> Option<u64> {
    let map = repair(parse_map(input));

    // need to make a single continuous loop, in theory there should only be one?
    // just do BFS? Probably fine...
    // start at (0, 0) and keep going until we're back to (0, 0) again and the path.len == map.len

    None
}

/// Fills in damaged traces until nothing more can be deduced.
///
/// Each deduction can unlock its neighbours, so one pass isn't enough.
fn repair(mut map: Board) -> Board {
    loop {
        let forced: Vec<_> = map
            .iter()
            .filter(|(_, tile)| !tile.is_known())
            .filter_map(|(&pos, _)| Some((pos, force_type(&map, pos)?)))
            .collect();

        if forced.is_empty() {
            return map;
        }

        map.extend(forced);
    }
}

fn force_type(map: &Board, (row, col): Position) -> Option<Tile> {
    let (decisive, possible) =
        DIRECTIONS
            .iter()
            .fold((0, 0), |(decisive, possible), (bit, (dr, dc))| {
                match map.get(&(row + dr, col + dc)).unwrap_or(&Tile::Wall) {
                    Tile::Empty => (decisive, possible | bit),
                    tile if tile.neighbours().contains(&(-dr, -dc)) => {
                        (decisive | bit, possible | bit)
                    }
                    _ => (decisive, possible),
                }
            });

    // A trace only has two ends, so once two neighbours definitely feed into
    // this one, the merely possible ones can be ignored.
    let feeding_in = if decisive.count_ones() >= 2 {
        decisive
    } else {
        possible
    };

    match feeding_in {
        0b0011 => Some(Tile::Vert),
        0b1100 => Some(Tile::Horz),
        0b0101 => Some(Tile::UpLeft),
        0b1001 => Some(Tile::UpRight),
        0b0110 => Some(Tile::DownLeft),
        0b1010 => Some(Tile::DownRight),
        _ => None,
    }
}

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
        !matches!(self, Tile::Empty)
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

    fn neighbours(&self) -> &'static [Position] {
        const UP: Position = (-1, 0);
        const DOWN: Position = (1, 0);
        const LEFT: Position = (0, -1);
        const RIGHT: Position = (0, 1);

        match self {
            Tile::Vert => &[UP, DOWN],
            Tile::Horz => &[LEFT, RIGHT],
            Tile::UpLeft => &[UP, LEFT],
            Tile::UpRight => &[UP, RIGHT],
            Tile::DownLeft => &[DOWN, LEFT],
            Tile::DownRight => &[DOWN, RIGHT],
            Tile::Empty => &[UP, DOWN, LEFT, RIGHT], // can feasibly reach any
            Tile::Wall => &[],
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

fn parse_map(input: &str) -> Board {
    input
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
        .collect()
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
    fn test_part_one_undamaged() {
        assert_eq!(part_one("F-7\n|#|\nL-J"), Some(50104));
    }

    #[test]
    fn test_part_one_larger() {
        let input = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        assert_eq!(part_one(input), Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
