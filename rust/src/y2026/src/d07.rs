use aoc::prelude::*;
use utils::geometry::d2::vecs::Vec2;
use utils::linear::gaussian_elimination;
use utils::matrix::Matrix;
use utils::prelude::*;
use z3::Solver;
use z3::ast::Real;

pub struct Day07;

#[derive(Debug)]
pub enum Instruction {
    At(Vec2),
    OffsetFrom(String, Vec2),
    Between(String, String),
}

fn find(instructions: &Vec<(String, Instruction)>, needle: &str) -> Vec2 {
    let instruction = instructions
        .iter()
        .filter(|(s, _)| s == needle)
        .map(|(_, i)| i)
        .next()
        .unwrap();

    match instruction {
        Instruction::At(v) => *v,
        Instruction::OffsetFrom(from, offset) => find(instructions, from) + *offset,
        Instruction::Between(a, b) => (find(instructions, a) + find(instructions, b)) / 2,
    }
}

#[derive(Debug)]
pub struct Consts {
    x: Real,
    y: Real,
}

impl Consts {
    pub fn new(name: &str) -> Self {
        let x = Real::fresh_const(&format!("{name}_x"));
        let y = Real::fresh_const(&format!("{name}_y"));
        Self { x, y }
    }
}

fn r(n: i32) -> Real {
    Real::from_rational(i64::from(n), 1)
}

impl AocSolution for Day07 {
    type Input = Vec<(String, Instruction)>;
    fn process_input(input: Input) -> Self::Input {
        input
            .lines()
            .with_regexes([
                ("(.*) is at (.*),(.*)", |c| {
                    (
                        c.next_string(),
                        Instruction::At(Vec2::new(c.next_i32(), c.next_i32())),
                    )
                }),
                ("(.*) is (.*),(.*) from (.*)", |c| {
                    let this = c.next_string();
                    let x = c.next_i32();
                    let y = c.next_i32();
                    let from = c.next_string();
                    let offset = Vec2::new(x, y);
                    (this, Instruction::OffsetFrom(from, offset))
                }),
                ("(.*) is between (.*) and (.*)", |c| {
                    let this = c.next_string();
                    (this, Instruction::Between(c.next_string(), c.next_string()))
                }),
            ])
            .into_iter()
            .collect()
    }

    const PART1_SOLUTION: SolutionStatus = solution("11866,13526");
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let shovel = find(input, "SHOVEL");
        format!("{},{}", shovel.x, shovel.y)
    }

    const PART2_SOLUTION: SolutionStatus = solution("14335,14975");
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let equations = input.len();

        // Get a unique index for every node
        let mut vars = Set::<String>::new();
        for (s, instruction) in input {
            match instruction {
                Instruction::At(_) => {
                    vars.insert(s.to_string());
                }
                Instruction::OffsetFrom(from, _) => {
                    vars.insert(s.to_string());
                    vars.insert(from.to_string());
                }
                Instruction::Between(a, b) => {
                    vars.insert(s.to_string());
                    vars.insert(a.to_string());
                    vars.insert(b.to_string());
                }
            }
        }

        let mut indices: Map<String, usize> =
            vars.into_iter().enumerate().map(|(a, b)| (b, a)).collect();

        // Build up the matrix
        let rows = indices.len() + 1;
        let equals_idx = indices.len();
        let mut m_x = Matrix::<f32>::default(rows, equations);
        let mut m_y = Matrix::<f32>::default(rows, equations);

        for (i, (s, instruction)) in input.iter().enumerate() {
            match instruction {
                Instruction::At(v) => {
                    let s = indices[s];

                    // s.x = v.x
                    m_x[i][s] = 1.0;
                    m_x[i][equals_idx] = v.x as f32;

                    m_y[i][s] = 1.0;
                    m_y[i][equals_idx] = v.y as f32;
                }
                Instruction::OffsetFrom(from, v) => {
                    let s = indices[s];
                    let from = indices[from];

                    // s.x - v.x = from.x
                    m_x[i][s] = 1.0;
                    m_x[i][from] = -1.0;
                    m_x[i][equals_idx] = v.x as f32;

                    m_y[i][s] = 1.0;
                    m_y[i][from] = -1.0;
                    m_y[i][equals_idx] = v.y as f32;
                }
                Instruction::Between(a, b) => {
                    let s = indices[s];
                    let a = indices[a];
                    let b = indices[b];

                    // 2 * s.x - a.x - b.x = 0.0
                    m_x[i][s] = 2.0;
                    m_x[i][a] = -1.0;
                    m_x[i][b] = -1.0;
                    m_x[i][equals_idx] = 0.0;

                    m_y[i][s] = 2.0;
                    m_y[i][a] = -1.0;
                    m_y[i][b] = -1.0;
                    m_y[i][equals_idx] = 0.0;
                }
            }
        }

        let solved_x = gaussian_elimination(m_x);
        let solved_y = gaussian_elimination(m_y);

        let x_index = (0, 0);
        let y_index = (0, 0);

        let x = solved_x[x_index];
        let y = solved_y[y_index];

        format!("{},{}", x, y)

        //
        // let solver = Solver::new();
        //
        // let mut vars = Map::<String, Consts>::new();
        // for (s, instruction) in input {
        //     match instruction {
        //         Instruction::At(_) => {
        //             vars.entry(s.clone()).or_insert_with(|| Consts::new(s));
        //         }
        //         Instruction::OffsetFrom(from, _) => {
        //             vars.entry(s.clone()).or_insert_with(|| Consts::new(s));
        //             vars.entry(from.clone())
        //                 .or_insert_with(|| Consts::new(from));
        //         }
        //         Instruction::Between(a, b) => {
        //             vars.entry(s.clone()).or_insert_with(|| Consts::new(s));
        //             vars.entry(a.clone()).or_insert_with(|| Consts::new(a));
        //             vars.entry(b.clone()).or_insert_with(|| Consts::new(b));
        //         }
        //     }
        // }
        //
        // for (s, instruction) in input {
        //     match instruction {
        //         Instruction::At(v) => {
        //             let s = &vars[s];
        //             solver.assert(s.x.eq(r(v.x)));
        //             solver.assert(s.y.eq(r(v.y)));
        //         }
        //         Instruction::OffsetFrom(from, v) => {
        //             let s = &vars[s];
        //             let from = &vars[from];
        //
        //             solver.assert((&from.x + r(v.x)).eq(&s.x));
        //             solver.assert((&from.y + r(v.y)).eq(&s.y));
        //         }
        //         Instruction::Between(a, b) => {
        //             let s = &vars[s];
        //             let a = &vars[a];
        //             let b = &vars[b];
        //
        //             solver.assert((&a.x + &b.x).eq(r(2) * &s.x));
        //             solver.assert((&a.y + &b.y).eq(r(2) * &s.y));
        //         }
        //     }
        // }
        //
        // assert_eq!(solver.check(), z3::SatResult::Sat);
        // let model = solver.get_model().unwrap();
        // let x = &vars["X"];
        // let x_x = model.eval(&x.x, false).unwrap().approx_f64();
        // let x_y = model.eval(&x.y, false).unwrap().approx_f64();
        //
        // format!("{x_x:.},{x_y:.}")
    }
}
