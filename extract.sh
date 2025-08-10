#!/bin/sh

# brew install osmium-tool
osmium extract -b 13.369,52.512,13.413,52.527 data/big/berlin-latest.osm.pbf -o data/mitte.osm.pbf
