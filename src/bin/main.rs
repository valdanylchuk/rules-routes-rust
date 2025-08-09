// src/bin/main.rs

use rules_routes_rust::astar::a_star;
use rules_routes_rust::astar_listener::JsonLogger;
use rules_routes_rust::{Graph, NodeId};
use std::collections::HashSet;
use std::fs;
use std::fs::File;
use std::io::BufReader;
use std::time::Instant;
use serde_json;

/// Finds a node ID by its name. This is a simple "reverse lookup".
fn find_node_by_name(name_to_find: &str, graph: &Graph) -> Option<NodeId> {
    for (&id, name) in &graph.node_names {
        if name == name_to_find {
            return Some(id);
        }
    }
    None
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading pre-processed graph...");
    let file = File::open("preprocessed/mitte.bin")?;
    let mut reader = BufReader::new(file);
    let graph: Graph =
        bincode::serde::decode_from_std_read(&mut reader, bincode::config::standard())?;

    println!("Graph loaded with {} nodes and {} named nodes.", graph.coords.len(), graph.node_names.len());

    let start_name = "Karlplatz";
    let end_name = "Rosa-Luxemburg-Platz";
    let Some(start_node) = find_node_by_name(start_name, &graph) else {
        println!("Could not find start node: '{}'", start_name);
        return Ok(())
    };
    let Some(end_node) = find_node_by_name(end_name, &graph) else {
        println!("Could not find end node: '{}'", end_name);
        return Ok(())
    };

    // Let's see some of the landmarks we found!
    println!("\n--- Sample named nodes ---");
    for (_, name) in graph.node_names.iter().take(300) {
        println!("- {}", name);
    }
    println!("---------------------------------\n");

    println!("\nPlanning route from '{}' to '{}'...", start_name, end_name);

    // --- A* ALGORITHM WITH A DEDICATED LOGGER ---
    
    // 1. Create our logger instance.
    let mut logger = JsonLogger::new();

    let now = Instant::now();
    // 2. Pass the logger to the algorithm.
    let result = a_star(&graph, start_node, end_node, &mut logger);
    let duration = now.elapsed();

    if let Some((path, cost)) = result {
        println!("\n✅ Path found in {:.2?}!", duration);
        println!("   - Total distance: {:.2} km", cost as f64 / 1000.0);
        println!("   - Path has {} steps.", path.len());

        // 3. Finalize and save the log after the run.
        let log_file_path = "path_log.json";
        println!("\n💾 Writing visualization log to '{}'...", log_file_path);
        
        let mut all_nodes_in_log = HashSet::new();
        for frame in &logger.frames {
            all_nodes_in_log.insert(frame.expanded);
            if let Some(p) = frame.parent { all_nodes_in_log.insert(p); }
        }
        if let Some(p) = &logger.final_path { p.iter().for_each(|&id| { all_nodes_in_log.insert(id); }); }
        
        for node_id in all_nodes_in_log {
            if let Some(coords) = graph.coords.get(&node_id) {
                logger.nodes.insert(node_id, *coords);
            }
        }
        
        let log_json = serde_json::to_string_pretty(&logger)?;
        fs::write(log_file_path, log_json)?;
        println!("   - Log file written successfully with {} frames.", logger.frames.len());

    } else {
        println!("\n❌ No path found after {:.2?}.", duration);
    }
    // ------------------------------------

    Ok(())
}