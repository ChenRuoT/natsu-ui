#!/bin/sh
# Capture the gallery's light, dark and compact frames side by side.
# usage: shots.sh <gallery executable> <output directory> [frames, e.g. 0,5,11]
set -e
exe=$1; out=$2; frames=$3
mkdir -p "$out"
for group in light dark compact; do
    "$exe" --capture "$out" $group $frames &
done
wait
[ ! -f "$out/capture-error.txt" ] || { cat "$out/capture-error.txt"; exit 1; }
