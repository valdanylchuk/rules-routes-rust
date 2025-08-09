// src/bin/importer.rs

use osmpbfreader::{OsmObj, OsmPbfReader};
use rules_routes_rust::Graph;
use std::collections::{HashSet}; // No HashMap needed here anymore
use std::fs::File;
use std::io::BufWriter;

use geo::Point;
#[allow(deprecated)]
use geo::prelude::HaversineDistance;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "data/mitte.osm.pbf";

    // --- Pass 1: Discover nodes that are part of a highway. This is our filter. ---
    println!("Pass 1: Discovering nodes on highways...");
    let mut required_nodes = HashSet::<u64>::new();
    let mut highways = Vec::new();
    let mut pbf = OsmPbfReader::new(File::open(path)?);
    for obj in pbf.iter().filter_map(Result::ok) {
        if let OsmObj::Way(way) = obj {
            if way.tags.contains_key("highway") {
                for node in &way.nodes {
                    required_nodes.insert(node.0 as u64);
                }
                highways.push(way);
            }
        }
    }
    println!("Discovered {} highways using {} unique nodes.", highways.len(), required_nodes.len());

    // --- Pass 2: Build the graph using ONLY the required nodes ---
    println!("Pass 2: Building graph...");
    let mut graph = Graph::default();
    let mut pbf = OsmPbfReader::new(File::open(path)?);
    for obj in pbf.iter().filter_map(Result::ok) {
        if let OsmObj::Node(node) = obj {
            let node_id = node.id.0 as u64;
            // THE CRUCIAL FILTER: Only process nodes that are on a highway.
            if required_nodes.contains(&node_id) {
                graph.coords.insert(node_id, (node.lat(), node.lon()));
                if let Some(name) = node.tags.get("name") {
                    graph.node_names.insert(node_id, name.to_string());
                }
            }
        }
    }
    println!("Extracted coordinates for {} nodes.", graph.coords.len());
    println!("Found {} named nodes on the road network.", graph.node_names.len());

    // Build edges (this logic is unchanged and correct)
    for way in &highways {
        if let Some(name) = way.tags.get("name") {
            graph.way_names.insert(way.id.0 as u64, name.to_string());
        }
        for pair in way.nodes.windows(2) {
            let n1 = pair[0].0 as u64;
            let n2 = pair[1].0 as u64;
            if let (Some(c1), Some(c2)) = (graph.coords.get(&n1), graph.coords.get(&n2)) {
                let p1 = Point::new(c1.1, c1.0);
                let p2 = Point::new(c2.1, c2.0);
                #[allow(deprecated)]
                let dist = p1.haversine_distance(&p2) as u32;
                graph.edges.entry(n1).or_default().push((n2, dist));
                graph.edges.entry(n2).or_default().push((n1, dist));
            }
        }
    }

    // Save the graph (unchanged)
    println!("Saving graph to preprocessed/mitte.bin");
    let file = File::create("preprocessed/mitte.bin")?;
    let mut writer = BufWriter::new(file);
    bincode::serde::encode_into_std_write(&graph, &mut writer, bincode::config::standard())?;

    println!("Done!");
    Ok(())
}