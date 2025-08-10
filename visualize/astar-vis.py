#!/usr/bin/env python3

from pyrosm import OSM
import matplotlib.pyplot as plt

# Load PBF
osm = OSM("../data/mitte.osm.pbf")

# Extract drivable roads
roads = osm.get_network(network_type="driving")

# Optional: water + green
water = osm.get_data_by_custom_criteria(
    custom_filter={"natural": ["water"], "water": True, "waterway": True},
    filter_type="keep"
)
parks = osm.get_data_by_custom_criteria(
    custom_filter={"leisure": ["park"], "landuse": ["grass", "forest"]},
    filter_type="keep"
)

# --- ADDED ---
# Get island polygons to draw them on top of the water layer
islands = osm.get_data_by_custom_criteria(
    custom_filter={"place": ["island", "islet"]},
    filter_type="keep"
)
# ---------------

# Plot
# Define colors for clarity
bg_color = "#f8f5e4"
park_color = "#d4e8d4"
water_color = "#a6cee3"
road_color = "white"

fig, ax = plt.subplots(figsize=(8, 8), facecolor=bg_color)

# --- MODIFIED PLOTTING ORDER ---

# 1. Plot water
if water is not None:
    water.plot(ax=ax, color=water_color, linewidth=0)

# 2. Plot islands on top of water using the background color
# This "cuts out" the islands from the water geometry
if islands is not None:
    islands.plot(ax=ax, color=bg_color, linewidth=0)

# 3. Plot parks (can be on mainland or on islands)
if parks is not None:
    parks.plot(ax=ax, color=park_color, linewidth=0)
    
# 4. Plot roads on top of all other layers
roads.plot(ax=ax, color=road_color, linewidth=0.8)
# --------------------------------

ax.axis("off")
plt.savefig("../data/mitte_map.png", dpi=300, bbox_inches="tight", pad_inches=0, facecolor=bg_color)