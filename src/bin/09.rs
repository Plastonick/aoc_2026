use std::collections::{HashMap, VecDeque};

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
            let curr = self.get(pos).unwrap();
            if curr.is_known() && curr != tile {
                panic!("Uh oh!")
            }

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

    fn positions(&self) -> impl Iterator<Item = Position> + '_ {
        self.inner
            .iter()
            .enumerate()
            .flat_map(|(r, row)| (0..row.len()).map(move |c| (r as i32, c as i32)))
    }

    /// Whether `from` holds a known trace that connects towards `to`.
    fn points_at(&self, from: Position, to: Position) -> bool {
        self.get(&from).is_some_and(|tile| {
            tile.is_known() && tile.neighbours().contains(&(to.0 - from.0, to.1 - from.1))
        })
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

    fn print_board(&self) {
        for row in self.inner.iter() {
            println!("{}", row.iter().map(|el| el.as_char()).collect::<String>())
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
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
        self != &Tile::Empty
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

    // F-7#F7
    // L7|FJ|
    // FJLJFJ
    // L7F7L7
    // FJ|L7|
    // L-J#LJ

    fn as_char(&self) -> char {
        match self {
            Tile::Vert => '|',
            Tile::Horz => '-',
            Tile::DownRight => 'F',
            Tile::DownLeft => '7',
            Tile::UpRight => 'L',
            Tile::UpLeft => 'J',
            Tile::Wall => '#',
            Tile::Empty => ' ',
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
    let map = close_loop(repair(parse_map(input)));

    // map.print_board();

    Some(map.print_cost() as u64)
}

/// Deduces the remaining traces, given that they all form one single loop.
///
/// Joining two ends of the same chain would close a loop early and strand the
/// other tiles, so that connection can be ruled out.
fn close_loop(mut map: Board) -> Board {
    loop {
        let (chains, chain_count) = find_chains(&map);

        // Joining two chains affects both far ends, not just the neighbours,
        // so this sweeps the whole board rather than using a queue.
        let forced = map
            .positions()
            .filter(|pos| map.get(pos) == Some(Tile::Empty))
            .filter_map(|pos| {
                // Once there's only one chain left, closing it is the goal
                let closes_early = |n| chain_count > 1 && chains.get(&pos) == chains.get(&n);

                Some((pos, force_type(&map, pos, closes_early)?))
            })
            .collect::<Vec<_>>();

        if forced.is_empty() {
            return map;
        }

        forced.iter().for_each(|(pos, tile)| map.set(pos, *tile));
    }
}

/// Labels every tile with the chain of connected traces it belongs to, and
/// counts the chains. A tile with no known connections is its own chain.
fn find_chains(map: &Board) -> (HashMap<Position, usize>, usize) {
    let mut chains = HashMap::new();
    let mut count = 0;

    for start in map.positions() {
        if map.get(&start) == Some(Tile::Wall) || chains.contains_key(&start) {
            continue;
        }

        let mut to_visit = vec![start];
        while let Some(pos) = to_visit.pop() {
            if chains.insert(pos, count).is_none() {
                to_visit.extend(
                    DIRECTIONS
                        .iter()
                        .map(|(_, (dr, dc))| (pos.0 + dr, pos.1 + dc))
                        .filter(|&n| map.points_at(pos, n) || map.points_at(n, pos)),
                );
            }
        }

        count += 1;
    }

    (chains, count)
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
        let empty_neighbors = force_type(&map, pos, |_| false).map_or(vec![], |t| {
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

/// `is_blocked` rules out connecting to a damaged neighbour.
fn force_type(
    map: &Board,
    (row, col): Position,
    is_blocked: impl Fn(Position) -> bool,
) -> Option<Tile> {
    let (decisive, possible) =
        DIRECTIONS
            .iter()
            .fold((0, 0), |(decisive, possible), (bit, (dr, dc))| {
                match map.get(&(row + dr, col + dc)).unwrap_or(Tile::Wall) {
                    Tile::Empty if is_blocked((row + dr, col + dc)) => (decisive, possible),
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
