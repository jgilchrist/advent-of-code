use super::backtrace::backtrace_from_goal;
use crate::hash::{Map, MapBuilder};
use crate::heap::MinHeap;

pub fn astar<TState>(
    initial_state: &TState,
    generate_successors_fn: impl Fn(&TState) -> Vec<(TState, u64)>,
    heuristic_fn: impl Fn(&TState) -> u64,
) -> Option<Vec<TState>>
where
    TState: Clone + std::fmt::Debug + Eq + std::hash::Hash,
{
    let mut best_distance: Map<TState, u64> = Map::from_array([(initial_state.clone(), 0)]);
    let mut previous: Map<TState, TState> = Map::new();

    let mut to_process: MinHeap<u64, TState> = MinHeap::new();
    to_process.push(0, initial_state.clone());

    while let Some((_, node)) = to_process.pop() {
        if heuristic_fn(&node) == 0 {
            return Some(backtrace_from_goal(&previous, &node));
        }

        for (neighbor, cost) in generate_successors_fn(&node) {
            let cost_to_neighbor_on_this_path = best_distance[&node] + cost;
            if cost_to_neighbor_on_this_path < *best_distance.get(&neighbor).unwrap_or(&u64::MAX) {
                best_distance.insert(neighbor.clone(), cost_to_neighbor_on_this_path);
                previous.insert(neighbor.clone(), node.clone());
                to_process.push(
                    cost_to_neighbor_on_this_path + heuristic_fn(&neighbor),
                    neighbor.clone(),
                );
            }
        }
    }

    None
}
