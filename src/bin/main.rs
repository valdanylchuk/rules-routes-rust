// src/bin/main.rs

use rules_routes_rust::{Graph, NodeId};
use std::fs::File;
use std::io::BufReader;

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

    // Let's see some of the landmarks we found!
    println!("\n--- Sample named nodes ---");
    for (_, name) in graph.node_names.iter().take(300) {
        println!("- {}", name);
    }
    println!("---------------------------------\n");
    
    // Let's find a route between two major, named intersections/locations.
    let start_name = "Fischerinsel";
    let end_name = "Rosa-Luxemburg-Platz";

    // Since our named nodes are guaranteed to be on the graph, we can use them directly.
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
    
    // --- YOUR A* ALGORITHM GOES HERE ---
    // let path = a_star(&graph, start_node, end_node);
    // if let Some(p) = path {
    //     println!("Path found: {:?}", p);
    // } else {
    //     println!("No path found.");
    // }
    // ------------------------------------

    Ok(())
}