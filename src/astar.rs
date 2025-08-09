// src/astar.rs

// We now import the listener trait from our new sibling module.
use super::astar_listener::AStarListener;
use crate::{Graph, NodeId};
#[allow(deprecated)]
use geo::prelude::HaversineDistance;
use geo::Point;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

// This struct must remain public so the listener module can use it in trait method signatures.
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct State {
    pub cost: u32,
    pub position: NodeId,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost).then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[allow(deprecated)]
fn heuristic(graph: &Graph, node: NodeId, goal: NodeId) -> u32 {
    let (node_lat, node_lon) = graph.coords.get(&node).unwrap();
    let (goal_lat, goal_lon) = graph.coords.get(&goal).unwrap();
    let p1 = Point::new(*node_lon, *node_lat);
    let p2 = Point::new(*goal_lon, *goal_lat);
    p1.haversine_distance(&p2) as u32
}

// This helper function must be public so the listener module can call it.
pub fn reconstruct_path(came_from: &HashMap<NodeId, NodeId>, mut current: NodeId) -> Vec<NodeId> {
    let mut total_path = vec![current];
    while let Some(&previous) = came_from.get(&current) {
        current = previous;
        total_path.push(current);
    }
    total_path.reverse();
    total_path
}

/// Performs the A* search algorithm, notifying a listener of key events.
pub fn a_star<L: AStarListener>(
    graph: &Graph,
    start: NodeId,
    goal: NodeId,
    listener: &mut L,
) -> Option<(Vec<NodeId>, u32)> {
    let mut open_set = BinaryHeap::new();
    let mut came_from = HashMap::new();
    let mut g_score = HashMap::new();
    g_score.insert(start, 0);

    open_set.push(State {
        cost: heuristic(graph, start, goal),
        position: start,
    });

    while let Some(State { position: current, .. }) = open_set.pop() {
        let current_g = *g_score.get(&current).unwrap();

        listener.on_expand(
            current,
            &came_from,
            current_g,
            heuristic(graph, current, goal),
            &open_set,
        );

        if current == goal {
            let path = reconstruct_path(&came_from, current);
            listener.on_finish(&path);
            return Some((path, current_g));
        }

        if let Some(neighbors) = graph.edges.get(&current) {
            for (neighbor, travel_cost) in neighbors {
                let tentative_g_score = current_g + travel_cost;
                if tentative_g_score < g_score.get(neighbor).copied().unwrap_or(u32::MAX) {
                    came_from.insert(*neighbor, current);
                    g_score.insert(*neighbor, tentative_g_score);
                    open_set.push(State {
                        cost: tentative_g_score + heuristic(graph, *neighbor, goal),
                        position: *neighbor,
                    });
                }
            }
        }
    }

    None
}