#!/bin/bash
# Scan-wrap lane: Meshroom reconstruction of the Wrenna photo set.
# Pins the A6000 by UUID (the 4070 belongs to UniRig step 4 this evening),
# niced so CPU-heavy stages stay polite under shared load.
source /home/phaedrus/.local/share/pax/trial4-meshroom-20261130/work/meshroom-env.sh
export CUDA_VISIBLE_DEVICES=GPU-5752c826-3c0c-8ce4-f73c-1900dce3521d
LANE=/home/phaedrus/.local/share/pax/scan-wrap-20261204
echo "recon start: $(date -Is)"
/usr/bin/time -v nice -n 10 meshroom_batch -i $LANE/photos -o $LANE/recon_out \
  --overrideCacheDir $LANE/recon_cache 2>&1
echo "recon rc=$?"
echo "recon end: $(date -Is)"
