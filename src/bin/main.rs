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

    let num_attempts = 100; // We want to find and test 100 qualified pairs
    let max_distance = 800; // meters

    let mut best_logger: Option<JsonLogger> = None;
    let mut best_path_info: Option<(Vec<NodeId>, u32)> = None;
    let mut best_complexity_score = 0.0;
    let mut best_start_name = String::new();
    let mut best_end_name = String::new();

    let named_nodes_vec: Vec<NodeId> = graph.node_names.keys().copied().collect();
    let num_named_nodes = named_nodes_vec.len();
    
    let mut valid_attempts_count = 0;
    let mut pair_generation_index = 0;
    const MAX_PAIRS_TO_CHECK: usize = 10_000; // Safety break to prevent infinite loop

    println!("\nSearching for an interesting path (testing {} pairs under {}m)...", num_attempts, max_distance);
    let search_start_time = Instant::now();

    while valid_attempts_count < num_attempts {
        // Safety break in case we can't find enough pairs
        if pair_generation_index >= MAX_PAIRS_TO_CHECK {
            println!("\nWarning: Reached safety limit of {} pairs checked. Stopping search.", MAX_PAIRS_TO_CHECK);
            break;
        }

        let start_idx = (pair_generation_index * 13) % num_named_nodes;
        let end_idx = (pair_generation_index * 17) % num_named_nodes;
        if start_idx == end_idx {
            pair_generation_index += 1; // Increment and skip this invalid pair
            continue;
        }

        let start_node = named_nodes_vec[start_idx];
        let end_node = named_nodes_vec[end_idx];

        let start_coords = graph.coords[&start_node];
        let end_coords = graph.coords[&end_node];
        let direct_distance = haversine_distance(start_coords, end_coords);

        // Pre-filter: if the pair is not qualified, we move to the next one.
        if direct_distance > max_distance as f64 {
            pair_generation_index += 1;
            continue;
        }
        
        // If we reach here, the pair is qualified.
        // We run the expensive A* algorithm.
        valid_attempts_count += 1;

        let mut logger = JsonLogger::new();
        let result = a_star(&graph, start_node, end_node, &mut logger);

        if let Some((path, cost)) = result {
            // We already know cost is likely under max_distance, but A* path can be longer.
            if cost < max_distance && !path.is_empty() {
                let complexity = logger.frames.len() as f64 / path.len() as f64;

                if complexity > best_complexity_score {
                    best_complexity_score = complexity;
                    best_path_info = Some((path, cost));
                    best_logger = Some(logger);
                    best_start_name = graph.node_names.get(&start_node).unwrap().clone();
                    best_end_name = graph.node_names.get(&end_node).unwrap().clone();
                }
            }
        }
        
        print!("\r[{}/{}] Testing pairs... (Found candidate with complexity: {:.2})", valid_attempts_count, num_attempts, best_complexity_score);
        
        // Always advance to the next pair for the next iteration
        pair_generation_index += 1;
    }

    println!("\n\nSearch completed in {:.2?}.", search_start_time.elapsed());
    println!("   - Checked a total of {} pairs to find {} qualified candidates.", pair_generation_index, valid_attempts_count);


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
        println!("\n❌ No suitable path found in {} attempts.", valid_attempts_count);
        println!("   - Try increasing max_distance or the number of attempts.");
    }

    Ok(())
}