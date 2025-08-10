#!/usr/bin/env python3

import json
from pyrosm import OSM
import matplotlib.pyplot as plt

def create_map_plot(osm, bbox, output_path, dpi=600, path_coords=None):
    """
    Generates and saves a styled map image for a given bounding box,
    optionally overlaying a path with start and end markers.

    Args:
        osm (pyrosm.OSM): An initialized pyrosm OSM object.
        bbox (tuple): A tuple defining the bounding box as (left, bottom, right, top).
        output_path (str): The path to save the output PNG image.
        dpi (int): The resolution for the output image.
        path_coords (list, optional): A list of (lon, lat) tuples representing the path.
                                      Defaults to None.
    """
    # --- DATA FETCHING ---
    all_roads = osm.get_network(network_type="driving")
    walkways = osm.get_network(network_type="walking")
    water = osm.get_data_by_custom_criteria(custom_filter={"natural": ["water"], "water": True, "waterway": True})
    parks = osm.get_data_by_custom_criteria(custom_filter={"leisure": ["park"], "landuse": ["grass", "forest"]})
    islands = osm.get_data_by_custom_criteria(custom_filter={"place": ["island", "islet"]})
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
    park_color = "#d4e8d4"
    water_color = "#a6cee3"
    building_color = "#e4e1d7"
    road_casing_color = "#e4dcd2"
    walkway_color = "#cfcbc1"

    fig, ax = plt.subplots(figsize=(8, 8), facecolor=bg_color)
    ax.set_facecolor(bg_color)

    # Plot layers from bottom to top
    if water is not None: water.plot(ax=ax, color=water_color, linewidth=0)
    if islands is not None: islands.plot(ax=ax, color=bg_color, linewidth=0)
    if parks is not None: parks.plot(ax=ax, color=park_color, linewidth=0)
    if buildings is not None: buildings.plot(ax=ax, color=building_color, linewidth=0.5, edgecolor=bg_color)
    
    # Walkways
    if walkways is not None and not walkways.empty:
        walkways.plot(ax=ax, color=walkway_color, linewidth=0.5, capstyle='round', joinstyle='round')

    # Streets
    if streets is not None and not streets.empty:
        streets.plot(ax=ax, color=road_casing_color, linewidth=1.0, capstyle='round', joinstyle='round')
        streets.plot(ax=ax, color="white", linewidth=0.5, capstyle='round', joinstyle='round')

    # Major Roads
    if major_roads is not None and not major_roads.empty:
        major_roads.plot(ax=ax, color=road_casing_color, linewidth=1.8, capstyle='round', joinstyle='round')
        major_roads.plot(ax=ax, color="white", linewidth=1.0, capstyle='round', joinstyle='round')

    # --- PLOT FINAL PATH ---
    if path_coords is not None and len(path_coords) > 1:
        # Unzip coordinates for plotting
        path_lons, path_lats = zip(*path_coords)
        
        # Plot the path line with a subtle casing for better visibility
        ax.plot(path_lons, path_lats, color="black", linewidth=3.5, solid_capstyle='round', zorder=9)
        ax.plot(path_lons, path_lats, color="#e63946", linewidth=2.5, solid_capstyle='round', zorder=10, label='A* Path')
        
        # Plot start and end markers
        start_lon, start_lat = path_coords[0]
        end_lon, end_lat = path_coords[-1]
        
        # Start marker (Green circle)
        ax.scatter(start_lon, start_lat, s=100, c='#33a02c', edgecolor='black', zorder=11, label='Start')
        # End marker (Red star)
        ax.scatter(end_lon, end_lat, s=250, c='#e31a1c', edgecolor='black', marker='*', zorder=11, label='End')
        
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
    # 1. Initialize OSM object from PBF file
    print("Loading OSM data from PBF file...")
    osm_data = OSM("../data/mitte.osm.pbf")

    # 2. Load the A* log data from the JSON file
    log_file_path = "../path_log.json"
    print(f"Loading A* path data from {log_file_path}...")
    try:
        with open(log_file_path, 'r') as f:
            log_data = json.load(f)
    except FileNotFoundError:
        print(f"Error: Log file not found at {log_file_path}")
        exit()
    except json.JSONDecodeError:
        print(f"Error: Could not decode JSON from {log_file_path}")
        exit()

    # 3. Extract path nodes and their coordinates
    final_path_ids = log_data.get("final_path")
    all_nodes = log_data.get("nodes")

    if not final_path_ids or not all_nodes:
        print("Error: 'final_path' or 'nodes' not found in JSON log.")
        exit()

    # Convert node IDs to (lon, lat) coordinates
    # Note: JSON is [lat, lon], we need (lon, lat) for plotting
    path_coordinates = []
    for node_id in final_path_ids:
        # JSON keys are strings, so we must convert the numeric node_id
        if str(node_id) in all_nodes:
            lat, lon = all_nodes[str(node_id)]
            path_coordinates.append((lon, lat))
        else:
            print(f"Warning: Node ID {node_id} from path not found in nodes dictionary.")

    if len(path_coordinates) < 2:
        print("Error: Final path has fewer than two valid coordinates. Cannot draw a path.")
        exit()
        
    print(f"Successfully loaded a path with {len(path_coordinates)} points.")

    # 4. Define the bounding box from the final path with a margin
    lons = [c[0] for c in path_coordinates]
    lats = [c[1] for c in path_coordinates]
    
    min_lon, max_lon = min(lons), max(lons)
    min_lat, max_lat = min(lats), max(lats)
    
    # Add a 10% margin for visual context
    lon_margin = (max_lon - min_lon) * 0.1
    lat_margin = (max_lat - min_lat) * 0.1
    
    path_bbox = (
        min_lon - lon_margin,
        min_lat - lat_margin,
        max_lon + lon_margin,
        max_lat + lat_margin
    )
    print(f"Calculated bounding box for the path: {path_bbox}")
    
    # 5. Define the output file path
    output_file = "../data/mitte_final_path.png"

    # 6. Call the function to generate the map with the path overlay
    print(f"Generating map and saving to {output_file}...")
    create_map_plot(
        osm=osm_data, 
        bbox=path_bbox, 
        output_path=output_file,
        path_coords=path_coordinates
    )
    print("Done.")