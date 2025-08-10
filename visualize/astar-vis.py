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

def create_map_plot(osm, bbox, output_path, dpi=300, start_coords=None, goal_coords=None, best_path_coords=None):
    """
    Generates and saves a styled map image, overlaying the A* progress.

    Args:
        osm (pyrosm.OSM): An initialized pyrosm OSM object.
        bbox (tuple): A tuple defining the bounding box (left, bottom, right, top).
        output_path (str): The path to save the output PNG image.
        dpi (int): The resolution for the output image.
        start_coords (tuple, optional): (lon, lat) for the start point.
        goal_coords (tuple, optional): (lon, lat) for the goal point.
        best_path_coords (list, optional): List of (lon, lat) tuples for the current best path.
    """
    # --- DATA FETCHING ---
    # To speed up, we only fetch map data once and pass it around if needed,
    # but for simplicity here, we re-fetch per frame. This could be optimized later.
    all_roads = osm.get_network(network_type="driving")
    water = osm.get_data_by_custom_criteria(custom_filter={"natural": ["water"], "water": True, "waterway": True})
    parks = osm.get_data_by_custom_criteria(custom_filter={"leisure": ["park"], "landuse": ["grass", "forest"]})
    buildings = osm.get_data_by_custom_criteria(custom_filter={"building": True})

    # --- STYLING AND PLOTTING ---
    bg_color = "#f8f5e4"
    fig, ax = plt.subplots(figsize=(8, 8), facecolor=bg_color)
    ax.set_facecolor(bg_color)

    # Plot map layers
    if water is not None: water.plot(ax=ax, color="#a6cee3", linewidth=0)
    if parks is not None: parks.plot(ax=ax, color="#d4e8d4", linewidth=0)
    if buildings is not None: buildings.plot(ax=ax, color="#e4e1d7", linewidth=0.5, edgecolor=bg_color)
    if all_roads is not None:
        all_roads.plot(ax=ax, color="#e4dcd2", linewidth=1.2, capstyle='round', joinstyle='round')
        all_roads.plot(ax=ax, color="white", linewidth=0.7, capstyle='round', joinstyle='round')

    # --- PLOT A* PATH AND MARKERS ---
    if best_path_coords and len(best_path_coords) > 1:
        path_lons, path_lats = zip(*best_path_coords)
        ax.plot(path_lons, path_lats, color="black", linewidth=3.5, solid_capstyle='round', zorder=9)
        ax.plot(path_lons, path_lats, color="#4361ee", linewidth=2.5, solid_capstyle='round', zorder=10) # Blue path

    if start_coords:
        ax.scatter(start_coords[0], start_coords[1], s=100, c='#4361ee', edgecolor='black', zorder=11, label='Start') # Blue start
    if goal_coords:
        ax.scatter(goal_coords[0], goal_coords[1], s=250, c='#fee440', edgecolor='black', marker='*', zorder=11, label='End') # Yellow star goal

    # --- APPLY BOUNDING BOX AND SAVE ---
    left, bottom, right, top = bbox
    ax.set_xlim(left, right)
    ax.set_ylim(bottom, top)
    ax.axis("off")

    plt.savefig(output_path, dpi=dpi, bbox_inches="tight", pad_inches=0, facecolor=bg_color)
    plt.close(fig)

# ===================================================================
# Main execution block
# ===================================================================
if __name__ == "__main__":
    # --- 1. SETUP AND DATA LOADING ---
    print("Loading OSM data from PBF file...")
    osm_data = OSM("../data/mitte.osm.pbf")

    log_file_path = "../path_log.json"
    print(f"Loading A* path data from {log_file_path}...")
    try:
        with open(log_file_path, 'r') as f:
            log_data = json.load(f)
    except (FileNotFoundError, json.JSONDecodeError) as e:
        print(f"Error loading log file: {e}")
        exit()

    # --- 2. EXTRACT PATHS AND CALCULATE BOUNDS ---
    final_path_ids = log_data.get("final_path")
    all_nodes = log_data.get("nodes")

    if not final_path_ids or not all_nodes:
        print("Error: 'final_path' or 'nodes' not found in JSON log.")
        exit()

    final_path_coords = [(all_nodes[str(nid)][1], all_nodes[str(nid)][0]) for nid in final_path_ids if str(nid) in all_nodes]
    
    if len(final_path_coords) < 2:
        print("Error: Final path has fewer than two valid coordinates.")
        exit()

    start_coords = final_path_coords[0]
    goal_coords = final_path_coords[-1]
    
    lons, lats = zip(*final_path_coords)
    lon_margin = (max(lons) - min(lons)) * 0.1
    lat_margin = (max(lats) - min(lats)) * 0.1
    path_bbox = (min(lons) - lon_margin, min(lats) - lat_margin, max(lons) + lon_margin, max(lats) + lat_margin)
    print(f"Calculated stable bounding box: {path_bbox}")
    
    # --- 3. GATHER AND SAMPLE FRAMES ---
    print("Gathering all potential frames from log...")
    all_best_paths = []
    for frame_data in log_data['frames']:
        if 'best_path' in frame_data and frame_data['best_path']:
            best_path_ids = frame_data['best_path']
            path_coords = [(all_nodes[str(nid)][1], all_nodes[str(nid)][0]) for nid in best_path_ids if str(nid) in all_nodes]
            if path_coords:
                all_best_paths.append(path_coords)
    
    print(f"Found {len(all_best_paths)} potential frames.")
    
    TARGET_FRAMES = 200
    if len(all_best_paths) > TARGET_FRAMES:
        print(f"Sampling down to ~{TARGET_FRAMES} frames.")
        # We want TARGET_FRAMES total, with the last one being the *actual* final path.
        # So, we sample (TARGET_FRAMES - 1) from the intermediate paths.
        num_intermediate_to_sample = TARGET_FRAMES - 1
        total_available = len(all_best_paths)
        
        # Generate evenly spaced indices from the list of available paths.
        # Using a set handles potential duplicate indices from rounding.
        indices = sorted(list(set(
            int(i * (total_available - 1) / (num_intermediate_to_sample - 1))
            for i in range(num_intermediate_to_sample)
        )))
        
        sampled_paths = [all_best_paths[i] for i in indices]
    else:
        print("Using all available frames as there are fewer than the target.")
        sampled_paths = all_best_paths
            
    # Crucially, add the guaranteed final path *after* sampling
    sampled_paths.append(final_path_coords)

    # --- 4. GENERATE PNGs FOR SAMPLED FRAMES ---
    frames_dir = "../data/frames"
    if os.path.exists(frames_dir):
        shutil.rmtree(frames_dir)
    os.makedirs(frames_dir)
    
    frame_files = []
    print(f"Generating {len(sampled_paths)} PNG frames...")
    for i, path_coords in enumerate(sampled_paths):
        frame_path = os.path.join(frames_dir, f"frame_{i:04d}.png")
        print(f"  - Rendering frame {i+1}/{len(sampled_paths)}") 
        create_map_plot(
            osm=osm_data,
            bbox=path_bbox,
            output_path=frame_path,
            start_coords=start_coords,
            goal_coords=goal_coords,
            best_path_coords=path_coords
        )
        frame_files.append(frame_path)

    # --- 5. CREATE ANIMATED GIF ---
    gif_path = "../data/astar_animation.gif"
    print(f"Combining frames into {gif_path}...")
    
    images = [Image.open(f) for f in frame_files]
    
    # Duration: 100ms for intermediate frames, 2 seconds for the final frame
    durations = [100] * (len(images) - 1) + [2000]
    
    if images:
        images[0].save(
            gif_path,
            save_all=True,
            append_images=images[1:],
            optimize=True,
            duration=durations,
            loop=0
        )
    else:
        print("No frames were generated, skipping GIF creation.")

    # --- 6. CLEANUP ---
    print("Cleaning up temporary frame files...")
    shutil.rmtree(frames_dir)

    print("Done. Animation saved successfully!")