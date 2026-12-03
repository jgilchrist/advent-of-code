use aoc::prelude::*;
use utils::geometry::d2::grid::Grid;
use utils::geometry::d2::shapes::{Quadrilateral, Square};

pub struct Day03;

#[derive(Debug, PartialEq, Eq)]
pub enum Position {
    Tree,
    Ground,
}

impl From<char> for Position {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Tree,
            '.' => Self::Ground,
            _ => unreachable!(),
        }
    }
}

impl AocSolution for Day03 {
    type Input = Grid<Position>;
    fn process_input(input: Input) -> Self::Input {
        input.grid()
    }

    const PART1_SOLUTION: SolutionStatus = solution(408);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        fn is_tree_square(grid: &Grid<Position>, square: Square) -> bool {
            square
                .corners()
                .all(|corner| grid.at(corner).is_some_and(|c| *c == Position::Tree))
        }

        input
            .iter_coords()
            .map(|c| {
                (1..(input.x_size() as i32 - c.x))
                    .filter(|&i| is_tree_square(input, Square::new(c, c + (i, i))))
                    .count()
            })
            .sum::<usize>()
    }

    const PART2_SOLUTION: SolutionStatus = solution(2529);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        fn is_tree_quad(grid: &Grid<Position>, quad: Quadrilateral) -> bool {
            quad.corners()
                .all(|corner| grid.at(corner).is_some_and(|c| *c == Position::Tree))
        }

        input
            .iter_coords()
            .map(|c| {
                let mut squares = 0;

                for side in 1..input.x_size() as i32 {
                    for i in 0..side {
                        let top_left = c;
                        let top_right = top_left + (side - i, i);
                        let bottom_right = top_right + (-i, side - i);
                        let bottom_left = bottom_right + (i - side, -i);

                        let quad =
                            Quadrilateral::new(top_left, top_right, bottom_left, bottom_right);

                        if is_tree_quad(input, quad) {
                            squares += 1;
                        }
                    }
                }
                squares
            })
            .sum::<usize>()
    }
}
