use aoc::prelude::*;

pub struct Day01;

const DIGITS_REGEX: &str = r"(\d|one|two|three|four|five|six|seven|eight|nine)";

fn to_digit(s: &str) -> u32 {
    if s.len() == 1 {
        let char = s.chars().next().unwrap();
        assert!(char.is_ascii_digit());
        return char.to_digit(10).unwrap();
    }

    match s {
        "one" => 1,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        "seven" => 7,
        "eight" => 8,
        "nine" => 9,
        _ => unreachable!(),
    }
}

impl AocSolution for Day01 {
    type Input = Input;
    fn process_input(input: Input) -> Self::Input {
        input
    }

    const PART1_SOLUTION: SolutionStatus = solution(55208);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let lines = input.lines().map(|l| {
            l.chars()
                .into_iter()
                .filter_map(|c| c.to_digit(10))
                .collect::<Vec<_>>()
        });

        let relevant_digits = lines
            .iter()
            .map(|l| (l.first().unwrap(), l.last().unwrap()));

        relevant_digits
            .map(|(d1, d2)| format!("{d1}{d2}"))
            .map(|s| s.parse::<u32>().unwrap())
            .sum::<u32>()
    }

    const PART2_SOLUTION: SolutionStatus = solution(54578);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let forward_captures = input
            .lines()
            .with_regex(DIGITS_REGEX, |c| to_digit(&c.next_string()));

        let reverse_regex = DIGITS_REGEX
            .chars()
            .rev()
            .collect::<String>()
            .replace('(', "@")
            .replace(')', "(")
            .replace('@', ")")
            .replace("d\\", "\\d");

        let reversed_input = input
            .lines()
            .map(|l| l.chars().into_iter().rev().collect::<String>())
            .join("\n");

        let backward_captures =
            Input::new(&reversed_input)
                .lines()
                .with_regex(&reverse_regex, |c| {
                    let s = c.next_string().chars().rev().collect::<String>();
                    to_digit(&s)
                });

        forward_captures
            .iter()
            .zip(backward_captures)
            .map(|(d1, d2)| format!("{d1}{d2}"))
            .map(|s| s.parse::<u32>().unwrap())
            .sum::<u32>()
    }
}
