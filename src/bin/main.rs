use rules_routes_rust::astar::a_star;
use rules_routes_rust::astar_logger::JsonLogger;
use rules_routes_rust::{Graph, NodeId};
use std::fs::File;
use std::io::{BufReader, Write};
use std::time::Instant;

#[allow(deprecated)]
use geo::{HaversineDistance, Point};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading pre-processed graph...");
    let file = File::open("preprocessed/mitte.bin")?;
    let mut reader = BufReader::new(file);
    let graph: Graph = bincode::serde::decode_from_std_read(&mut reader, bincode::config::standard())?;

    println!("Graph loaded with {} nodes and {} named nodes.", graph.coords.len(), graph.node_names.len());

    let named_nodes: Vec<NodeId> = graph.node_names.keys().copied().collect();
    let mut best = (0.0, None, String::new(), String::new()); // (complexity, logger, start, end)

    println!("Searching for interesting path...");
    let start_time = Instant::now();
    let max_distance = 800; // meters

    for i in 0..2000 {
        let start_node = named_nodes[(i * 13) % named_nodes.len()];
        let end_node = named_nodes[(i * 17) % named_nodes.len()];
        if start_node == end_node { continue; }

        let (lat1, lon1) = graph.coords[&start_node];
        let (lat2, lon2) = graph.coords[&end_node];
        #[allow(deprecated)]
        if Point::new(lon1, lat1).haversine_distance(&Point::new(lon2, lat2)) > max_distance as f64 { continue; }

        let mut logger = JsonLogger::new();
        if let Some((path, cost)) = a_star(&graph, start_node, end_node, &mut logger) {
            if cost < max_distance && !path.is_empty() {
                let complexity = logger.frames.len() as f64 / path.len() as f64;
                if complexity > best.0 {
                    best = (
                        complexity,
                        Some((path, cost, logger)),
                        graph.node_names[&start_node].clone(),
                        graph.node_names[&end_node].clone()
                    );
                }
            }
        }

        if i % 100 == 0 {
            print!("\r[{}] Best complexity: {:.2}", i, best.0);
            std::io::stdout().flush().unwrap();
        }
    }

    println!("\nSearch completed in {:.2?}", start_time.elapsed());

    match best.1 {
        Some((path, cost, mut logger)) => {
            println!("\n🏆 Best path: '{}' → '{}' ({} meters, {} steps, {:.2} complexity)",
                    best.2, best.3, cost, path.len(), best.0);
            logger.save_to_file(&graph, "path_log.json")?;
            println!("💾 Log saved to path_log.json");
        }
        None => println!("❌ No suitable path found"),
    }

    Ok(())
}