use aoc::prelude::*;
use std::fmt::Formatter;
use utils::prelude::*;

pub struct Day05;

enum Button {
    Backspace,
    Append9,
    Append2,
    MulBy5,
    Oct,
    OnesToNines,
    ZeroesToThrees,
    MulBy9,
    DivBy2,
}

impl Button {
    const ALL: [Self; 9] = [
        Self::Backspace,
        Self::Append9,
        Self::Append2,
        Self::MulBy5,
        Self::Oct,
        Self::OnesToNines,
        Self::ZeroesToThrees,
        Self::MulBy9,
        Self::DivBy2,
    ];

    fn apply_to(&self, s: &Vec<char>) -> Option<Vec<char>> {
        let mut s = s.to_owned();

        let as_num = |cs: &[char]| {
            if cs.is_empty() {
                return 0;
            }
            cs.iter().collect::<String>().parse::<u32>().unwrap()
        };

        let push_chars = |n: u32, cs: &mut Vec<char>| {
            if n == 0 {
                return;
            }

            for c in n.to_string().chars() {
                cs.push(c);
            }
        };

        match self {
            Self::Backspace => {
                s.pop();
            }
            Self::Append9 => {
                s.push('9');
            }
            Self::Append2 => {
                s.push('2');
            }
            Self::MulBy5 => {
                let n = as_num(&s) * 5;
                s.clear();
                push_chars(n, &mut s);
            }
            Self::MulBy9 => {
                let n = as_num(&s) * 9;
                s.clear();
                push_chars(n, &mut s);
            }
            Self::DivBy2 => {
                let n = as_num(&s) / 2;
                s.clear();
                push_chars(n, &mut s);
            }
            Self::Oct => {
                if s.is_empty() {
                    return None;
                }

                let octal = format!("{:o}", as_num(&s));
                s.clear();
                for c in octal.chars() {
                    s.push(c);
                }
            }
            Self::OnesToNines => {
                for c in &mut s {
                    if *c == '1' {
                        *c = '9';
                    }
                }
            }
            Self::ZeroesToThrees => {
                if s.is_empty() {
                    s.push('0');
                }

                for c in &mut s {
                    if *c == '0' {
                        *c = '3';
                    }
                }
            }
        }

        if s.len() > 4 {
            return None;
        }

        Some(s)
    }
}

fn sum_numbers(ns: &Set<Vec<char>>) -> u32 {
    let numbers: Vec<u32> = ns
        .iter()
        .map(|s| {
            if s.is_empty() {
                return 0;
            }

            let string: String = s.iter().collect();
            string.parse::<u32>().unwrap()
        })
        .collect();

    numbers.iter().sum::<u32>()
}

impl AocSolution for Day05 {
    type Input = Input;
    fn process_input(input: Input) -> Self::Input {
        input
    }

    const PART1_SOLUTION: SolutionStatus = solution(18798);
    fn part1(_: &Self::Input) -> impl Into<Solution> {
        let mut seen = Set::new();
        seen.insert(vec![]);

        for _ in 0..3 {
            let mut new_states = Set::new();

            for state in &seen {
                for button in Button::ALL {
                    if let Some(new_state) = button.apply_to(state) {
                        new_states.insert(new_state);
                    }
                }
            }

            seen.extend(new_states);
        }

        sum_numbers(&seen)
    }

    const PART2_SOLUTION: SolutionStatus = solution(41088027);
    fn part2(_: &Self::Input) -> impl Into<Solution> {
        let mut seen = Set::new();
        seen.insert(vec![]);

        loop {
            let mut new_states = Set::new();

            for state in &seen {
                for button in Button::ALL {
                    if let Some(new_state) = button.apply_to(state)
                        && !seen.contains(&new_state)
                    {
                        new_states.insert(new_state);
                    }
                }
            }

            if new_states.is_empty() {
                break;
            }

            seen.extend(new_states);
        }

        sum_numbers(&seen)
    }
}
