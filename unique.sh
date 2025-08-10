#!/bin/sh

sort data/named-nodes.txt | uniq -c | sort -n > data/unique-nodes.txt
