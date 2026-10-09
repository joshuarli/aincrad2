#!/usr/bin/env python3
"""Remove optional daily checkpoints from completed generated experiment runs.
Initial/final/floor checkpoints, inputs, packs, histories and measured JSON remain.
Storage supports replay across missing daily checkpoints. Never use on source trees.
"""
import argparse
from pathlib import Path
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('root',type=Path)
a=p.parse_args()
removed=0
for meta in a.root.rglob('meta.json'):
    snapshots=meta.parent/'snapshots'
    if not (snapshots/'final.bin').exists() or not (snapshots/'d000.bin').exists():
        continue
    for checkpoint in snapshots.glob('d[0-9][0-9][0-9].bin'):
        if checkpoint.name=='d000.bin':
            continue
        removed+=checkpoint.stat().st_size
        checkpoint.unlink()
print(f'Removed {removed} bytes of optional daily checkpoints; replay data retained.')
