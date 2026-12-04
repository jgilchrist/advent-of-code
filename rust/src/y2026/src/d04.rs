use aoc::prelude::*;
use utils::prelude::*;

pub struct Day04;

fn repeated_seq_of_len(line: &[Option<char>], seq_len: usize) -> Option<String> {
    let chunks = line.chunks(seq_len).collect::<Vec<_>>();

    let mut s = String::new();
    for i in 0..seq_len {
        let required_chars = chunks
            .iter()
            .filter_map(|c| c.get(i).copied().flatten())
            .unique()
            .collect::<Vec<_>>();

        match required_chars.as_slice() {
            [] => s.push('r'),
            [c] => s.push(*c),
            _ => return None,
        }
    }

    Some(s)
}

fn shortest_repeated_seq(s: &[Option<char>]) -> String {
    for stride in 1..=s.len() {
        if let Some(seq) = repeated_seq_of_len(s, stride) {
            return seq;
        }
    }

    unreachable!();
}

impl AocSolution for Day04 {
    type Input = Vec<Vec<Option<char>>>;

    fn process_input(input: Input) -> Self::Input {
        input.lines().map(|l| {
            l.chars()
                .into_iter()
                .map(|c| if c == '?' { None } else { Some(c) })
                .collect()
        })
    }

    const PART1_SOLUTION: SolutionStatus = solution(8135);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        input
            .iter()
            .map(|l| shortest_repeated_seq(l).len())
            .sum::<usize>()
    }

    const PART2_SOLUTION: SolutionStatus = solution(1782);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let chars = input.iter().flatten().copied().collect::<Vec<_>>();
        shortest_repeated_seq(&chars).len()
    }
}
