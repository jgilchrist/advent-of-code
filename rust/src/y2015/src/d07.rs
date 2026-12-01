use aoc::prelude::*;
use utils::prelude::*;

pub struct Day07;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct Var(String);

#[derive(Debug, Clone)]
pub enum Operand {
    Var(Var),
    Literal(u16),
}

#[derive(Debug, Clone)]
pub enum Operation {
    Assign(Operand),
    Not(Operand),
    And(Operand, Operand),
    Or(Operand, Operand),
    LShift(Operand, u8),
    RShift(Operand, u8),
}

#[derive(Debug, Clone)]
pub struct Instruction(Operation, Var);

impl AocSolution for Day07 {
    type Input = Vec<Instruction>;
    fn process_input(input: Input) -> Self::Input {
        let next_var = |c: &mut inputs::Captures| -> Var { Var(c.next_string()) };

        #[expect(clippy::option_if_let_else)]
        let next_operand = |c: &mut inputs::Captures| -> Operand {
            let val = c.next_string();

            match val.parse::<u16>() {
                Ok(literal) => Operand::Literal(literal),
                Err(_) => Operand::Var(Var(val)),
            }
        };

        input.lines().with_regexes(vec![
            (
                r"(\w+) -> (\w+)",
                Box::new(move |c| Instruction(Operation::Assign(next_operand(c)), next_var(c))),
            ),
            (
                r"NOT (\w+) -> (\w+)",
                Box::new(move |c| {
                    Instruction(Operation::Not(next_operand(c)), Var(c.next_string()))
                }),
            ),
            (
                r"(\w+) AND (\w+) -> (\w+)",
                Box::new(move |c| {
                    Instruction(
                        Operation::And(next_operand(c), next_operand(c)),
                        next_var(c),
                    )
                }),
            ),
            (
                r"(\w+) OR (\w+) -> (\w+)",
                Box::new(move |c| {
                    Instruction(Operation::Or(next_operand(c), next_operand(c)), next_var(c))
                }),
            ),
            (
                r"(\w+) LSHIFT (\d+) -> (\w+)",
                Box::new(move |c| {
                    Instruction(
                        Operation::LShift(next_operand(c), c.next_u8()),
                        Var(c.next_string()),
                    )
                }),
            ),
            (
                r"(\w+) RSHIFT (\d+) -> (\w+)",
                Box::new(move |c| {
                    Instruction(
                        Operation::RShift(next_operand(c), c.next_u8()),
                        Var(c.next_string()),
                    )
                }),
            ),
        ])
    }

    const PART1_SOLUTION: SolutionStatus = solution(3176);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        run_instructions(input)[&Var("a".to_owned())]
    }

    const PART2_SOLUTION: SolutionStatus = solution(14710);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let a_state = run_instructions(input)[&Var("a".to_owned())];

        let mut instructions = input.clone();

        let var_b = Var("b".to_owned());

        // Replace anything assigning to 'b' with a literal assignment
        instructions = instructions
            .into_iter()
            .map(|i| match i {
                Instruction(_, var) if var == var_b => {
                    Instruction(Operation::Assign(Operand::Literal(a_state)), var_b.clone())
                }
                _ => i,
            })
            .collect();

        run_instructions(&instructions)[&Var("a".to_owned())]
    }
}

fn run_instructions(instructions: &[Instruction]) -> Map<Var, u16> {
    let mut vars: Map<Var, u16> = Map::new();
    let mut instructions = instructions.to_vec();

    while !instructions.is_empty() {
        instructions.retain(|i| run_instruction(i, &mut vars).is_err());
    }

    vars
}

fn run_instruction(instruction: &Instruction, vars: &mut Map<Var, u16>) -> Result<(), ()> {
    let Instruction(operation, dst) = instruction;
    *vars.entry(dst.clone()).or_insert(0) = match operation {
        Operation::Assign(src) => get(vars, src)?,
        Operation::Not(src) => !get(vars, src)?,
        Operation::And(s1, s2) => get(vars, s1)? & get(vars, s2)?,
        Operation::Or(s1, s2) => get(vars, s1)? | get(vars, s2)?,
        Operation::LShift(src, shift) => get(vars, src)? << shift,
        Operation::RShift(src, shift) => get(vars, src)? >> shift,
    };

    Ok(())
}

fn get(vars: &Map<Var, u16>, src: &Operand) -> Result<u16, ()> {
    match src {
        Operand::Var(s) => vars.get(s).ok_or(()).copied(),
        Operand::Literal(lit) => Ok(*lit),
    }
}
