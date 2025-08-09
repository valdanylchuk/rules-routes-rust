// src/bin/main.rs

use rules_routes_rust::astar::a_star;
use rules_routes_rust::{Graph, NodeId};
use std::fs;
use std::fs::File;
use std::io::BufReader;
use std::time::Instant;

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

    println!(
        "Graph loaded with {} nodes and {} named nodes.",
        graph.coords.len(),
        graph.node_names.len()
    );

    let start_name = "Fischerinsel";
    let end_name = "Rosa-Luxemburg-Platz";

    let Some(start_node) = find_node_by_name(start_name, &graph) else {
        println!("Could not find start node: '{}'", start_name);
        return Ok(());
    };
    let Some(end_node) = find_node_by_name(end_name, &graph) else {
        println!("Could not find end node: '{}'", end_name);
        return Ok(());
    };

    println!(
        "\nPlanning route from '{}' (Node {}) to '{}' (Node {})...",
        start_name, start_node,
        end_name, end_node
    );

    // --- A* ALGORITHM WITH LOGGING ---
    let now = Instant::now();
    let result = a_star(&graph, start_node, end_node);
    let duration = now.elapsed();

    // The result now contains the log object as the third item in the tuple
    if let Some((path, cost, log)) = result {
        println!("\n✅ Path found in {:.2?}!", duration);
        println!("   - Total distance: {:.2} km", cost as f64 / 1000.0);
        println!("   - Path has {} steps.", path.len());

        // Save the log to a JSON file for visualization
        let log_file_path = "path_log.json";
        println!("\n💾 Writing visualization log to '{}'...", log_file_path);
        let log_json = serde_json::to_string_pretty(&log)?;
        fs::write(log_file_path, log_json)?;
        println!("   - Log file written successfully with {} frames.", log.frames.len());

    } else {
        println!("\n❌ No path found after {:.2?}.", duration);
    }
    // ------------------------------------

    Ok(())
}