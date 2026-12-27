#!/bin/sh
# Capture the gallery's frames, a process per group, side by side.
# usage: shots.sh <gallery executable> <output directory> [frames, e.g. 0,5,11]
set -e
exe=$1; out=$2; frames=$3
mkdir -p "$out"
for group in light dark lower lower-dark compact; do
    "$exe" --capture "$out" $group $frames &
done
wait
[ ! -f "$out/capture-error.txt" ] || { grep -v "^ *at " "$out/capture-error.txt" | cut -c1-160 | head -20; exit 1; }
