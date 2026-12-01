use aoc::prelude::*;
use utils::geometry::d2::shapes::Square;
use utils::prelude::*;

pub struct Day06;

#[derive(Debug)]
pub enum Command {
    TurnOff,
    TurnOn,
    Toggle,
}

impl AocSolution for Day06 {
    type Input = Vec<(Square, Command)>;
    fn process_input(input: Input) -> Self::Input {
        let next_square = |mut c: inputs::Captures| -> Square {
            Square::new((c.next_i32(), c.next_i32()), (c.next_i32(), c.next_i32()))
        };

        input.lines().with_regexes(vec![
            (
                r"turn on (\d+),(\d+) through (\d+),(\d+)",
                Box::new(move |mut c| (next_square(c), Command::TurnOn)),
            ),
            (
                r"turn off (\d+),(\d+) through (\d+),(\d+)",
                Box::new(move |mut c| (next_square(c), Command::TurnOff)),
            ),
            (
                r"toggle (\d+),(\d+) through (\d+),(\d+)",
                Box::new(move |mut c| (next_square(c), Command::Toggle)),
            ),
        ])
    }

    const PART1_SOLUTION: SolutionStatus = solution(400410);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let mut points = Vec::new();

        for x in 0..1000 {
            for y in 0..1000 {
                let pt = (x, y);
                let mut lit = false;

                for (square, command) in input {
                    if square.contains(pt) {
                        lit = match command {
                            Command::TurnOn => true,
                            Command::TurnOff => false,
                            Command::Toggle => !lit,
                        }
                    }
                }

                if lit {
                    points.push(pt);
                }
            }
        }

        points.len()
    }

    const PART2_SOLUTION: SolutionStatus = solution(15343601);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let mut total_brightness = 0;

        for x in 0..1000 {
            for y in 0..1000 {
                let pt = (x, y);
                let mut brightness = 0;

                for (square, command) in input {
                    if square.contains(pt) {
                        brightness = match command {
                            Command::TurnOn => brightness + 1,
                            Command::TurnOff => (brightness - 1).max(0),
                            Command::Toggle => brightness + 2,
                        }
                    }
                }

                total_brightness += brightness;
            }
        }

        total_brightness
    }
}
