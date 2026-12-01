use aoc::prelude::*;
use utils::prelude::*;

pub struct Day01;

impl AocSolution for Day01 {
    type Input = Vec<u32>;
    fn process_input(input: Input) -> Self::Input {
        input
            .lines()
            .with_n_positive_numbers(|[n]| n)
            .into_iter()
            .collect()
    }

    const PART1_SOLUTION: SolutionStatus = solution(392977760);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        input
            .iter()
            .counts()
            .into_iter()
            .sorted_by_key(|(_, v)| *v)
            .rev()
            .take(3)
            .map(|(k, _)| k)
            .product::<u32>()
    }

    const PART2_SOLUTION: SolutionStatus = solution(93999312);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        input
            .iter()
            .counts()
            .into_iter()
            .sorted_by_key(|(_, v)| *v)
            .take(3)
            .map(|(k, _)| k)
            .product::<u32>()
    }
}
