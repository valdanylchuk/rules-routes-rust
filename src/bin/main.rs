// src/bin/main.rs

use rules_routes_rust::astar::a_star;
use rules_routes_rust::astar_logger::JsonLogger;
use rules_routes_rust::{Graph, NodeId};
use std::fs::File;
use std::io::BufReader;
use std::time::Instant;

/// Calculates the Haversine distance in meters between two latitude/longitude points.
fn haversine_distance(p1: (f64, f64), p2: (f64, f64)) -> f64 {
    const EARTH_RADIUS_METERS: f64 = 6_371_000.0;
    let (lat1, lon1) = p1;
    let (lat2, lon2) = p2;

    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();

    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();

    let a = (dlat / 2.0).sin().powi(2)
          + lat1_rad.cos() * lat2_rad.cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_METERS * c
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading pre-processed graph...");
    let file = File::open("preprocessed/mitte.bin")?;
    let mut reader = BufReader::new(file);
    let graph: Graph =
        bincode::serde::decode_from_std_read(&mut reader, bincode::config::standard())?;

    println!("Graph loaded with {} nodes and {} named nodes.", graph.coords.len(), graph.node_names.len());

    // --- AUTOMATED SEARCH FOR AN INTERESTING PATH ---

    let num_attempts = 100;
    let max_distance = 800; // meters

    let mut best_logger: Option<JsonLogger> = None;
    let mut best_path_info: Option<(Vec<NodeId>, u32)> = None;
    let mut best_complexity_score = 0.0;
    let mut best_start_name = String::new();
    let mut best_end_name = String::new();

    let named_nodes_vec: Vec<NodeId> = graph.node_names.keys().copied().collect();
    let num_named_nodes = named_nodes_vec.len();
    
    let mut skipped_count = 0; // Counter for our optimization

    println!("\nSearching for an interesting path (under {}m with high complexity)...", max_distance);
    let search_start_time = Instant::now();

    for i in 0..num_attempts {
        let start_idx = (i * 13) % num_named_nodes;
        let mut end_idx = (i * 17) % num_named_nodes;
        if start_idx == end_idx {
            end_idx = (end_idx + 1) % num_named_nodes;
        }

        let start_node = named_nodes_vec[start_idx];
        let end_node = named_nodes_vec[end_idx];

        // --- OPTIMIZATION: Preliminary Distance Check ---
        let start_coords = graph.coords[&start_node];
        let end_coords = graph.coords[&end_node];
        let direct_distance = haversine_distance(start_coords, end_coords);

        if direct_distance > max_distance as f64 {
            // If the straight-line distance is too long, the A* path will be even longer.
            // Skip this pair entirely to save computation.
            skipped_count += 1;
            continue;
        }
        // ---------------------------------------------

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
             print!("\r[{}/{}] Searching... (skipped: {})         ", i + 1, num_attempts, skipped_count);
        }
    }

    println!("\nSearch completed in {:.2?}.", search_start_time.elapsed());
    println!("   - (Skipped {} of {} pairs due to distance pre-filter)", skipped_count, num_attempts);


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