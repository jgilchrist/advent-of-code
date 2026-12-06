use aoc::prelude::*;
use utils::geometry::d2::vecs::Vec2;
use utils::prelude::*;
use utils::search::djikstra;

pub struct Day06;

impl AocSolution for Day06 {
    type Input = Map<u32, Vec<u32>>;
    fn process_input(input: Input) -> Self::Input {
        let mut map = Map::new();

        for line in input.lines() {
            let (from, to) = line.split_once("-");
            let [from] = from.n_positive_numbers();
            let to = to.positive_numbers();

            map.entry(from).or_insert_with(Vec::new).extend(&to);
            for t in to {
                map.entry(t).or_insert_with(Vec::new).push(from);
            }
        }

        map
    }

    const PART1_SOLUTION: SolutionStatus = solution(1142);
    fn part1(input: &Self::Input) -> impl Into<Solution> {
        let corners = input
            .iter()
            .filter(|(_, to)| to.len() == 2)
            .map(|(from, _)| *from)
            .collect::<Vec<_>>();

        let mut current = Set::new();
        let mut seen: Set<u32> = Set::new();

        current.extend(corners);

        loop {
            let mut new = Set::new();

            for &s in &current {
                for n in &input[&s] {
                    if !seen.contains(n) {
                        new.insert(*n);
                    }
                }
            }

            if new.len() == 1 {
                break new.into_iter().next().unwrap();
            }

            seen.extend(&current);
            current = new;
        }
    }

    const PART2_SOLUTION: SolutionStatus = solution("35,57");
    fn part2(input: &Self::Input) -> impl Into<Solution> {
        let side = input.len().isqrt() - 1;
        let p1 = Vec2::new(47, 30);
        let p2 = Vec2::new(29, 59);
        let p3 = Vec2::new(56, 35);

        let distance_between = |x: u32, y: u32| {
            djikstra(
                &x,
                |pos| input[pos].iter().map(|p| (*p, 1)).collect(),
                |pos| *pos == y,
            )
            .expect("No path")
            .len()
                - 1
        };

        let corners = input
            .iter()
            .filter(|(_, to)| to.len() == 2)
            .map(|(from, _)| *from)
            .collect::<Vec<_>>();

        let mut known_corner_id = 0;
        let mut known_corner_pos = Vec2::new(0, 0);

        for [&c1, &c2] in corners.iter().array_combinations_with_replacement() {
            // Try and find two corners which serve as the bottom left and bottom right corners

            let c1_to_1 = distance_between(c1, 1);
            let c2_to_1 = distance_between(c2, 1);

            // We assume the corners are on the bottom edge.
            // We know the distance between the corners is `side`
            // So we can isolate the 'y' distance from c1 and c2 to 1
            let y = (c1_to_1 + c2_to_1 - side) / 2;

            // Once we've isolated y, we can calculate x back from the c1<->1 manhattan distance
            let x = c1_to_1 - y;

            let c1vec = p1 - (x, y);

            // If we guessed correctly, the reconstructed manhattan distances to our points will agree
            if c1vec.manhattan_distance_from(p1) == distance_between(c1, 1)
                && c1vec.manhattan_distance_from(p2) == distance_between(c1, 2)
                && c1vec.manhattan_distance_from(p3) == distance_between(c1, 3)
            {
                known_corner_id = c1;
                known_corner_pos = c1vec;
                break;
            }
        }

        let d1 = distance_between(1, 2026);
        let d2 = distance_between(2, 2026);
        let d3 = distance_between(3, 2026);
        let dcorner = distance_between(known_corner_id, 2026);

        let mut potential_solutions = Vec::new();
        let iside = side as i32 * 2;
        for i in -iside..iside {
            for j in -iside..iside {
                let ij = Vec2::new(i, j);
                if ij.manhattan_distance_from(p1) == d1
                    && ij.manhattan_distance_from(p2) == d2
                    && ij.manhattan_distance_from(p3) == d3
                    && ij.manhattan_distance_from(known_corner_pos) == dcorner
                {
                    potential_solutions.push(ij);
                }
            }
        }

        assert_eq!(potential_solutions.len(), 1);
        let solution = potential_solutions.into_iter().next().unwrap();

        format!("{},{}", solution.x, solution.y)
    }
}
