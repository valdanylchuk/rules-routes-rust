// src/bin/main.rs

use rules_routes_rust::{Graph, NodeId};
use std::fs::File;
use std::io::BufReader;
use geo::{Point, HaversineDistance};

/// Finds the node in the road network that is closest to a given target coordinate.
fn find_closest_routable_node(target_coords: (f64, f64), graph: &Graph) -> Option<NodeId> {
    let target_point = Point::new(target_coords.1, target_coords.0); // (lon, lat)
    
    let mut closest_node = None;
    let mut min_dist = f64::MAX;

    // We only search through nodes that are part of an edge (i.e., on the road network).
    for &node_id in graph.edges.keys() {
        if let Some(node_coords) = graph.coords.get(&node_id) {
            let node_point = Point::new(node_coords.1, node_coords.0);
            #[allow(deprecated)]
            let dist = target_point.haversine_distance(&node_point);
            
            if dist < min_dist {
                min_dist = dist;
                closest_node = Some(node_id);
            }
        }
    }
    
    closest_node
}


fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading pre-processed graph...");
    let file = File::open("preprocessed/mitte.bin")?;
    let mut reader = BufReader::new(file);
    let graph: Graph =
        bincode::serde::decode_from_std_read(&mut reader, bincode::config::standard())?;

    println!(
        "Graph loaded successfully with {} nodes and {} POIs.",
        graph.coords.len(),
        graph.poi.len()
    );

    // Let's see some of the landmarks we found!
    println!("\n--- Sample Points of Interest ---");
    for (name, _) in graph.poi.iter().take(10) {
        println!("- {}", name);
    }
    println!("---------------------------------\n");

    // --- Let's find a route! ---
    let start_poi_name = "Brandenburger Tor";
    let end_poi_name = "Museumsinsel";

    // 1. Find the NodeId for our named POIs.
    let Some(&start_poi_id) = graph.poi.get(start_poi_name) else {
        println!("Could not find POI: {}", start_poi_name);
        return Ok(());
    };
    let Some(&end_poi_id) = graph.poi.get(end_poi_name) else {
        println!("Could not find POI: {}", end_poi_name);
        return Ok(());
    };

    // 2. Get the coordinates of our POIs.
    let start_coords = *graph.coords.get(&start_poi_id).unwrap();
    let end_coords = *graph.coords.get(&end_poi_id).unwrap();

    // 3. Find the closest *routable* node on the street network for our start and end points.
    let Some(start_node) = find_closest_routable_node(start_coords, &graph) else {
        println!("Could not find a routable node near {}", start_poi_name);
        return Ok(());
    };
    let Some(end_node) = find_closest_routable_node(end_coords, &graph) else {
        println!("Could not find a routable node near {}", end_poi_name);
        return Ok(());
    };

    println!(
        "Planning route from '{}' (closest routable node: {}) to '{}' (closest routable node: {})...",
        start_poi_name, start_node,
        end_poi_name, end_node
    );
    
    // --- YOUR A* ALGORITHM GOES HERE ---
    // let path = a_star(&graph, start_node, end_node);
    // println!("Path: {:?}", path);
    // ------------------------------------

    Ok(())
}