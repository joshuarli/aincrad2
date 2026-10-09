#!/usr/bin/env python3
"""Reproduce campaign comparisons with separately built, frozen executables.

Build baseline and candidate with the same pinned nightly, iteration profile and
mold flags. Keep their corresponding content trees in separate worktrees. Full
saved runs stay in --scratch; compact measurements and metadata go in --output.
Run timing only after other compilation/measurement processes have finished.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('phase', choices=['screen', 'heldout', 'gossip', 'support', 'timing'])
p.add_argument('--baseline-binary', type=Path, required=True)
p.add_argument('--candidate-binary', type=Path, required=True)
p.add_argument('--baseline-root', type=Path, required=True)
p.add_argument('--candidate-root', type=Path, required=True)
p.add_argument('--scratch', type=Path, required=True)
p.add_argument('--output', type=Path, default=Path(__file__).resolve().parent)
p.add_argument('--workers', type=int, default=2)
p.add_argument('--day-cap', type=int, default=30)
p.add_argument('--only', choices=['reference', 'candidate', 'both'], default='both')
p.add_argument('--metrics-only', action='store_true', help='Candidate batch: retain saved runs and metrics, skip optional narrative review')
p.add_argument('--candidate-revision', help='Source revision used to build the frozen candidate executable')
a = p.parse_args()
a.output.mkdir(parents=True, exist_ok=True)
a.scratch.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, A2_WORKERS=str(1 if a.phase == 'timing' else a.workers))
commands = []

def run(label, binary, root, command):
    target = a.scratch.resolve() / label
    cmd = [str(binary.resolve()), *command, '--players', '200', '--floors', '3', '--day-cap', str(a.day_cap), '-o', str(target)]
    identity = {'label': label, 'argv': cmd, 'cwd': str(root.resolve()), 'workers': int(env['A2_WORKERS']), 'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(), 'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()}
    identity['checkout_commit'] = identity['source_commit']
    if binary.resolve() == a.candidate_binary.resolve() and a.candidate_revision:
        identity['source_commit'] = a.candidate_revision
    commands.append(identity)
    with (a.output / f'{label}.log').open('w') as log:
        subprocess.run(cmd, cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
    summaries = {}
    for metrics in sorted(target.rglob('metrics.json')):
        if metrics.parent.name.startswith('s') and metrics.parent.name[1:].isdigit():
            continue
        rows = json.loads(metrics.read_text())
        if not isinstance(rows, list):
            continue
        for row in rows:
            if row['invariant_error'] is not None:
                raise RuntimeError(f"{label} seed {row['seed']}: {row['invariant_error']}")
        relative = str(metrics.parent.relative_to(target))
        metadata = {str(row['seed']): json.loads((metrics.parent / f"s{row['seed']}" / 'meta.json').read_text()) for row in rows}
        summaries[relative] = {'rows': rows, 'metadata': metadata}
    result = {'provenance': identity, 'batches': summaries}
    if (target / 'experiment.json').exists():
        result['experiment'] = json.loads((target / 'experiment.json').read_text())
    (a.output / f'{label}.json').write_text(json.dumps(result, indent=2) + '\n')
    return target

if a.phase in ['screen', 'heldout', 'timing']:
    seeds = {'screen': '1..8', 'heldout': '101..120', 'timing': '1..3'}[a.phase]
    for name, binary, root in [('reference', a.baseline_binary, a.baseline_root), ('candidate', a.candidate_binary, a.candidate_root)]:
        if a.only not in ['both', name]:
            continue
        extra = ['--metrics-only'] if name == 'candidate' and a.metrics_only else []
        run(f'{a.phase}-{name}', binary, root, ['batch', '--seeds', seeds, *extra])
elif a.phase == 'gossip':
    run('gossip-ablation', a.candidate_binary, a.candidate_root, ['ablate', '--only', 'gossip', '--seeds', '1..3'])
else:
    run('support-sensitivity', a.candidate_binary, a.candidate_root, ['sweep', 'support-fatigue=0..24:12', '--seeds', '1..3'])
