use crate::astar::{reconstruct_path, State};
use crate::{Graph, NodeId};
use serde::Serialize;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

/// Trait for listening to A* algorithm events
pub trait AStarLogger {
    fn on_expand(&mut self, _position: NodeId, _came_from: &HashMap<NodeId, NodeId>, 
                 _g_score: u32, _h_score: u32, _open_set: &BinaryHeap<State>) {}
    fn on_finish(&mut self, _path: &[NodeId]) {}
}

/// No-op logger implementation
pub struct NoOpLogger;
impl AStarLogger for NoOpLogger {}

/// JSON logger that captures A* search progress
#[derive(Serialize, Default)]
pub struct JsonLogger {
    #[serde(skip)]
    count: u32,
    
    pub nodes: HashMap<NodeId, (f64, f64)>,
    pub frames: Vec<LogFrame>,
    pub final_path: Option<Vec<NodeId>>,
}

#[derive(Serialize)]
pub struct LogFrame {
    pub expanded: NodeId,
    pub parent: Option<NodeId>,
    pub g: u32,
    pub h: u32,
    pub f: u32,
    pub best_frontier: Option<NodeId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_path: Option<Vec<NodeId>>,
}

impl JsonLogger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Save the log with node coordinates to a JSON file
    pub fn save_to_file(&mut self, graph: &Graph, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Collect all node IDs referenced in the log
        let mut all_nodes: HashSet<NodeId> = HashSet::new();
        for frame in &self.frames {
            all_nodes.insert(frame.expanded);
            all_nodes.extend(frame.parent);
            all_nodes.extend(frame.best_frontier);
            if let Some(path) = &frame.best_path {
                all_nodes.extend(path.iter().copied());
            }
        }
        if let Some(path) = &self.final_path {
            all_nodes.extend(path.iter().copied());
        }

        // Populate node coordinates
        self.nodes = all_nodes.into_iter()
            .filter_map(|id| graph.coords.get(&id).map(|&coords| (id, coords)))
            .collect();

        // Write to file
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }
}

impl AStarLogger for JsonLogger {
    fn on_expand(&mut self, position: NodeId, came_from: &HashMap<NodeId, NodeId>, 
                 g_score: u32, h_score: u32, open_set: &BinaryHeap<State>) {
        self.count += 1;
        
        // Log every 5th expansion and include path reconstruction
        let best_path = if self.count % 5 == 0 {
            open_set.peek().map(|state| reconstruct_path(came_from, state.position))
        } else {
            None
        };

        self.frames.push(LogFrame {
            expanded: position,
            parent: came_from.get(&position).copied(),
            g: g_score,
            h: h_score,
            f: g_score.saturating_add(h_score),
            best_frontier: open_set.peek().map(|s| s.position),
            best_path,
        });
    }

    fn on_finish(&mut self, path: &[NodeId]) {
        self.final_path = Some(path.to_vec());
    }
}