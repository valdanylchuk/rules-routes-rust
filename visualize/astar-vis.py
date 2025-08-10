#!/usr/bin/env python3

from pyrosm import OSM
import matplotlib.pyplot as plt

# Load PBF
osm = OSM("../data/mitte.osm.pbf")

# --- CORRECTED ROAD HIERARCHY ---
# 1. Get the entire driving network first
all_roads = osm.get_network(network_type="driving")

# 2. Filter the GeoDataFrame to create separate layers for different road types
if all_roads is not None:
    major_road_types = ["motorway", "primary", "secondary", "tertiary"]
    major_roads = all_roads[all_roads["highway"].isin(major_road_types)]

    street_types = ["residential", "living_street", "unclassified", "service"]
    streets = all_roads[all_roads["highway"].isin(street_types)]
else:
    major_roads, streets = None, None
# ---------------------------------

# Get landuse/natural features
water = osm.get_data_by_custom_criteria(
    custom_filter={"natural": ["water"], "water": True, "waterway": True}
)
parks = osm.get_data_by_custom_criteria(
    custom_filter={"leisure": ["park"], "landuse": ["grass", "forest"]}
)
islands = osm.get_data_by_custom_criteria(
    custom_filter={"place": ["island", "islet"]}
)
buildings = osm.get_data_by_custom_criteria(custom_filter={"building": True})

# Refine colors
bg_color = "#f8f5e4"
park_color = "#d4e8d4"
water_color = "#a6cee3"
building_color = "#e4e1d7"
road_casing_color = "#e4dcd2" # Softened the casing color slightly

# Plot
fig, ax = plt.subplots(figsize=(8, 8), facecolor=bg_color)
ax.set_facecolor(bg_color)

# Plot land features
if water is not None:
    water.plot(ax=ax, color=water_color, linewidth=0)
if islands is not None:
    islands.plot(ax=ax, color=bg_color, linewidth=0)
if parks is not None:
    parks.plot(ax=ax, color=park_color, linewidth=0)

# Plot buildings
if buildings is not None:
    buildings.plot(ax=ax, color=building_color, linewidth=0.5, edgecolor=bg_color)

# Plot road hierarchy with refined widths and styles
# Plot from least to most important so major roads are on top

# Streets (thinner casing)
if streets is not None and not streets.empty:
    streets.plot(ax=ax, color=road_casing_color, linewidth=1.0, capstyle='round', joinstyle='round')
    streets.plot(ax=ax, color="white", linewidth=0.5, capstyle='round', joinstyle='round')

# Major Roads (thicker casing)
if major_roads is not None and not major_roads.empty:
    major_roads.plot(ax=ax, color=road_casing_color, linewidth=1.8, capstyle='round', joinstyle='round')
    major_roads.plot(ax=ax, color="white", linewidth=1.0, capstyle='round', joinstyle='round')

ax.axis("off")

# Save to the original filename with high DPI
plt.savefig("../data/mitte_map.png", dpi=600, bbox_inches="tight", pad_inches=0, facecolor=bg_color)