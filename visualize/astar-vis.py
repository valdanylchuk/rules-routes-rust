#!/usr/bin/env python3

import json
import os
import shutil
import warnings
from pyrosm import OSM
import matplotlib.pyplot as plt
from PIL import Image

# Suppress the specific FutureWarning from pyrosm's dependencies
warnings.filterwarnings("ignore", category=FutureWarning)

def create_base_map(osm, bbox):
    """
    Creates a rich, styled base map figure and axes object for a given bounding box.
    This function is now dedicated to drawing the map background correctly.
    """
    # --- DATA FETCHING (for the full map extent) ---
    all_roads = osm.get_network(network_type="driving")
    walkways = osm.get_network(network_type="walking")
    water = osm.get_data_by_custom_criteria(custom_filter={"natural": ["water"], "water": True, "waterway": True})
    parks = osm.get_data_by_custom_criteria(custom_filter={"leisure": ["park"], "landuse": ["grass", "forest"]})
    buildings = osm.get_data_by_custom_criteria(custom_filter={"building": True})

    # Filter road hierarchy
    if all_roads is not None:
        major_road_types = ["motorway", "primary", "secondary", "tertiary"]
        major_roads = all_roads[all_roads["highway"].isin(major_road_types)]
        street_types = ["residential", "living_street", "unclassified", "service"]
        streets = all_roads[all_roads["highway"].isin(street_types)]
    else:
        major_roads, streets = None, None
        
    # --- STYLING AND PLOTTING ---
    bg_color = "#f8f5e4"
    fig, ax = plt.subplots(figsize=(8, 8), facecolor=bg_color)
    ax.set_facecolor(bg_color)
    
    # Plot layers from bottom to top
    if water is not None: water.plot(ax=ax, color="#a6cee3", linewidth=0)
    if parks is not None: parks.plot(ax=ax, color="#d4e8d4", linewidth=0)
    if buildings is not None: buildings.plot(ax=ax, color="#e4e1d7", linewidth=0.5, edgecolor=bg_color)
    
    if walkways is not None and not walkways.empty:
        walkways.plot(ax=ax, color="#cfcbc1", linewidth=0.5, capstyle='round', joinstyle='round')

    road_casing_color = "#e4dcd2"
    if streets is not None and not streets.empty:
        streets.plot(ax=ax, color=road_casing_color, linewidth=1.0, capstyle='round', joinstyle='round')
        streets.plot(ax=ax, color="white", linewidth=0.5, capstyle='round', joinstyle='round')

    if major_roads is not None and not major_roads.empty:
        major_roads.plot(ax=ax, color=road_casing_color, linewidth=1.8, capstyle='round', joinstyle='round')
        major_roads.plot(ax=ax, color="white", linewidth=1.0, capstyle='round', joinstyle='round')

    # Set map bounds
    left, bottom, right, top = bbox
    ax.set_xlim(left, right)
    ax.set_ylim(bottom, top)
    ax.axis("off")
    
    return fig, ax

def draw_astar_overlay(ax, start_coords, goal_coords, best_path_coords, all_explored_edges, expanded_node_coords, scores):
    """
    Draws the A* visualization elements on top of an existing map axes.
    """
    # 1. Explored Web (Faded Grey)
    if all_explored_edges:
        for (lon1, lat1), (lon2, lat2) in all_explored_edges:
            ax.plot([lon1, lon2], [lat1, lat2], color="grey", linewidth=0.8, alpha=0.6, zorder=3)

    # 2. Heuristic Line (Thin, dashed Yellow)
    if best_path_coords and goal_coords:
        last_node_coords = best_path_coords[-1]
        ax.plot(
            [last_node_coords[0], goal_coords[0]],
            [last_node_coords[1], goal_coords[1]],
            color="#dbb42c", linewidth=1.2, linestyle='--', alpha=0.8, zorder=4
        )
        
    # 3. Best Path So Far (Solid Blue)
    if best_path_coords and len(best_path_coords) > 1:
        path_lons, path_lats = zip(*best_path_coords)
        ax.plot(path_lons, path_lats, color="black", linewidth=4.0, solid_capstyle='round', zorder=5)
        ax.plot(path_lons, path_lats, color="#4361ee", linewidth=2.5, solid_capstyle='round', zorder=6)

    # 4. Markers
    if expanded_node_coords:
        ax.scatter(expanded_node_coords[0], expanded_node_coords[1], s=120, c='red', alpha=0.7, zorder=10)
    if start_coords:
        ax.scatter(start_coords[0], start_coords[1], s=100, c='#4361ee', edgecolor='black', zorder=11)
    if goal_coords:
        ax.scatter(goal_coords[0], goal_coords[1], s=250, c='#fee440', edgecolor='black', marker='*', zorder=11)

    # 5. Score Text
    if scores:
        score_text = f"g: {scores['g']} (path cost)\n" \
                     f"h: {scores['h']} (heuristic)\n" \
                     f"f: {scores['f']} (total)"
        ax.text(0.02, 0.98, score_text, transform=ax.transAxes, fontsize=10,
                verticalalignment='top', bbox=dict(boxstyle='round,pad=0.5', fc='white', alpha=0.8))

# ===================================================================
# Main execution block
# ===================================================================
if __name__ == "__main__":
    # --- 1. SETUP AND LOG DATA LOADING ---
    print("Loading OSM data from PBF file...")
    # Load the full PBF, do not filter by bounding box here.
    osm_data = OSM("../data/mitte.osm.pbf")

    log_file_path = "../path_log.json"
    print(f"Loading A* path data from {log_file_path}...")
    with open(log_file_path, 'r') as f:
        log_data = json.load(f)

    # --- 2. EXTRACT PATHS AND CALCULATE BOUNDS ---
    final_path_ids, all_nodes = log_data["final_path"], log_data["nodes"]
    final_path_coords = [(all_nodes[str(nid)][1], all_nodes[str(nid)][0]) for nid in final_path_ids]
    start_coords, goal_coords = final_path_coords[0], final_path_coords[-1]
    
    lons, lats = zip(*final_path_coords)
    lon_margin = (max(lons) - min(lons)) * 0.1
    lat_margin = (max(lats) - min(lats)) * 0.1
    path_bbox = (min(lons) - lon_margin, min(lats) - lat_margin, max(lons) + lon_margin, max(lats) + lat_margin)
    print(f"Calculated stable bounding box: {path_bbox}")
    
    # --- 3. GATHER AND SAMPLE FRAMES ---
    print("Gathering and sampling frames from log...")
    all_frames_data = []
    cumulative_edges = set()
    for frame_data in log_data['frames']:
        if not frame_data.get('best_path'): continue

        expanded_node_id = str(frame_data['expanded'])
        parent_id = str(frame_data['parent']) if frame_data['parent'] else None
        
        if parent_id and parent_id in all_nodes:
            parent_coords = (all_nodes[parent_id][1], all_nodes[parent_id][0])
            expanded_coords = (all_nodes[expanded_node_id][1], all_nodes[expanded_node_id][0])
            cumulative_edges.add(tuple(sorted((parent_coords, expanded_coords))))

        all_frames_data.append({
            'best_path_coords': [(all_nodes[str(nid)][1], all_nodes[str(nid)][0]) for nid in frame_data['best_path']],
            'expanded_node_coords': (all_nodes[expanded_node_id][1], all_nodes[expanded_node_id][0]),
            'scores': {'g': frame_data['g'], 'h': frame_data['h'], 'f': frame_data['f']},
            'all_explored_edges': cumulative_edges.copy()
        })
    
    TARGET_FRAMES = 200
    if len(all_frames_data) > TARGET_FRAMES:
        indices = [int(i * (len(all_frames_data)-1) / (TARGET_FRAMES - 1)) for i in range(TARGET_FRAMES - 1)]
        sampled_frames = [all_frames_data[i] for i in sorted(list(set(indices)))]
    else:
        sampled_frames = all_frames_data
    
    sampled_frames.append({
        'best_path_coords': final_path_coords, 'expanded_node_coords': None,
        'scores': None, 'all_explored_edges': cumulative_edges
    })
    print(f"Gathered {len(all_frames_data)} potential frames, sampled down to {len(sampled_frames)}.")

    # --- 4. GENERATE PNGs FOR SAMPLED FRAMES ---
    frames_dir = "../data/frames"
    if os.path.exists(frames_dir): shutil.rmtree(frames_dir)
    os.makedirs(frames_dir)
    
    frame_files = []
    print(f"Generating {len(sampled_frames)} PNG frames...")
    for i, frame_info in enumerate(sampled_frames):
        frame_path = os.path.join(frames_dir, f"frame_{i:04d}.png")
        if (i+1) % 20 == 0 or i == 0 or i == len(sampled_frames) - 1:
             print(f"  - Rendering frame {i+1}/{len(sampled_frames)}")
        
        # CORRECTED LOGIC: Create the full, rich base map first.
        fig, ax = create_base_map(osm=osm_data, bbox=path_bbox)
        
        # Then, draw the A* specific elements on top of it.
        draw_astar_overlay(ax=ax, start_coords=start_coords, goal_coords=goal_coords, **frame_info)
        
        fig.savefig(frame_path, dpi=200, bbox_inches="tight", pad_inches=0, facecolor=fig.get_facecolor())
        plt.close(fig)
        frame_files.append(frame_path)

    # --- 5. CREATE ANIMATED GIF ---
    gif_path = "../data/astar_animation.gif"
    print(f"Combining frames into GIF...")
    images = [Image.open(f) for f in frame_files]
    durations = [250] * (len(images) - 1) + [3000]
    
    if images:
        images[0].save(gif_path, save_all=True, append_images=images[1:], optimize=True, duration=durations, loop=0)
    
    # --- 6. CLEANUP ---
    print("Cleaning up temporary frame files...")
    shutil.rmtree(frames_dir)
    print(f"Done. Animation saved to {gif_path}")