use aoc::prelude::*;
use utils::geometry::d2::coordinates::CardinalDirection;
use utils::geometry::d2::grid::Grid;
use utils::geometry::d2::vecs::Vec2;
use utils::prelude::*;
use utils::search::{astar, djikstra};

#[derive(Debug, Eq, PartialEq)]
pub enum Cell {
    Robot,
    Empty,
    Wall,
    Goal,
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Empty,
            '#' => Self::Wall,
            'S' => Self::Goal,
            '@' => Self::Robot,
            _ => unreachable!(),
        }
    }
}

fn distance_to_goal(grid: &Grid<Cell>, start: Vec2) -> u64 {
    let path = djikstra(
        &start,
        |r| {
            grid.neighbor_cells4(*r)
                .filter(|(_, c)| **c != Cell::Wall)
                .map(|(c, _)| (c, 1))
                .collect()
        },
        |r| grid.at(*r) == Some(&Cell::Goal),
    )
    .unwrap();

    (path.len() - 1) as u64
}

pub struct Day10;

impl AocSolution for Day10 {
    type Input = Vec<(Grid<Cell>, Vec<Vec2>)>;
    fn process_input(input: Input) -> Self::Input {
        input.split("\n\n").map(|i| {
            let grid = i.grid::<Cell>();

            let robots = grid
                .cells_matching(|c| *c == Cell::Robot)
                .into_iter()
                .collect::<Vec<_>>();

            (grid, robots)
        })
    }

    const PART1_SOLUTION: SolutionStatus = solution(32281804800i64);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let mut regions = vec![];

        for region in input {
            let (grid, robots) = region;
            let mut distance = 0;

            for robot in robots {
                distance += distance_to_goal(grid, *robot);
            }

            regions.push(distance);
        }

        regions.iter().product::<u64>()
    }

    const PART2_SOLUTION: SolutionStatus = solution(689375232);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let mut regions = vec![];

        for region in input {
            let (grid, robots) = region;
            let mut distance = 0;

            let distance_from_goal = grid
                .cells_matching(|c| *c != Cell::Wall)
                .iter()
                .map(|c| (*c, distance_to_goal(grid, *c)))
                .collect::<Map<_, _>>();

            let path = astar(
                &robots.clone(),
                |rs| {
                    CardinalDirection::ALL
                        .into_iter()
                        .map(|d| {
                            rs.iter()
                                .map(|&r| {
                                    let dest = r.move_in_direction(d);
                                    if *grid.at(dest).unwrap() == Cell::Wall {
                                        r
                                    } else {
                                        dest
                                    }
                                })
                                .collect::<Vec<_>>()
                        })
                        .map(|s| (s, 1u64))
                        .collect::<Vec<_>>()
                },
                |rs| rs.iter().map(|r| distance_from_goal[r]).max().unwrap(),
            )
            .unwrap();

            distance += path.len() - 1;

            regions.push(distance);
        }

        regions.iter().product::<usize>()
    }
}
