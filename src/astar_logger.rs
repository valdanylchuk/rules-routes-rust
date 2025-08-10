// src/astar_logger.rs

use crate::astar::{reconstruct_path, State};
use crate::{Graph, NodeId};
use serde::Serialize;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

/// Defines the events that the A* algorithm can report.
/// A "listener" can implement this trait to react to these events.
pub trait AStarLogger {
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
impl AStarLogger for NoOpListener {}

/// A listener that builds a detailed JSON-serializable log.
#[derive(Serialize, Default)]
pub struct JsonLogger {
    #[serde(skip)]
    expansion_count: u32,
    #[serde(skip)]
    sample_every: u32,
    #[serde(skip)]
    path_log_every: u32,

    pub nodes: HashMap<NodeId, (f64, f64)>,
    pub frames: Vec<LogFrame>,
    pub final_path: Option<Vec<NodeId>>,
}

#[derive(Serialize)]
pub struct LogFrame {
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
            sample_every: 1,
            path_log_every: 5,
            ..Default::default()
        }
    }

    /// Populates the node coordinate map, serializes the log, and saves it to a file.
    ///
    /// This should be called after the A* algorithm has finished. It needs the `graph`
    /// to look up the coordinates of all nodes that were part of the search.
    pub fn save_to_file(&mut self, graph: &Graph, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        // 1. Collect all unique node IDs from the log frames and final path.
        let mut all_nodes_in_log = HashSet::new();
        for frame in &self.frames {
            all_nodes_in_log.insert(frame.expanded);
            if let Some(p) = frame.parent {
                all_nodes_in_log.insert(p);
            }
            
            // --- START OF FIX ---
            // Also collect nodes from the intermediate best path and frontier node
            if let Some(path) = &frame.best_path {
                for &node_id in path {
                    all_nodes_in_log.insert(node_id);
                }
            }
            if let Some(frontier_node) = frame.best_frontier {
                all_nodes_in_log.insert(frontier_node);
            }
            // --- END OF FIX ---
        }

        if let Some(p) = &self.final_path {
            p.iter().for_each(|&id| {
                all_nodes_in_log.insert(id);
            });
        }

        // 2. Populate the `nodes` field with coordinates from the graph.
        for node_id in all_nodes_in_log {
            if let Some(coords) = graph.coords.get(&node_id) {
                self.nodes.insert(node_id, *coords);
            }
        }

        // 3. Serialize the logger and write to the file.
        let log_json = serde_json::to_string_pretty(&self)?;
        fs::write(path, log_json)?;

        Ok(())
    }
}

impl AStarLogger for JsonLogger {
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