use aoc::prelude::*;
use std::ops::RangeInclusive;
use utils::prelude::*;

pub struct Day08;

fn source_idx(ranges: &Map<RangeInclusive<u64>, Option<RangeInclusive<u64>>>, i: u64) -> u64 {
    let (from_range, to_range) = ranges.iter().find(|(r, _)| r.contains(&i)).unwrap();

    let Some(to_range) = to_range else {
        return i;
    };

    let index_in_from_range = from_range.start().abs_diff(i);
    let range_len = from_range.end().abs_diff(*from_range.start());
    let index_in_to_range = range_len - index_in_from_range;
    let new_idx = to_range.start() + index_in_to_range;
    source_idx(ranges, new_idx)
}

fn get_password(seed: &[char], start: u64, len: u64) -> String {
    let password_start_idx = start - 1;
    let password_end_idx = password_start_idx + len;

    let password_char_indices = (0..len).map(|i| password_start_idx + i).collect::<Vec<_>>();

    let mut ranges = Map::<RangeInclusive<u64>, Option<RangeInclusive<u64>>>::new();
    ranges.insert(0..=seed.len() as u64 - 1, None);

    {
        let mut i = 0u64;
        let mut len = 0u64;
        let mut start = seed.len() as u64;

        loop {
            let mapped_range = start..=start + len;
            let range = i..=i + len;

            i += 1;
            start += len + 1;
            len += 1;

            ranges.insert(mapped_range.clone(), Some(range));

            if mapped_range.contains(&password_end_idx) {
                break;
            }
        }
    }

    let source_indices = password_char_indices
        .iter()
        .map(|i| source_idx(&ranges, *i))
        .collect::<Vec<_>>();

    source_indices
        .iter()
        .map(|i| seed[*i as usize])
        .collect::<String>()
}

impl AocSolution for Day08 {
    type Input = (Vec<char>, u64, u64);
    fn process_input(input: Input) -> Self::Input {
        let [l1, l2, l3] = input.n_lines();
        let seed = l1.split_once(": ").1.chars();
        let [start] = l2.n_positive_numbers();
        let [len] = l3.n_positive_numbers();
        (seed, u64::from(start), u64::from(len))
    }

    const PART1_SOLUTION: SolutionStatus = solution("wdkcfnrkwdfnrjcr");
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let (seed, start, len) = input.clone();
        get_password(&seed, start, len)
    }

    const PART2_SOLUTION: SolutionStatus = solution("ffckrjcwdrnrjcwd");
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let (seed, start, len) = input.clone();
        get_password(&seed, start + 100000000000000, len)
    }
}
