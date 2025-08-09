// src/lib.rs

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type NodeId = u64;
pub type WayId = u64;

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Graph {
    pub edges: HashMap<NodeId, Vec<(NodeId, u32)>>,
    pub coords: HashMap<NodeId, (f64, f64)>,
    pub way_names: HashMap<WayId, String>,

    // NEW FIELD: A map from a human-readable name to its OSM NodeId.
    pub poi: HashMap<String, NodeId>,
}