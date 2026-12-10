use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    fmt::Debug,
    fs::File,
    hash::Hash,
    io::{BufRead, BufReader, Lines},
    str::FromStr,
};

use num::Integer;

fn open_file(file_path: &str) -> File {
    File::open(file_path).unwrap()
}

pub struct AocBufReader {
    iter: Lines<BufReader<File>>,
}

impl AocBufReader {
    fn from_file(file_handle: File) -> AocBufReader {
        AocBufReader {
            iter: BufReader::new(file_handle).lines(),
        }
    }

    pub fn from_string(file_path: &str) -> AocBufReader {
        AocBufReader::from_file(open_file(file_path))
    }
}

impl Iterator for AocBufReader {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(result) => match result {
                Ok(line) => Some(line),
                Err(error) => panic!("{}", error),
            },
            None => None,
        }
    }
}

pub fn parse_iter<T: FromStr + Debug, U: AsRef<str>>(
    input: impl Iterator<Item = U>,
) -> impl Iterator<Item = T>
where
    <T as FromStr>::Err: Debug,
{
    input.map(|x| x.as_ref().parse::<T>().unwrap())
}

pub trait DijkstraSearchable {
    type Node;
    type Cost;

    fn neighbors(
        &self,
        previous: &Self::Node,
        previous_cost: Self::Cost,
    ) -> Vec<(Self::Node, Self::Cost)>;
}

pub fn shortest_path_length<
    N: Eq + PartialEq + Hash + Clone,
    C: Integer + Copy,
    G: DijkstraSearchable<Node = N, Cost = C>,
>(
    graph: G,
    start: N,
    ends: HashSet<N>,
) -> Option<C> {
    let mut cost_to_reach: HashMap<N, C> = HashMap::from([(start.clone(), C::zero())]);

    // BinaryHeap is max heap by default; wrapping in Reverse, it is effectively min heap by cost
    // Use a list of nodes and reference them by index in the BinaryHeap
    // so they don't have to implement Ord
    let mut nodes: Vec<N> = vec![start];
    let mut cost_and_node_idx_min_heap: BinaryHeap<Reverse<(C, usize)>> =
        BinaryHeap::from([Reverse((C::zero(), 0))]);

    while let Some(Reverse((cost, node_idx))) = cost_and_node_idx_min_heap.pop() {
        let next = nodes[node_idx].clone();

        // A cheaper route to this node was found after this entry was pushed,
        // so it has already been (or will be) processed at that lower cost.
        if cost_to_reach[&next] < cost {
            continue;
        }

        if ends.contains(&next) {
            return Some(cost);
        }

        for (neighbor, neighbor_cost) in graph.neighbors(&next, cost) {
            let is_best_cost_for_neighbor = match cost_to_reach.get(&neighbor) {
                Some(old_cost) => neighbor_cost < *old_cost,
                None => true,
            };
            if is_best_cost_for_neighbor {
                cost_to_reach.insert(neighbor.clone(), neighbor_cost);
                nodes.push(neighbor);
                cost_and_node_idx_min_heap.push(Reverse((neighbor_cost, nodes.len() - 1)));
            }
        }
    }

    None
}

/// A* search: the same as `shortest_path_length`, except the heap is
/// ordered by `cost + heuristic(node)` instead of `cost`. That steers the
/// search towards the ends, so far fewer nodes get expanded.
///
/// `heuristic(node)` is an estimate of the remaining cost from `node` to
/// the nearest end. It must never overestimate that cost (admissible), or
/// the returned length may not be the shortest. If it also never drops by
/// more than the cost of a single step (consistent), each node is expanded
/// at most once, as in `shortest_path_length`.
///
/// A heuristic that always returns zero turns this back into plain Dijkstra.
pub fn a_star_shortest_path_length<
    N: Eq + PartialEq + Hash + Clone,
    C: Integer + Copy,
    G: DijkstraSearchable<Node = N, Cost = C>,
    H: Fn(&N) -> C,
>(
    graph: G,
    start: N,
    ends: HashSet<N>,
    heuristic: H,
) -> Option<C> {
    let mut cost_to_reach: HashMap<N, C> = HashMap::from([(start.clone(), C::zero())]);

    // BinaryHeap is max heap by default; wrapping in Reverse, it is effectively min heap by cost
    // Use a list of nodes and reference them by index in the BinaryHeap
    // so they don't have to implement Ord
    let mut nodes: Vec<N> = vec![start.clone()];
    let mut heuristic_cost_min_heap: BinaryHeap<Reverse<(C, C, usize)>> =
        BinaryHeap::from([Reverse((heuristic(&start), C::zero(), 0))]);

    while let Some(Reverse((_, cost, node_idx))) = heuristic_cost_min_heap.pop() {
        let next = nodes[node_idx].clone();

        // A cheaper route to this node was found after this entry was pushed,
        // so it has already been (or will be) processed at that lower cost.
        if cost_to_reach[&next] < cost {
            continue;
        }

        if ends.contains(&next) {
            return Some(cost);
        }

        for (neighbor, neighbor_cost) in graph.neighbors(&next, cost) {
            let is_best_cost_for_neighbor = match cost_to_reach.get(&neighbor) {
                Some(old_cost) => neighbor_cost < *old_cost,
                None => true,
            };
            if is_best_cost_for_neighbor {
                cost_to_reach.insert(neighbor.clone(), neighbor_cost);
                nodes.push(neighbor.clone());
                heuristic_cost_min_heap.push(Reverse((
                    heuristic(&neighbor) + neighbor_cost,
                    neighbor_cost,
                    nodes.len() - 1,
                )));
            }
        }
    }

    None
}

/// Find the length of the shortest paths from start to any end
/// in the collection of ends. Return this shortest length as well
/// as all unique paths from start to an end (sequences of nodes)
/// that have this length
pub fn shortest_paths<
    N: Eq + PartialEq + Hash + Clone + Debug,
    C: Integer + Copy,
    G: DijkstraSearchable<Node = N, Cost = C>,
>(
    graph: G,
    start: N,
    ends: HashSet<N>,
) -> Option<(C, Vec<Vec<N>>)> {
    // the cost to reach a given node and the nodes from which you
    // can reach it with that cost
    let mut cost_to_reach: HashMap<N, (C, HashSet<N>)> =
        HashMap::from([(start.clone(), (C::zero(), HashSet::new()))]);
    let mut visited: HashSet<N> = HashSet::new();

    let mut shortest_path_length: Option<C> = None;
    loop {
        let candidate = cost_to_reach
            .iter()
            .filter(|(node, (cost, _))| {
                !visited.contains(node)
                    && (shortest_path_length.is_none() || *cost <= shortest_path_length.unwrap())
            })
            .min_by_key(|(_, (cost, _))| *cost)
            .map(|(x, (c, p))| (x.clone(), (*c, p.clone())));

        if candidate.is_none() {
            break;
        }
        let (next, (cost, _)) = candidate.unwrap();

        visited.insert(next.clone());
        for (neighbor, neighbor_cost) in graph.neighbors(&next, cost) {
            if cost_to_reach.contains_key(&neighbor) {
                let (mut best_cost, mut previous) = cost_to_reach.remove(&neighbor).unwrap();
                match neighbor_cost.cmp(&best_cost) {
                    std::cmp::Ordering::Equal => {
                        previous.insert(next.clone());
                    }
                    std::cmp::Ordering::Less => {
                        best_cost = neighbor_cost;
                        previous = HashSet::from([next.clone()]);
                    }
                    _ => (),
                }
                cost_to_reach.insert(neighbor, (best_cost, previous));
            } else {
                if ends.contains(&neighbor)
                    && (shortest_path_length.is_none()
                        || neighbor_cost <= shortest_path_length.unwrap())
                {
                    shortest_path_length = Some(neighbor_cost);
                }
                cost_to_reach.insert(neighbor, (neighbor_cost, HashSet::from([next.clone()])));
            }
        }
    }

    shortest_path_length?;

    let reverse_map = cost_to_reach
        .into_iter()
        .map(|(from, (_, to))| (from, to))
        .collect();
    let mut paths: Vec<Vec<N>> = Vec::new();
    for end in ends {
        if let Some(paths_) = backpropagate(&start, end, &reverse_map) {
            paths.extend(paths_);
        }
    }

    Some((shortest_path_length.unwrap(), paths))
}

fn backpropagate<N: Eq + PartialEq + Hash + Clone + Debug>(
    start: &N,
    end: N,
    reverse_map: &HashMap<N, HashSet<N>>,
) -> Option<Vec<Vec<N>>> {
    if start == &end {
        return Some(vec![vec![start.clone()]]);
    }

    match reverse_map.get(&end) {
        Some(previous) => {
            let mut result: Vec<Vec<N>> = Vec::new();
            for p in previous.clone() {
                if let Some(mut the_rest) = backpropagate(start, p, reverse_map) {
                    for path in the_rest.iter_mut() {
                        path.push(end.clone());
                    }
                    result.extend(the_rest);
                }
            }
            Some(result)
        }
        None => None,
    }
}

pub fn factors(n: usize) -> Vec<usize> {
    let mut result: HashSet<usize> = HashSet::new();
    let mut candidate = 1usize;
    loop {
        if candidate * candidate > n {
            break;
        }

        if n.is_multiple_of(candidate) {
            result.insert(candidate);
            result.insert(n / candidate);
        }

        candidate += 1;
    }
    let mut result_vec: Vec<usize> = result.into_iter().collect();
    result_vec.sort();
    result_vec
}

/// Return the index of the largest element in non-empty Vec<T>
/// alongside the largest element
pub fn index_of_max<T: Ord + Debug>(slice: &[T]) -> (usize, &T) {
    if slice.is_empty() {
        panic!("called index_of_max on an empty vec")
    }

    let mut max_val = &slice[0];
    let mut max_val_idx = 0usize;

    for (idx, val) in slice.iter().enumerate() {
        if val > max_val {
            max_val = val;
            max_val_idx = idx;
        }
    }
    (max_val_idx, max_val)
}

pub fn pop_set<T: Clone + Eq + Hash>(set: &mut HashSet<T>) -> Option<T> {
    match set.iter().next().cloned() {
        Some(item) => {
            set.remove(&item);
            Some(item)
        }
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ints() {
        let buffer = AocBufReader::from_string("src/data/test_parse_ints.txt");
        assert_eq!(
            parse_iter::<usize, _>(buffer).collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
    }

    #[test]
    fn test_factors() {
        assert_eq!(factors(16), vec![1, 2, 4, 8, 16])
    }

    #[test]
    fn test_index_of_max() {
        assert_eq!(index_of_max(&vec![0, 1, 3, 2]), (2, &3))
    }
}
