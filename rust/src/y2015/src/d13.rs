use aoc::prelude::*;
use utils::prelude::*;

pub struct Day13;

#[derive(Hash, PartialEq, Eq, Debug, Clone)]
pub struct Person(String);

#[derive(Hash, PartialEq, Eq, Debug, Clone)]
pub struct Pairing(Person, Person);

fn max_seating_plan_utility(people: &Set<Person>, pairings: &Map<Pairing, i32>) -> i32 {
    let number_of_people = people.len();
    let seating_plans = people.iter().permutations(number_of_people);

    seating_plans
        .map(|plan| {
            let mut wrapped_plan = plan.into_iter().cloned().collect::<Vec<_>>();
            wrapped_plan.push(wrapped_plan[0].clone());

            wrapped_plan
                .array_windows()
                .map(|[a, b]| {
                    let pairing = Pairing(a.clone(), b.clone());
                    let opposite_pairing = Pairing(b.clone(), a.clone());
                    pairings[&pairing] + pairings[&opposite_pairing]
                })
                .sum()
        })
        .max()
        .unwrap()
}

impl AocSolution for Day13 {
    type Input = (Set<Person>, Map<Pairing, i32>);
    fn process_input(input: Input) -> Self::Input {
        let lines = input.lines().with_regex(
            r"(\w+) would (\w+) (\d+) happiness units by sitting next to (\w+).",
            |c| {
                let person = Person(c.next_string());
                let action = c.next_string();
                let points = c.next_i32();
                let adjacent_person = Person(c.next_string());

                (person, action, points, adjacent_person)
            },
        );

        let mut pairings: Map<Pairing, i32> = Map::new();
        let mut people: Set<Person> = Set::new();

        for line in lines {
            let (person, action, points, adjacent_person) = line;

            let points_multiplier: i32 = match action.as_str() {
                "gain" => 1,
                "lose" => -1,
                _ => unreachable!(),
            };

            people.insert(person.clone());
            people.insert(adjacent_person.clone());
            pairings.insert(Pairing(person, adjacent_person), points * points_multiplier);
        }

        (people, pairings)
    }

    const PART1_SOLUTION: SolutionStatus = solution(733);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let (people, pairings) = input;

        max_seating_plan_utility(people, pairings)
    }

    const PART2_SOLUTION: SolutionStatus = solution(725);
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let input = input.clone();
        let (mut people, mut pairings) = input;

        let me = Person("me".to_owned());
        let pairings_with_me = people
            .iter()
            .flat_map(|p| {
                [
                    Pairing(me.clone(), p.clone()),
                    Pairing(p.clone(), me.clone()),
                ]
            })
            .collect::<Vec<_>>();

        people.insert(me);
        for p in pairings_with_me {
            pairings.insert(p, 0);
        }

        max_seating_plan_utility(&people, &pairings)
    }
}
