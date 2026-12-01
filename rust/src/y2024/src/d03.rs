use aoc::prelude::*;

pub struct Day03;

enum Command {
    Do,
    Dont,
    Mul(u32, u32),
}

impl AocSolution for Day03 {
    type Input = Input;
    fn process_input(input: Input) -> Self::Input {
        input
    }

    const PART1_SOLUTION: SolutionStatus = solution(159892596);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        input
            .with_matches(r"mul\((\d+),(\d+)\)", |c| c.next_u32() * c.next_u32())
            .into_iter()
            .sum::<u32>()
    }

    const PART2_SOLUTION: SolutionStatus = solution(92626942);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let commands = input.with_matches(r"(do\(\)|don't\(\)|mul\((\d+),(\d+)\))", |c| {
            match c.full() {
                "do()" => Command::Do,
                "don't()" => Command::Dont,
                _ => {
                    // Skip the full match, which is at position 1
                    c.next_string();
                    Command::Mul(c.next_u32(), c.next_u32())
                }
            }
        });

        let mut sum = 0;
        let mut do_multiplies = true;

        for command in commands {
            match command {
                Command::Do => do_multiplies = true,
                Command::Dont => do_multiplies = false,
                Command::Mul(a, b) => {
                    if do_multiplies {
                        sum += a * b;
                    }
                }
            }
        }

        sum
    }
}
