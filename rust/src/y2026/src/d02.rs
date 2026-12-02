use aoc::prelude::*;
use utils::prelude::*;

pub struct Day02;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Red => Self::Violet,
            Self::Orange => Self::Red,
            Self::Yellow => Self::Orange,
            Self::Green => Self::Yellow,
            Self::Blue => Self::Green,
            Self::Violet => Self::Blue,
        }
    }

    pub fn distance_to(self, other: Self) -> usize {
        if self == other {
            return 6;
        }

        (6 + (other.idx() - self.idx())) % 6
    }
}

impl AocSolution for Day02 {
    type Input = Vec<Color>;
    fn process_input(input: Input) -> Self::Input {
        input.with_chars(|c| match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => unreachable!(),
        })
    }

    const PART1_SOLUTION: SolutionStatus = solution(3337);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let mut input = input.clone();
        input.insert(0, Color::Red);

        input
            .array_windows()
            .map(|[from, to]| {
                let dist = from.distance_to(*to);
                println!("{from:?} to {to:?} = {dist}");
                dist
            })
            .sum::<usize>()
    }

    const PART2_SOLUTION: SolutionStatus = SolutionStatus::Wip;
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let mut counts = input.iter().copied().counts();
        let mut curr = Color::Red;
        let mut dist = 0;

        while !counts.iter().all(|(_, &count)| count == 0) {
            let mut preferred_next = curr;
            loop {
                let entry = counts.entry(preferred_next).or_insert(0);

                if *entry > 0 {
                    *entry -= 1;

                    dist += curr.distance_to(preferred_next);
                    curr = preferred_next;
                    break;
                }

                preferred_next = preferred_next.prev();
            }
        }

        dist
    }
}
