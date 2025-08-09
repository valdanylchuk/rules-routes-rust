// src/bin/main.rs

use rules_routes_rust::Graph;
use std::fs::File;
use std::io::BufReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading pre-processed graph...");

    let file = File::open("preprocessed/mitte.bin")?;
    let mut reader = BufReader::new(file);
    
    // This is the correct way to load the graph.
    // It will work now that the 'serde' feature is enabled in Cargo.toml.
    let graph: Graph =
        bincode::serde::decode_from_std_read(&mut reader, bincode::config::standard())?;

    println!(
        "Graph loaded successfully with {} nodes and {} ways with names.",
        graph.coords.len(),
        graph.way_names.len()
    );

    println!("Ready to start A*!");

    Ok(())
}