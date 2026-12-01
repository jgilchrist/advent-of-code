use aoc::prelude::*;
use utils::prelude::*;

pub struct Day01;

impl AocSolution for Day01 {
    type Input = Vec<u32>;
    fn process_input(input: Input) -> Self::Input {
        // TODO
        let mut calories = input
            .raw()
            .split("\n\n")
            .map(|group| inputs::separated_by::<u32>(group, "\n"))
            .map(|group| group.iter().sum())
            .collect::<Vec<_>>();

        calories.sort_unstable();
        calories.reverse();
        calories
    }

    const PART1_SOLUTION: SolutionStatus = solution(66616);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        *input.first().unwrap()
    }

    const PART2_SOLUTION: SolutionStatus = solution(199172);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        input.iter().take(3).sum::<u32>()
    }
}
