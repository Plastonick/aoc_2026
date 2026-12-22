use advent_of_code::{rotate_clockwise, transpose};
use std::collections::HashMap;

advent_of_code::solution!(6);

type Vec2 = (i64, i64);

// the 8 symmetries of a square: 4 rotations, then the same 4 after a transpose
const ORIENTATIONS: [fn(Vec2) -> Vec2; 8] = [
    |(r, c)| (r, c),
    |(r, c)| (c, -r),
    |(r, c)| (-r, -c),
    |(r, c)| (-c, r),
    |(r, c)| (c, r),
    |(r, c)| (r, -c),
    |(r, c)| (-c, -r),
    |(r, c)| (-r, c),
];

pub fn part_one(input: &str) -> Option<u64> {
    let connectors = parse_connections(input);

    find_middle(&connectors)
}

pub fn part_two(input: &str) -> Option<String> {
    let connectors = parse_connections(input);
    let grid = generate_grid(&connectors)?;

    let locate = |id| find_coordinate_of(id, &grid).map(|(r, c)| (r as i64, c as i64));
    let sub = |a: Vec2, b: Vec2| (a.0 - b.0, a.1 - b.1);

    // where the puzzle says 1, 2 and 3 are
    let [e1, e2, e3]: [Vec2; 3] = [(47, 30), (29, 59), (56, 35)];
    // let [e1, e2, e3]: [Vec2; 3] = [(11, 20), (10, 22), (12, 20)];
    // where they are in our grid
    let (p1, p2, p3, target) = (locate(1)?, locate(2)?, locate(3)?, locate(2026)?);

    let orient = ORIENTATIONS
        .iter()
        .find(|f| f(sub(p2, p1)) == sub(e2, e1) && f(sub(p3, p1)) == sub(e3, e1))?;

    // offset from pin 1 to 2026 in our grid, turned into the puzzle's orientation
    let (dr, dc) = orient(sub(target, p1));

    // apply that offset to where the puzzle says pin 1 is
    let answer = (e1.0 + dr, e1.1 + dc);

    Some(format!("{},{}", answer.0, answer.1))
}

fn find_coordinate_of(id: u64, grid: &Vec<Vec<u64>>) -> Option<(usize, usize)> {
    grid.iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|&el| el == id).map(|c| (r, c)))
}

fn parse_connections(input: &str) -> HashMap<u64, Vec<u64>> {
    input.lines().fold(HashMap::new(), |mut acc, line| {
        let (left, rights) = line_to_connectors(line);

        for right in rights {
            acc.entry(left).or_insert(vec![]).push(right);
            acc.entry(right).or_insert(vec![]).push(left);
        }

        acc
    })
}

fn find_middle(connectors: &HashMap<u64, Vec<u64>>) -> Option<u64> {
    generate_grid(&connectors).map(|grid| {
        let x_mid = grid.len() / 2;
        let y_mid = grid[x_mid].len() / 2;

        grid[x_mid][y_mid]
    })
}

fn generate_grid(connectors: &HashMap<u64, Vec<u64>>) -> Option<Vec<Vec<u64>>> {
    let mut grid = vec![vec![0; connectors.len().isqrt()]; connectors.len().isqrt()];
    let corner = connectors
        .iter()
        .find(|(_, connections)| connections.len() == 2)?;

    let mut seen = HashMap::new();
    insert_to_grid(*corner.0, (0, 0), &mut grid, &mut seen);
    insert_to_grid(corner.1[0], (1, 0), &mut grid, &mut seen);
    insert_to_grid(corner.1[1], (0, 1), &mut grid, &mut seen);

    let mut wave = vec![
        (corner.1[0], seen.get(&corner.1[0]).unwrap().clone()),
        (corner.1[1], seen.get(&corner.1[1]).unwrap().clone()),
    ];

    // for each element in the wave, get all their unseen-connectors alongside which positions they link to;
    // something like: u64: [(x, y), ...] then,
    // 1. if there's a single connection then it's an edge; pick the non-zero ordinate and increment that
    // 2. if there are two connections then pick the max of each ordinate
    // 3. there shouldn't be three!

    loop {
        wave = wave
            .into_iter()
            .fold(HashMap::new(), |mut acc, (id, pos)| {
                let new_elements = connectors
                    .get(&id)
                    .unwrap()
                    .iter()
                    .filter(|&x| !seen.contains_key(x))
                    .collect::<Vec<_>>();

                for new_element in new_elements {
                    acc.entry(new_element).or_insert(vec![]).push(pos)
                }

                acc
            })
            .into_iter()
            .filter_map(|(id, neighbours)| {
                let new_pos = match neighbours.len() {
                    0 => None,
                    1 => {
                        let neighbour = neighbours[0];
                        if neighbour.0 == 0 {
                            Some((0, neighbour.1 + 1))
                        } else if neighbour.1 == 0 {
                            Some((neighbour.0 + 1, 0))
                        } else {
                            panic!("Expected edge!")
                        }
                    }
                    2 => Some((
                        neighbours[0].0.max(neighbours[1].0),
                        neighbours[0].1.max(neighbours[1].1),
                    )),
                    _ => panic!("Unexpected number of neighbours for {id}"),
                }?;

                insert_to_grid(*id, new_pos, &mut grid, &mut seen);
                Some((*id, new_pos))
            })
            .collect();

        if wave.len() == 0 {
            break;
        }
    }

    Some(grid)
}

fn insert_to_grid(
    id: u64,
    pos: (u64, u64),
    grid: &mut Vec<Vec<u64>>,
    seen: &mut HashMap<u64, (u64, u64)>,
) {
    grid[pos.0 as usize][pos.1 as usize] = id;
    seen.insert(id, pos);
}

fn line_to_connectors(line: &str) -> (u64, Vec<u64>) {
    let (left, right_str) = line.split_once('-').unwrap();

    (
        left.parse().unwrap(),
        right_str
            .split(',')
            .map(|num| num.parse().unwrap())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
