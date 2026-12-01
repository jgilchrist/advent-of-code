use aoc::prelude::*;
use utils::prelude::*;

pub struct Day04;

#[derive(Debug, Clone)]
pub struct Board {
    numbers: Vec<Vec<u32>>,
    all_numbers: Set<u32>,
    seen: Set<u32>,
    last_seen: Option<u32>,
}

impl Board {
    fn new(numbers: Vec<Vec<u32>>) -> Self {
        let mut all_numbers = Set::new();
        for row in &numbers {
            for n in row {
                all_numbers.insert(*n);
            }
        }

        Self {
            numbers,
            all_numbers,
            seen: Set::new(),
            last_seen: None,
        }
    }

    fn mark_seen(&mut self, n: u32) {
        if !self.all_numbers.contains(&n) {
            return;
        }

        self.seen.insert(n);
        self.last_seen = Some(n);
    }

    fn is_winning(&self) -> bool {
        self.has_winning_rows() || self.has_winning_columns()
    }

    fn has_winning_rows(&self) -> bool {
        self.numbers
            .iter()
            .any(|row| row.iter().all(|num| self.seen.contains(num)))
    }

    fn has_winning_columns(&self) -> bool {
        (0..self.numbers.len())
            .any(|col| self.numbers.iter().all(|row| self.seen.contains(&row[col])))
    }

    fn score(&self) -> u32 {
        let unseen_numbers = self.all_numbers.difference(&self.seen);
        let last_seen = self.last_seen.unwrap();

        unseen_numbers.sum::<u32>() * last_seen
    }
}

impl AocSolution for Day04 {
    type Input = (Vec<u32>, Vec<Board>);
    fn process_input(input: Input) -> Self::Input {
        let (bingo_numbers, boards) = input.split_once("\n\n");
        let bingo_numbers = bingo_numbers.comma_separated().parse::<u32>();

        let boards = boards
            .split("\n\n")
            .map(|b| Board::new(b.lines().positive_numbers()));

        (bingo_numbers, boards)
    }

    const PART1_SOLUTION: SolutionStatus = solution(4662);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let numbers = input.0.clone();
        let mut boards = input.1.clone();

        for n in numbers {
            for board in &mut boards {
                board.mark_seen(n);
                if board.is_winning() {
                    return board.score();
                }
            }
        }

        unreachable!();
    }

    const PART2_SOLUTION: SolutionStatus = solution(12080);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let numbers = input.0.clone();
        let mut boards = input.1.clone();
        let mut winning_boards: Vec<Board> = vec![];

        for n in numbers {
            for board in &mut boards {
                board.mark_seen(n);

                if board.is_winning() {
                    winning_boards.push(board.clone());
                }
            }

            boards.retain(|b| !b.is_winning());
        }

        winning_boards.last().unwrap().score()
    }
}
