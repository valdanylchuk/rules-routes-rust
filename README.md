I created this repo for some casual experiments on the topic of maps, OpenStreetMaps data, routing, and related graph algorithms.

For now, the only working part is an A* demo. Unlike basic tutorial examples, this one uses real-world street maps data. It consists of two parts:
1. Rust code for map data ingestion and the actual route finding algorithm. It logs the progress in a JSON file.
2. Python code for visualization. It pulls the logs produced by the Rust binary, and builds an animated demo GIF file based on that.

Sample demo files:

1. Berlin Mitte, near Charite clinic:

![Astar Animation](data/good-examples/Charite-1/astar_animation.gif)

2. Berlin Mitte, near Hackescher Markt:

![Astar Animation](data/good-examples/HackescherMarkt/astar_animation.gif)
