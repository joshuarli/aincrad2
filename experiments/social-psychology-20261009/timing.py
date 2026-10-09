#!/usr/bin/env python3
"""Quiet alternating paired saved runs; no optional biography/evaluation processing."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

p = argparse.ArgumentParser(description=__doc__)
for name in ['baseline-binary', 'candidate-binary', 'baseline-root', 'candidate-root', 'scratch']:
    p.add_argument('--' + name, type=Path, required=True)
p.add_argument('--output', type=Path, default=Path(__file__).resolve().parent)
p.add_argument('--candidate-revision', default='2fbe7ade')
a = p.parse_args()
a.scratch.mkdir(parents=True, exist_ok=True)
a.output.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, A2_WORKERS='1')
records = {}
for name, binary, root in [('reference', a.baseline_binary, a.baseline_root), ('candidate', a.candidate_binary, a.candidate_root)]:
    checkout = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
    records[name] = {'provenance': {'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(), 'source_commit': a.candidate_revision if name == 'candidate' else checkout, 'checkout_commit': checkout, 'workers': 1, 'commands': [], 'measurement': 'native elapsed clock excludes persistence, annotation, metrics and summaries; alternating reference/candidate for each seed'}, 'batches': {'.': {'rows': [], 'metadata': {}}}}
for seed in [1, 2, 3]:
    for name, binary, root in [('reference', a.baseline_binary, a.baseline_root), ('candidate', a.candidate_binary, a.candidate_root)]:
        target = a.scratch.resolve() / ('timing-' + name) / f's{seed}'
        cmd = [str(binary.resolve()), 'run', '--seed', str(seed), '--players', '200', '--floors', '3', '--day-cap', '30', '-o', str(target)]
        target.parent.mkdir(parents=True, exist_ok=True)
        if (target / 'meta.json').exists():
            meta = json.loads((target / 'meta.json').read_text())
            assert meta['seed'] == seed and meta['players'] == 200 and meta['day_cap'] == 30
        else:
            output = subprocess.check_output(cmd, cwd=root, env=env, text=True)
            meta = json.loads((target / 'meta.json').read_text())
            assert output.strip() == meta['final_hash']
        summary = subprocess.check_output([str(binary.resolve()), 'summary', str(target)], cwd=root, env=env, text=True)
        metrics = None
        decoder = json.JSONDecoder()
        for offset, char in enumerate(summary):
            if char != '{':
                continue
            try:
                value, _ = decoder.raw_decode(summary[offset:])
            except json.JSONDecodeError:
                continue
            if isinstance(value, dict) and 'values' in value:
                metrics = value
                break
        assert metrics is not None, 'summary must contain the metrics JSON object'
        decisions = metrics['values']['decision_count']
        assert decisions > 0
        metrics['values']['ns_per_decision'] = meta['elapsed_micros'] * 1000 // decisions
        row = {'seed': seed, 'metrics': metrics, 'elapsed_micros': meta['elapsed_micros'], 'final_hash': meta['final_hash'], 'invariant_error': None, 'peak_state_bytes': int((target / 'peak-state-bytes.txt').read_text())}
        record = records[name]
        record['provenance']['commands'].append(cmd)
        record['batches']['.']['rows'].append(row)
        record['batches']['.']['metadata'][str(seed)] = meta
        (a.output / f'timing-{name}.json').write_text(json.dumps(record, indent=2) + '\n')
        print(f'{name} seed {seed}: {meta["elapsed_micros"]} native microseconds; {decisions} decisions', flush=True)
