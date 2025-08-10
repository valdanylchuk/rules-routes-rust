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

# Plot
fig, ax = plt.subplots(figsize=(8, 8), facecolor="#f8f5e4")
if parks is not None:
    parks.plot(ax=ax, color="#d4e8d4", linewidth=0)
if water is not None:
    water.plot(ax=ax, color="#a6cee3", linewidth=0)
roads.plot(ax=ax, color="white", linewidth=0.8)

ax.axis("off")
plt.savefig("../data/mitte_map.png", dpi=300, bbox_inches="tight", pad_inches=0, facecolor="#f8f5e4")

