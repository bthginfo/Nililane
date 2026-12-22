#!/bin/bash
# Photographs the game's own models for the pictures in assets/ui.
# usage: art/render_ui.sh [set ...]   (default: every set; takes several minutes)
set -e
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
sets=("$@")
[ ${#sets[@]} -eq 0 ] && sets=(symbole auftraggeber abenteuer haefen-0-60 haefen-60-120)
for set in "${sets[@]}"; do
  mkdir -p "$out/$set"
  NILILANE_STUDIO="$out/$set" NILILANE_STUDIO_SET="$set" \
    cargo test --locked --lib world::studio::studio -- --ignored --exact
  python3 art/finish_ui.py "$out/$set"
done
