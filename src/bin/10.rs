use pathfinding::prelude::astar;
use std::collections::HashMap;

advent_of_code::solution!(10);

type Map = Vec<Vec<bool>>;
type Position = (i32, i32);
type Positions = Vec<Position>;
type Robots = Positions;
type Destinations = Positions;
type Problem = (Map, Robots, Destinations);

const DIRECTIONS: [Position; 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

pub fn part_one(input: &str) -> Option<u64> {
    let problems = parse_problems(input);

    Some(
        problems
            .into_iter()
            .map(score)
            .collect::<Vec<_>>()
            .iter()
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let problems = parse_problems(input);

    Some(
        problems
            .into_iter()
            .map(broadcast_score)
            .collect::<Vec<_>>()
            .iter()
            .product(),
    )
}

fn parse_problems(input: &str) -> Vec<Problem> {
    input
        .split("\n\n")
        .map(|grid| {
            let mut robots = Vec::new();
            let mut destinations = Vec::new();

            let map = grid
                .lines()
                .enumerate()
                .map(|(r, row)| {
                    row.chars()
                        .enumerate()
                        .map(|(c, ch)| match ch {
                            '.' => true,
                            '@' => {
                                robots.push((r as i32, c as i32));
                                true
                            }
                            'S' => {
                                destinations.push((r as i32, c as i32));
                                true
                            }
                            '#' => false,
                            _ => panic!("Unexpected! '{ch}'"),
                        })
                        .collect()
                })
                .collect::<Vec<Vec<_>>>();

            (map, robots, destinations)
        })
        .collect::<Vec<_>>()
}

fn broadcast_score((map, robots, destinations): Problem) -> u64 {
    let res = astar(
        &robots,
        |p| {
            DIRECTIONS
                .iter()
                .map(|d| apply_direction(&map, d, p))
                .map(|s| (s, 1))
                .collect::<Vec<_>>()
        },
        |x| {
            let max_deltas = x
                .iter()
                .zip(&destinations)
                .map(|(r, d)| (r.0.abs_diff(d.0), r.1.abs_diff(d.1)))
                .fold((0, 0), |acc, delta| {
                    (acc.0.max(delta.0), acc.1.max(delta.1))
                });

            (max_deltas.0 + max_deltas.1) as u64
        },
        |x| x.iter().zip(&destinations).all(|(r, d)| r == d),
    )
    .unwrap();

    res.1
}

fn apply_direction(map: &Map, d: &Position, robots: &Robots) -> Vec<(i32, i32)> {
    robots
        .iter()
        .map(|r| {
            let new_pos = (r.0 + d.0, r.1 + d.1);

            if contains(&map, &new_pos) {
                new_pos
            } else {
                *r
            }
        })
        .collect::<Vec<_>>()
}

fn score(problem: Problem) -> u64 {
    let (map, robots, destinations) = problem;

    // distances to each dest per robot
    let distances = robots
        .iter()
        .zip(destinations)
        .map(|(robot, destination)| route(&map, robot, &destination))
        .collect::<Vec<_>>();

    distances.iter().sum()
}

fn route(map: &Map, robot: &Position, destination: &Position) -> u64 {
    let mut wave = vec![*robot];
    let mut visited: HashMap<Position, u64> = HashMap::new();
    let mut distance = 0;

    while !wave.is_empty() {
        distance += 1;

        wave = wave
            .into_iter()
            .flat_map(|x| neighbors(map, x))
            .filter(|n| !visited.contains_key(n))
            .collect::<Vec<_>>();

        for n in wave.iter() {
            visited.insert(*n, distance);
        }
    }

    *visited.get(destination).unwrap()
}

fn neighbors(map: &Map, pos: Position) -> Positions {
    DIRECTIONS
        .map(|d| (d.0 + pos.0, d.1 + pos.1))
        .into_iter()
        .filter(|pos| contains(map, pos))
        .collect::<Vec<_>>()
}

fn contains(map: &Map, (x, y): &Position) -> bool {
    if x < &0 || y < &0 {
        return false;
    }

    let x = *x as usize;
    let y = *y as usize;

    if x >= map.len() {
        return false;
    }

    if y >= map[x].len() {
        return false;
    }

    map[x][y]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21 * 16 * 34));
    }

    #[test]
    fn test_two_example_one() {
        let problem = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

        let result = part_two(problem);
        assert_eq!(result, Some(21));
    }
}
