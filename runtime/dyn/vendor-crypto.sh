#!/bin/sh
# Regenerates runtime/dyn/crypto.c from pinned upstream sources (see its header).
set -eu
d=$(mktemp -d)
git clone -q --depth 1 --branch 4.0.2 https://github.com/LoupVaillant/Monocypher.git "$d/Monocypher"
git clone -q https://github.com/BLAKE2/BLAKE2.git "$d/BLAKE2"
git -C "$d/BLAKE2" checkout -q ed1974ea83433eba7b2d95c5dcd9ac33cb847913
[ "$(git -C "$d/Monocypher" rev-parse HEAD)" = 0d85f98c9d9b0227e42cf795cb527dff372b40a4 ]
python3 "$(dirname "$0")/vendor-crypto.py" "$d" > "$(dirname "$0")/crypto.c"
rm -rf "$d"
