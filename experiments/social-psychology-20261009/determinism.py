#!/usr/bin/env python3
"""Repeat the repository's five default native worlds and battle digest seed sets."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--worldlab', type=Path, required=True)
p.add_argument('--battlelab', type=Path, required=True)
p.add_argument('--root', type=Path, required=True)
p.add_argument('--workers', type=int, default=4)
p.add_argument('--output', type=Path, default=Path(__file__).resolve().parent / 'determinism.json')
a = p.parse_args()
seeds = [1, 2, 3, 42, 1337]
env = dict(os.environ, A2_WORKERS='1')

def repeat(seed):
    result = {'seed': seed}
    for label, binary, argv in [('world', a.worldlab, ['run', '--seed', str(seed), '--content', 'content']), ('battle', a.battlelab, ['digests', '--seed', str(seed)])]:
        cmd = [str(binary.resolve()), *argv]
        pair = [subprocess.check_output(cmd, cwd=a.root, env=env, text=True).strip() for _ in range(2)]
        if pair[0] != pair[1]:
            raise RuntimeError(f'{label} seed {seed}: process hashes differ')
        result[label] = {'argv': cmd, 'identical_process_outputs': True, 'output': pair[0]}
    print(f'seed {seed}: native world and battle digests reproduced', flush=True)
    return result

with ThreadPoolExecutor(max_workers=a.workers) as pool:
    rows = list(pool.map(repeat, seeds))
result = {'world_binary_sha256': hashlib.sha256(a.worldlab.read_bytes()).hexdigest(), 'battle_binary_sha256': hashlib.sha256(a.battlelab.read_bytes()).hexdigest(), 'world_options': 'repository defaults: 200 players, highest shipped floor, 365-day cap', 'workers': a.workers, 'rows': rows}
a.output.write_text(json.dumps(result, indent=2) + '\n')
