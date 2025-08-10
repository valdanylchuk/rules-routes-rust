#!/usr/bin/env python3

from pyrosm import OSM
import matplotlib.pyplot as plt

def create_map_plot(osm, bbox, output_path, dpi=600):
    """
    Generates and saves a styled map image for a given bounding box.

    Args:
        osm (pyrosm.OSM): An initialized pyrosm OSM object.
        bbox (tuple): A tuple defining the bounding box as (left, bottom, right, top).
        output_path (str): The path to save the output PNG image.
        dpi (int): The resolution for the output image.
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
    
    # Walkways with solid lines (as you preferred)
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

    # --- APPLY BOUNDING BOX AND SAVE ---
    left, bottom, right, top = bbox
    ax.set_xlim(left, right)
    ax.set_ylim(bottom, top)
    ax.axis("off")

    plt.savefig(output_path, dpi=dpi, bbox_inches="tight", pad_inches=0, facecolor=bg_color)
    plt.close(fig) # Close the figure to free up memory

# ===================================================================
# Main execution block
# ===================================================================
if __name__ == "__main__":
    # 1. Initialize OSM object from PBF file
    print("Loading OSM data from PBF file...")
    osm_data = OSM("../data/mitte.osm.pbf")

    # 2. Define the bounding box for the desired map area
    # Here, we'll use the entire extent of the PBF file as an example.
    # You can replace these with custom coordinates to zoom in.
    # Format: (left, bottom, right, top)
    temp_roads = osm_data.get_network(network_type="driving")
    if temp_roads is not None:
        bounds = temp_roads.total_bounds
        mitte_bbox = (bounds[0], bounds[1], bounds[2], bounds[3])
        print(f"Using bounding box for the whole area: {mitte_bbox}")
    else:
        # Provide a fallback or exit if data is empty
        print("Could not determine bounding box. Exiting.")
        exit()

    # 3. Define the output file path
    output_file = "../data/mitte_map.png"

    # 4. Call the function to generate the map
    print(f"Generating map and saving to {output_file}...")
    create_map_plot(osm=osm_data, bbox=mitte_bbox, output_path=output_file)
    print("Done.")