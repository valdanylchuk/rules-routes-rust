// src/astar.rs

use crate::{Graph, NodeId};
#[allow(deprecated)]
use geo::prelude::HaversineDistance;
use geo::Point;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

// --- Structs for Logging (as recommended) ---

#[derive(Serialize)]
pub struct LogFrame {
    expanded: NodeId,
    g: u32,
    h: u32,
    f: u32,
    parent: Option<NodeId>,
    best_frontier: Option<NodeId>,
    #[serde(skip_serializing_if = "Option::is_none")] // Save space in the JSON
    best_path: Option<Vec<NodeId>>,
}

#[derive(Serialize, Default)]
pub struct FullLog {
    /// A map of all relevant Node IDs to their coordinates for easy lookup.
    pub nodes: HashMap<NodeId, (f64, f64)>,
    /// Each frame represents one expansion step of the algorithm.
    pub frames: Vec<LogFrame>,
    /// The final, optimal path found by the algorithm.
    pub final_path: Option<Vec<NodeId>>,
}

// --- A* Data Structures (unchanged) ---

#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: u32,
    position: NodeId,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost).then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[allow(deprecated)]
fn heuristic(graph: &Graph, node: NodeId, goal: NodeId) -> u32 {
    let (node_lat, node_lon) = graph.coords.get(&node).unwrap();
    let (goal_lat, goal_lon) = graph.coords.get(&goal).unwrap();
    let p1 = Point::new(*node_lon, *node_lat);
    let p2 = Point::new(*goal_lon, *goal_lat);
    p1.haversine_distance(&p2) as u32
}

/// Reconstructs the path from the `came_from` map.
/// Note: Takes a reference to `came_from` to avoid cloning inside the loop.
fn reconstruct_path(came_from: &HashMap<NodeId, NodeId>, mut current: NodeId) -> Vec<NodeId> {
    let mut total_path = vec![current];
    while let Some(&previous) = came_from.get(&current) {
        current = previous;
        total_path.push(current);
    }
    total_path.reverse();
    total_path
}

/// Performs the A* search algorithm, now with logging capabilities.
///
/// Returns a tuple containing the path, its cost, and a detailed log of the search process.
pub fn a_star(
    graph: &Graph,
    start: NodeId,
    goal: NodeId,
) -> Option<(Vec<NodeId>, u32, FullLog)> {
    let mut open_set = BinaryHeap::new();
    let mut came_from = HashMap::new();
    let mut g_score = HashMap::new();
    g_score.insert(start, 0);

    // --- Logging setup ---
    let mut log = FullLog::default();
    let mut expansion_count: u32 = 0;
    let sample_every = 1; // Log every expansion for this small demo
    let path_log_every = 5; // Log the "best path so far" every 5 frames

    open_set.push(State {
        cost: heuristic(graph, start, goal),
        position: start,
    });

    while let Some(State { cost: _, position: current }) = open_set.pop() {
        // --- This is a "Node Expansion" ---
        expansion_count += 1;
        if expansion_count % sample_every == 0 {
            let g = *g_score.get(&current).unwrap();
            let h = heuristic(graph, current, goal);

            let mut best_path = None;
            // Only reconstruct the "best path so far" periodically to save time
            if expansion_count % path_log_every == 0 {
                if let Some(frontier_state) = open_set.peek() {
                    best_path = Some(reconstruct_path(&came_from, frontier_state.position));
                }
            }

            log.frames.push(LogFrame {
                expanded: current,
                g,
                h,
                f: g.saturating_add(h),
                parent: came_from.get(&current).copied(),
                best_frontier: open_set.peek().map(|s| s.position),
                best_path,
            });
        }
        // --- End of logging for this step ---

        if current == goal {
            let path = reconstruct_path(&came_from, current);
            let total_cost = *g_score.get(&goal).unwrap();

            // --- Finalize the log ---
            log.final_path = Some(path.clone());
            // Collect all unique node IDs mentioned in the log
            let mut all_nodes_in_log = HashSet::new();
            for frame in &log.frames {
                all_nodes_in_log.insert(frame.expanded);
                if let Some(p) = frame.parent { all_nodes_in_log.insert(p); }
            }
            if let Some(p) = &log.final_path { p.iter().for_each(|&id| { all_nodes_in_log.insert(id); }); }
            // Populate the `nodes` map with coordinates for easy lookup during visualization
            for node_id in all_nodes_in_log {
                if let Some(coords) = graph.coords.get(&node_id) {
                    log.nodes.insert(node_id, *coords);
                }
            }
            
            return Some((path, total_cost, log));
        }

        if let Some(neighbors) = graph.edges.get(&current) {
            for (neighbor, travel_cost) in neighbors {
                let tentative_g_score = g_score.get(&current).unwrap() + travel_cost;
                let neighbor_g_score = g_score.get(neighbor).copied().unwrap_or(u32::MAX);

                if tentative_g_score < neighbor_g_score {
                    came_from.insert(*neighbor, current);
                    g_score.insert(*neighbor, tentative_g_score);
                    open_set.push(State {
                        cost: tentative_g_score + heuristic(graph, *neighbor, goal),
                        position: *neighbor,
                    });
                }
            }
        }
    }

    None
}