// src/bin/importer.rs

use osmpbfreader::{OsmObj, OsmPbfReader};
use rules_routes_rust::Graph;
use std::collections::HashSet;
use std::fs::File;
use std::io::BufWriter;

use geo::Point;
#[allow(deprecated)]
use geo::prelude::HaversineDistance;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "data/mitte.osm.pbf";
    let mut pbf = OsmPbfReader::new(File::open(path)?);

    // --- Pass 1: Discover required nodes and ways (This part is unchanged) ---
    println!("Pass 1: Discovering nodes on highways...");
    // ... (the entire Pass 1 loop remains the same)
    let mut required_nodes = HashSet::<u64>::new();
    let mut highways = Vec::new();

    for obj in pbf.iter().filter_map(Result::ok) {
        if let OsmObj::Way(way) = obj {
            if way.tags.contains_key("highway") {
                for node_id in &way.nodes {
                    required_nodes.insert(node_id.0 as u64);
                }
                highways.push(way);
            }
        }
    }
    println!(
        "Discovered {} highways using {} unique nodes.",
        highways.len(),
        required_nodes.len()
    );

    // --- Pass 2: Extract node coordinates and build the graph ---
    println!("Pass 2: Extracting coordinates and building graph...");
    let mut pbf = OsmPbfReader::new(File::open(path)?);
    let mut graph = Graph::default();

    for obj in pbf.iter().filter_map(Result::ok) {
        if let OsmObj::Node(node) = obj {
            let node_id = node.id.0 as u64;
            
            // --- MODIFIED LOGIC HERE ---
            let is_poi = node.tags.contains_key("name");
            
            // Store coordinates if the node is part of a highway OR if it's a named POI.
            // We need POI coordinates to find the nearest road.
            if required_nodes.contains(&node_id) || is_poi {
                graph.coords.insert(node_id, (node.lat(), node.lon()));
            }

            // If it's a named POI, add it to our poi map.
            if let Some(name) = node.tags.get("name") {
                // For this demo, we'll just keep the first one we see if names are duplicated.
                graph.poi.entry(name.to_string()).or_insert(node_id);
            }
        }
    }
    println!("Extracted coordinates for {} nodes.", graph.coords.len());

    for way in highways {
        if let Some(name) = way.tags.get("name") {
            graph.way_names.insert(way.id.0 as u64, name.to_string());
        }

        for pair in way.nodes.windows(2) {
            let n1_id = pair[0].0 as u64;
            let n2_id = pair[1].0 as u64;

            if let (Some(p1_coords), Some(p2_coords)) = (graph.coords.get(&n1_id), graph.coords.get(&n2_id)) {
                let p1 = Point::new(p1_coords.1, p1_coords.0);
                let p2 = Point::new(p2_coords.1, p2_coords.0);
                
                #[allow(deprecated)]
                let distance = p1.haversine_distance(&p2) as u32;

                graph.edges.entry(n1_id).or_default().push((n2_id, distance));
                graph.edges.entry(n2_id).or_default().push((n1_id, distance));
            }
        }
    }
    
    // --- Save the final graph ---
    println!(
        "Graph built with {} nodes and {} edges.",
        graph.coords.len(),
        graph.edges.len()
    );
    println!("Saving graph to preprocessed/mitte.bin");
    let file = File::create("preprocessed/mitte.bin")?;
    let mut writer = BufWriter::new(file);

    bincode::serde::encode_into_std_write(&graph, &mut writer, bincode::config::standard())?;

    println!("Done!");
    Ok(())
}