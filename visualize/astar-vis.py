#!/usr/bin/env python3

from pyrosm import OSM
import matplotlib.pyplot as plt

# Load PBF
osm = OSM("../data/mitte.osm.pbf")

# --- 1. CREATE ROAD HIERARCHY ---
# Get different road types into separate GeoDataFrames
# This allows us to plot them with different styles
major_roads_filter = {"highway": ["motorway", "primary", "secondary", "tertiary"]}
major_roads = osm.get_network(network_type="driving")

street_filter = {"highway": ["residential", "living_street", "unclassified", "service"]}
streets = osm.get_network(network_type="driving")
# --------------------------------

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

# --- 2. ADD BUILDING FOOTPRINTS FOR DETAIL ---
buildings = osm.get_data_by_custom_criteria(custom_filter={"building": True})
# ---------------------------------------------


# --- 3. REFINE COLORS & PLOT ---
bg_color = "#f8f5e4"
park_color = "#d4e8d4"
water_color = "#a6cee3"
building_color = "#e4e1d7"
road_casing_color = "#dcb" # A darker beige for outlines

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

# --- 4. PLOT ROAD HIERARCHY WITH CASINGS ---
# Plot roads from widest to narrowest.
# For each road type, plot a wider "casing" line first, then the main line on top.

# Streets (thinner)
if streets is not None:
    streets.plot(ax=ax, color=road_casing_color, linewidth=1.2)
    streets.plot(ax=ax, color="white", linewidth=0.7)

# Major Roads (thicker)
if major_roads is not None:
    major_roads.plot(ax=ax, color=road_casing_color, linewidth=2.0)
    major_roads.plot(ax=ax, color="white", linewidth=1.2)
# ---------------------------------------------

ax.axis("off")
plt.savefig("../data/mitte_map.png", dpi=300, bbox_inches="tight", pad_inches=0)