// src/bin/main.rs

use rules_routes_rust::astar::a_star;
use rules_routes_rust::astar_logger::JsonLogger;
use rules_routes_rust::{Graph, NodeId};
use std::fs::File;
use std::io::BufReader;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading pre-processed graph...");
    let file = File::open("preprocessed/mitte.bin")?;
    let mut reader = BufReader::new(file);
    let graph: Graph =
        bincode::serde::decode_from_std_read(&mut reader, bincode::config::standard())?;

    println!("Graph loaded with {} nodes and {} named nodes.", graph.coords.len(), graph.node_names.len());

    // --- AUTOMATED SEARCH FOR AN INTERESTING PATH ---

    let num_attempts = 1000;
    let max_distance = 800; // meters

    let mut best_logger: Option<JsonLogger> = None;
    let mut best_path_info: Option<(Vec<NodeId>, u32)> = None;
    let mut best_complexity_score = 0.0;
    let mut best_start_name = String::new();
    let mut best_end_name = String::new();

    // Create a vector of named node IDs to pick from deterministically
    let named_nodes_vec: Vec<NodeId> = graph.node_names.keys().copied().collect();
    let num_named_nodes = named_nodes_vec.len();

    println!("\nSearching for an interesting path (under {}m with high complexity)...", max_distance);
    let search_start_time = Instant::now();

    for i in 0..num_attempts {
        // --- Deterministic node selection ---
        // Pick start and end nodes using prime number strides to get varied pairs.
        // The modulo operator (%) ensures the index wraps around the list.
        let start_idx = (i * 13) % num_named_nodes;
        let mut end_idx = (i * 17) % num_named_nodes;

        // Ensure start and end nodes are not the same.
        if start_idx == end_idx {
            end_idx = (end_idx + 1) % num_named_nodes;
        }
        // ------------------------------------

        let start_node = named_nodes_vec[start_idx];
        let end_node = named_nodes_vec[end_idx];

        let mut logger = JsonLogger::new();
        let result = a_star(&graph, start_node, end_node, &mut logger);

        if let Some((path, cost)) = result {
            if cost < max_distance && !path.is_empty() {
                let complexity = logger.frames.len() as f64 / path.len() as f64;

                if complexity > best_complexity_score {
                    print!("\r[{}/{}] Candidate found! Complexity: {:.2}   ", i + 1, num_attempts, complexity);
                    best_complexity_score = complexity;
                    best_path_info = Some((path, cost));
                    best_logger = Some(logger);
                    best_start_name = graph.node_names.get(&start_node).unwrap().clone();
                    best_end_name = graph.node_names.get(&end_node).unwrap().clone();
                }
            }
        }
        if (i + 1) % 10 == 0 {
             print!("\r[{}/{}] Searching...                     ", i + 1, num_attempts);
        }
    }

    println!("\nSearch completed in {:.2?}.", search_start_time.elapsed());

    // --- FINAL SAVING OF THE BEST PATH FOUND ---

    if let (Some((path, cost)), Some(mut logger)) = (best_path_info, best_logger) {
        println!("\n🏆 Best path found!");
        println!("   - From: '{}'", best_start_name);
        println!("   - To:   '{}'", best_end_name);
        println!("   - Distance: {:.0} meters", cost);
        println!("   - Steps: {}", path.len());
        println!("   - Frames: {}", logger.frames.len());
        println!("   - Complexity Score: {:.2}", best_complexity_score);

        let log_file_path = "path_log.json";
        println!("\n💾 Writing visualization log to '{}'...", log_file_path);

        logger.save_to_file(&graph, log_file_path)?;

        println!("   - Log file written successfully.");
    } else {
        println!("\n❌ No suitable path found in {} attempts.", num_attempts);
        println!("   - Try increasing the number of attempts or the max_distance.");
    }

    Ok(())
}