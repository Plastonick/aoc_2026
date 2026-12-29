use std::collections::VecDeque;

advent_of_code::solution!(9);

type Position = (i32, i32);
struct Board {
    inner: Vec<Vec<Tile>>,
}

impl Board {
    fn get(&self, pos: &(i32, i32)) -> Option<Tile> {
        if self.exists(pos) {
            Some(self.inner[pos.0 as usize][pos.1 as usize])
        } else {
            None
        }
    }

    fn set(&mut self, pos: &(i32, i32), tile: Tile) {
        if self.exists(pos) {
            self.inner[pos.0 as usize][pos.1 as usize] = tile;
        }
    }

    fn exists(&self, pos: &(i32, i32)) -> bool {
        if pos.0 < 0 || pos.1 < 0 {
            return false;
        }

        if pos.0 >= self.inner.len() as i32 {
            return false;
        }

        if pos.1 >= self.inner[pos.0 as usize].len() as i32 {
            return false;
        }

        true
    }

    fn print_cost(&self) -> usize {
        self.inner
            .iter()
            .enumerate()
            .map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .map(|(c, tile)| cost_factor(&(r, c)) * tile.print_cost())
                    .sum::<usize>()
            })
            .sum()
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

    fn print_cost(&self) -> usize {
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
}

/// Each direction gets its own bit, so a set of them fits in one number.
const DIRECTIONS: [(u8, Position); 4] = [
    (0b0001, (-1, 0)), // up
    (0b0010, (1, 0)),  // down
    (0b0100, (0, -1)), // left
    (0b1000, (0, 1)),  // right
];

pub fn part_one(input: &str) -> Option<u64> {
    let cost = repair(parse_map(input)).print_cost();

    Some(cost as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let _map = repair(parse_map(input));

    // need to make a single continuous loop, in theory there should only be one?
    // just do BFS? Probably fine...
    // start at (0, 0) and keep going until we're back to (0, 0) again and the path.len == map.len

    None
}

/// Fills in damaged traces until nothing more can be deduced.
///
/// Each deduction can unlock its neighbours, so one pass isn't enough.
fn repair(mut map: Board) -> Board {
    let mut check = VecDeque::from_iter(map.inner.iter().enumerate().flat_map(|(r, row)| {
        row.iter()
            .enumerate()
            .map(move |(c, _)| (r as i32, c as i32))
    }));

    while let Some(pos) = check.pop_front() {
        let tile = map.get(&pos).unwrap_or(Tile::Wall);
        if tile.is_known() {
            continue;
        }

        // determine if the tile can be chosen; if it can, set the tile
        let empty_neighbors = force_type(&map, pos).map_or(vec![], |t| {
            // update the map's inner
            map.set(&pos, t);
            DIRECTIONS
                .iter()
                .map(|(_, d)| (pos.0 + d.0, pos.1 + d.1))
                .filter(|pos| map.get(pos).is_none_or(|t| !t.is_known()))
                .collect::<Vec<_>>()
        });

        // ... and re-analyze its neighbors
        empty_neighbors.into_iter().for_each(|n| check.push_back(n));
    }

    map
}

fn force_type(map: &Board, (row, col): Position) -> Option<Tile> {
    let (decisive, possible) =
        DIRECTIONS
            .iter()
            .fold((0, 0), |(decisive, possible), (bit, (dr, dc))| {
                match map.get(&(row + dr, col + dc)).unwrap_or(Tile::Wall) {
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

fn cost_factor(pos: &(usize, usize)) -> usize {
    1 + pos.0 + pos.1 * 1000
}

fn parse_map(input: &str) -> Board {
    let inner = input
        .lines()
        .map(|row| {
            row.chars()
                .map(move |el| match el {
                    '.' => Tile::Empty,
                    '|' => Tile::Vert,
                    '-' => Tile::Horz,
                    'F' => Tile::DownRight,
                    '7' => Tile::DownLeft,
                    'L' => Tile::UpRight,
                    'J' => Tile::UpLeft,
                    '#' => Tile::Wall,
                    _ => panic!("Unexpected tile type '{el}'"),
                })
                .collect()
        })
        .collect::<Vec<Vec<_>>>();

    Board { inner }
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
