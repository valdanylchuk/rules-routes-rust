// src/lib.rs

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// --- CHANGED HERE ---
// Define our own application-specific ID types.
// A simple u64 is perfect for OSM IDs.
pub type NodeId = u64;
pub type WayId = u64;

// This struct now has NO dependency on osmpbfreader.
// It will compile and serialize perfectly.
#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Graph {
    // Adjacency list: node -> list of (neighbor, distance_in_meters)
    pub edges: HashMap<NodeId, Vec<(NodeId, u32)>>,

    // Node coordinates: node -> (latitude, longitude)
    pub coords: HashMap<NodeId, (f64, f64)>,

    // Optional: map ways to their names for context
    pub way_names: HashMap<WayId, String>,
}