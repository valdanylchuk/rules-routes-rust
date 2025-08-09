// src/astar.rs

use crate::{Graph, NodeId};
#[allow(deprecated)]
use geo::prelude::HaversineDistance;
use geo::Point;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

// --- Listener Trait and Structs ---

/// Defines the events that the A* algorithm can report.
/// A "listener" can implement this trait to react to these events.
pub trait AStarListener {
    /// Called every time a node is expanded (taken from the open set).
    fn on_expand(
        &mut self,
        _position: NodeId,
        _came_from: &HashMap<NodeId, NodeId>,
        _g_score: u32,
        _h_score: u32,
        _open_set: &BinaryHeap<State>,
    ) {
    }

    /// Called once the final path is found.
    fn on_finish(&mut self, _path: &[NodeId]) {}
}

/// A listener that does nothing. Used when no logging is required.
pub struct NoOpListener;
impl AStarListener for NoOpListener {}

/// A listener that builds a detailed JSON-serializable log.
#[derive(Serialize, Default)]
pub struct JsonLogger {
    #[serde(skip)]
    expansion_count: u32,
    #[serde(skip)]
    sample_every: u32,
    #[serde(skip)]
    path_log_every: u32, // Relative to recorded frames

    pub nodes: HashMap<NodeId, (f64, f64)>,
    pub frames: Vec<LogFrame>,
    pub final_path: Option<Vec<NodeId>>,
}

#[derive(Serialize)]
pub struct LogFrame {
    // These fields are public so `main.rs` can read them to build the node coordinate map.
    pub expanded: NodeId,
    pub parent: Option<NodeId>,
    g: u32,
    h: u32,
    f: u32,
    best_frontier: Option<NodeId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    best_path: Option<Vec<NodeId>>,
}

impl JsonLogger {
    pub fn new() -> Self {
        JsonLogger {
            sample_every: 1, // Default: log every expansion
            path_log_every: 5,
            ..Default::default()
        }
    }
}

impl AStarListener for JsonLogger {
    fn on_expand(
        &mut self,
        position: NodeId,
        came_from: &HashMap<NodeId, NodeId>,
        g_score: u32,
        h_score: u32,
        open_set: &BinaryHeap<State>,
    ) {
        self.expansion_count += 1;
        if self.expansion_count % self.sample_every != 0 {
            return;
        }

        let mut best_path = None;
        if (self.expansion_count / self.sample_every) % self.path_log_every == 0 {
            if let Some(frontier_state) = open_set.peek() {
                best_path = Some(reconstruct_path(came_from, frontier_state.position));
            }
        }

        self.frames.push(LogFrame {
            expanded: position,
            g: g_score,
            h: h_score,
            f: g_score.saturating_add(h_score),
            parent: came_from.get(&position).copied(),
            best_frontier: open_set.peek().map(|s| s.position),
            best_path,
        });
    }

    fn on_finish(&mut self, path: &[NodeId]) {
        self.final_path = Some(path.to_vec());
    }
}

// --- Core A* Algorithm ---

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct State {
    pub cost: u32,
    pub position: NodeId,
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

fn reconstruct_path(came_from: &HashMap<NodeId, NodeId>, mut current: NodeId) -> Vec<NodeId> {
    let mut total_path = vec![current];
    while let Some(&previous) = came_from.get(&current) {
        current = previous;
        total_path.push(current);
    }
    total_path.reverse();
    total_path
}

/// Performs the A* search algorithm, notifying a listener of key events.
pub fn a_star<L: AStarListener>(
    graph: &Graph,
    start: NodeId,
    goal: NodeId,
    listener: &mut L,
) -> Option<(Vec<NodeId>, u32)> {
    let mut open_set = BinaryHeap::new();
    let mut came_from = HashMap::new();
    let mut g_score = HashMap::new();
    g_score.insert(start, 0);

    open_set.push(State {
        cost: heuristic(graph, start, goal),
        position: start,
    });

    while let Some(State { position: current, .. }) = open_set.pop() {
        let current_g = *g_score.get(&current).unwrap();

        // --- NOTIFY LISTENER of node expansion ---
        listener.on_expand(
            current,
            &came_from,
            current_g,
            heuristic(graph, current, goal),
            &open_set,
        );
        // --- End of notification ---

        if current == goal {
            let path = reconstruct_path(&came_from, current);
            // --- NOTIFY LISTENER of final path ---
            listener.on_finish(&path);
            return Some((path, current_g));
        }

        if let Some(neighbors) = graph.edges.get(&current) {
            for (neighbor, travel_cost) in neighbors {
                let tentative_g_score = current_g + travel_cost;
                if tentative_g_score < g_score.get(neighbor).copied().unwrap_or(u32::MAX) {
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