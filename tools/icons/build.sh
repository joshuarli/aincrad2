#!/bin/sh
# Regenerates content/icons/palette.kdl and every shape in content/icons/shapes from the scripts here.
set -e
cd "$(dirname "$0")"
python3 mkpalette.py
for f in d_eight d_eight2 weapons3 worn waters heads c_small c_plants c_busts f_larder f_table f_kit f_home f_house2 soft parts wolf_head; do
  python3 "$f.py"
done
for f in u_*.py; do [ -e "$f" ] && python3 "$f"; done
python3 bounds.py --fix | grep -c refitted
