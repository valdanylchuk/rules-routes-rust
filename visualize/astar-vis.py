#!/usr/bin/env python3

import json
import os
import shutil
import warnings
from pyrosm import OSM
import matplotlib.pyplot as plt
from PIL import Image
import geopy.distance

# Suppress the specific FutureWarning from pyrosm's dependencies
warnings.filterwarnings("ignore", category=FutureWarning)

def get_bbox_width_in_meters(bbox):
    """Calculate the approximate width of a bounding box in meters."""
    min_lon, min_lat, max_lon, max_lat = bbox
    center_lat = (min_lat + max_lat) / 2
    return geopy.distance.geodesic((center_lat, min_lon), (center_lat, max_lon)).m

def create_base_map(osm, bbox):
    """
    Creates a rich, styled base map figure and axes object for a given bounding box.
    Road widths are scaled based on the geographic size of the bounding box.
    """

    # Temporarily suppress UserWarnings that pyrosm issues when it can't find
    # a certain type of data (e.g., no buildings in the bounding box).
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", UserWarning)
        all_roads = osm.get_network(network_type="driving")
        walkways = osm.get_network(network_type="walking")
        water = osm.get_data_by_custom_criteria(custom_filter={"natural": ["water"], "water": True, "waterway": True})
        parks = osm.get_data_by_custom_criteria(custom_filter={"leisure": ["park"], "landuse": ["grass", "forest"]})
        buildings = osm.get_data_by_custom_criteria(custom_filter={"building": True})
        islands = osm.get_data_by_custom_criteria(custom_filter={"place": ["island", "islet"]})

    REFERENCE_BBOX_WIDTH_M = 1500
    current_bbox_width_m = get_bbox_width_in_meters(bbox)
    scale_factor = REFERENCE_BBOX_WIDTH_M / current_bbox_width_m if current_bbox_width_m > 0 else 1
    
    major_roads, streets = None, None
    if all_roads is not None:
        major_road_types = ["motorway", "primary", "secondary", "tertiary"]
        major_roads = all_roads[all_roads["highway"].isin(major_road_types)]
        street_types = ["residential", "living_street", "unclassified", "service"]
        streets = all_roads[all_roads["highway"].isin(street_types)]
        
    bg_color = "#f8f5e4"
    fig, ax = plt.subplots(figsize=(8, 8), facecolor=bg_color)
    ax.set_facecolor(bg_color)
    
    if water is not None: water.plot(ax=ax, color="#a6cee3", linewidth=0)
    if islands is not None: islands.plot(ax=ax, color=bg_color, linewidth=0)
    if parks is not None: parks.plot(ax=ax, color="#d4e8d4", linewidth=0)
    if buildings is not None: buildings.plot(ax=ax, color="#e4e1d7", linewidth=0.5, edgecolor=bg_color)
    if walkways is not None and not walkways.empty:
        walkways.plot(ax=ax, color="#cfcbc1", linewidth=scale_factor * 0.7, capstyle='round', joinstyle='round')

    road_casing_color = "#e4dcd2"
    if streets is not None and not streets.empty:
        streets.plot(ax=ax, color=road_casing_color, linewidth=scale_factor * 2.0, capstyle='round', joinstyle='round')
        streets.plot(ax=ax, color="white", linewidth=scale_factor * 1.0, capstyle='round', joinstyle='round')

    if major_roads is not None and not major_roads.empty:
        major_roads.plot(ax=ax, color=road_casing_color, linewidth=scale_factor * 3.5, capstyle='round', joinstyle='round')
        major_roads.plot(ax=ax, color="white", linewidth=scale_factor * 2.0, capstyle='round', joinstyle='round')

    left, bottom, right, top = bbox
    ax.set_xlim(left, right)
    ax.set_ylim(bottom, top)
    ax.axis("off")
    
    return fig, ax

def draw_astar_overlay(ax, start_coords, goal_coords, best_path_coords, previous_best_paths, expanded_node_coords, scores):
    """Draws the A* visualization elements on top of an existing map axes."""
    if previous_best_paths:
        for path in previous_best_paths:
            if len(path) > 1:
                lons, lats = zip(*path)
                ax.plot(lons, lats, color="grey", linewidth=1.5, alpha=0.4, zorder=3)

    if expanded_node_coords and goal_coords:
        ax.plot([expanded_node_coords[0], goal_coords[0]], [expanded_node_coords[1], goal_coords[1]],
                color="#dbb42c", linewidth=1.2, linestyle='--', alpha=0.8, zorder=4)
        
    if best_path_coords and len(best_path_coords) > 1:
        path_lons, path_lats = zip(*best_path_coords)
        ax.plot(path_lons, path_lats, color="black", linewidth=4.0, solid_capstyle='round', zorder=5)
        ax.plot(path_lons, path_lats, color="#4361ee", linewidth=2.5, solid_capstyle='round', zorder=6)

    if expanded_node_coords: ax.scatter(expanded_node_coords[0], expanded_node_coords[1], s=120, c='red', alpha=0.7, zorder=10)
    if start_coords: ax.scatter(start_coords[0], start_coords[1], s=100, c='#4361ee', edgecolor='black', zorder=11)
    if goal_coords: ax.scatter(goal_coords[0], goal_coords[1], s=250, c='#fee440', edgecolor='black', marker='*', zorder=11)

    if scores:
        score_text = f"g: {scores['g']} (path cost)\n" \
                    f"h: {scores['h']} (heuristic)\n" \
                    f"f: {scores['f']} (total)"
        ax.text(0.02, 0.98, score_text, transform=ax.transAxes, fontsize=10,
                verticalalignment='top', bbox=dict(boxstyle='round,pad=0.5', fc='white', alpha=0.8))

if __name__ == "__main__":
    log_file_path = "../path_log.json"
    print(f"Loading A* path data from {log_file_path}...")
    with open(log_file_path, 'r') as f:
        log_data = json.load(f)

    final_path_ids, all_nodes = log_data["final_path"], log_data["nodes"]

    print("Determining bounding box from all explored nodes...")
    all_node_coords = [(node_data[1], node_data[0]) for node_data in all_nodes.values()]

    if not all_node_coords:
        raise ValueError("No nodes found in the log file to determine a bounding box.")

    all_lons, all_lats = zip(*all_node_coords)
    min_lon, max_lon = min(all_lons), max(all_lons)
    min_lat, max_lat = min(all_lats), max(all_lats)

    span_lon = max_lon - min_lon
    span_lat = max_lat - min_lat
    
    if span_lon == 0: span_lon = 0.002
    if span_lat == 0: span_lat = 0.002

    view_bbox = (
        min_lon - span_lon * 0.1, min_lat - span_lat * 0.1,
        max_lon + span_lon * 0.1, max_lat + span_lat * 0.1
    )
    fetch_bbox = (
        min_lon - span_lon * 0.5, min_lat - span_lat * 0.5,
        max_lon + span_lon * 0.5, max_lat + span_lat * 0.5
    )

    final_path_coords = [(all_nodes[str(nid)][1], all_nodes[str(nid)][0]) for nid in final_path_ids]
    start_coords, goal_coords = final_path_coords[0], final_path_coords[-1]
    
    print("Initializing OSM with larger fetch box...")
    osm_data = OSM("../data/mitte.osm.pbf", bounding_box=list(fetch_bbox))

    print("Gathering and sampling frames from log...")
    all_frames_data = []
    for frame_data in log_data['frames']:
        if not frame_data.get('best_path'): continue
        all_frames_data.append({
            'best_path_coords': [(all_nodes[str(nid)][1], all_nodes[str(nid)][0]) for nid in frame_data['best_path']],
            'expanded_node_coords': (all_nodes[str(frame_data['expanded'])][1], all_nodes[str(frame_data['expanded'])][0]),
            'scores': {'g': frame_data['g'], 'h': frame_data['h'], 'f': frame_data['f']},
        })
    
    TARGET_FRAMES = 200
    if len(all_frames_data) > TARGET_FRAMES:
        indices = [int(i * (len(all_frames_data)-1) / (TARGET_FRAMES - 1)) for i in range(TARGET_FRAMES - 1)]
        sampled_frames = [all_frames_data[i] for i in sorted(list(set(indices)))]
    else:
        sampled_frames = all_frames_data
    
    print(f"Gathered {len(all_frames_data)} potential frames, sampled down to {len(sampled_frames)}.")

    frames_dir = "../data/frames"
    if os.path.exists(frames_dir): shutil.rmtree(frames_dir)
    os.makedirs(frames_dir)
    
    frame_files = []
    print(f"Generating {len(sampled_frames) + 1} PNG frames...")
    previous_paths_for_render = []
    for i, frame_info in enumerate(sampled_frames):
        frame_path = os.path.join(frames_dir, f"frame_{i:04d}.png")
        if (i+1) % 20 == 0 or i == 0 or i == len(sampled_frames) - 1:
            print(f"  - Rendering frame {i+1}/{len(sampled_frames) + 1}")
        
        fig, ax = create_base_map(osm=osm_data, bbox=view_bbox)
        frame_info['previous_best_paths'] = previous_paths_for_render
        # THIS IS THE CORRECTED LINE:
        draw_astar_overlay(ax=ax, start_coords=start_coords, goal_coords=goal_coords, **frame_info)
        
        fig.savefig(frame_path, dpi=200, bbox_inches="tight", pad_inches=0, facecolor=fig.get_facecolor())
        plt.close(fig)
        frame_files.append(frame_path)
        
        previous_paths_for_render.append(frame_info['best_path_coords'])

    print(f"  - Rendering frame {len(sampled_frames) + 1}/{len(sampled_frames) + 1} (Final Path)")
    final_frame_path = os.path.join(frames_dir, f"frame_{len(sampled_frames):04d}.png")
    fig, ax = create_base_map(osm=osm_data, bbox=view_bbox)
    draw_astar_overlay(ax=ax, start_coords=start_coords, goal_coords=goal_coords,
                    best_path_coords=final_path_coords, previous_best_paths=previous_paths_for_render,
                    expanded_node_coords=None, scores=None)
    fig.savefig(final_frame_path, dpi=200, bbox_inches="tight", pad_inches=0, facecolor=fig.get_facecolor())
    plt.close(fig)
    frame_files.append(final_frame_path)

    print(f"Combining frames into GIF...")
    images = [Image.open(f).convert('RGB') for f in frame_files]
    durations = [250] * (len(images) - 1) + [3000]
    
    gif_path = "../data/astar_animation.gif"
    if images:
        images[0].save(gif_path, save_all=True, append_images=images[1:], optimize=True, duration=durations, loop=0)
    
    print("Cleaning up temporary frame files...")
    shutil.rmtree(frames_dir)
    print(f"Done. Animation saved to {gif_path}")