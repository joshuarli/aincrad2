#!/usr/bin/env python3
"""Summarize measured paired outcomes without inventing acceptance targets."""
from pathlib import Path
import gzip
import json
import statistics

ROOT = Path(__file__).resolve().parent

def load(name):
    path = ROOT / (name + '.json')
    if path.exists():
        return json.loads(path.read_text())
    with gzip.open(str(path) + '.gz', 'rt') as stream:
        return json.load(stream)

def batch(name):
    return load(name)['batches']['.']

def summary(data):
    rows = data['rows']
    meta = data['metadata']
    keys = sorted(set().union(*(row['metrics']['values'] for row in rows)))
    result = {'seeds': [row['seed'] for row in rows], 'runs': len(rows),
              'floor3_clears': sum(any(floor['floor'] == 3 for floor in meta[str(row['seed'])]['floors']) for row in rows),
              'clears_by_floor': {str(floor): sum(any(clear['floor'] == floor for clear in meta[str(row['seed'])]['floors']) for row in rows) for floor in [1, 2, 3]},
              'invariant_errors': [row['invariant_error'] for row in rows if row['invariant_error']],
              'median_elapsed_micros': statistics.median(row['elapsed_micros'] for row in rows),
              'median_peak_state_bytes': statistics.median(row['peak_state_bytes'] for row in rows),
              'max_sampled_peak_state_bytes': max(row['peak_state_bytes'] for row in rows),
              'metrics': {}}
    for key in keys:
        if key not in ['deaths', 'decision_count', 'ns_per_decision', 'snapshot_bytes', 'narrative_event_count', 'clear_day'] and not key.startswith(('social.', 'nerve.', 'romance.', 'knowledge.', 'guilds.')):
            continue
        values = [row['metrics']['values'][key] for row in rows if key in row['metrics']['values']]
        result['metrics'][key] = {'observed_runs': len(values), 'median': statistics.median(values), 'min': min(values), 'max': max(values), 'sum': sum(values)}
    return result

results = {}
for name in ['screen-reference', 'screen-candidate-initial', 'screen-candidate', 'heldout-reference', 'heldout-candidate', 'timing-reference', 'timing-candidate', 'completion-review-90']:
    if not (ROOT / (name + '.json')).exists() and not (ROOT / (name + '.json.gz')).exists():
        continue
    results[name] = summary(batch(name))
for phase in ['screen', 'heldout', 'timing']:
    left, right = f'{phase}-reference', f'{phase}-candidate'
    if left not in results or right not in results:
        continue
    reference = {r['seed']: r for r in batch(left)['rows']}
    candidate = {r['seed']: r for r in batch(right)['rows']}
    paired = []
    for seed in sorted(reference.keys() & candidate.keys()):
        a, b = reference[seed], candidate[seed]
        paired.append({'seed': seed, 'elapsed_ratio': b['elapsed_micros'] / a['elapsed_micros'],
                       'peak_state_ratio': b['peak_state_bytes'] / a['peak_state_bytes'],
                       'ns_per_decision_ratio': b['metrics']['values']['ns_per_decision'] / a['metrics']['values']['ns_per_decision'],
                       'deaths_difference': b['metrics']['values']['deaths'] - a['metrics']['values']['deaths'],
                       'reference_final_hash': a['final_hash'], 'candidate_final_hash': b['final_hash']})
    results[phase + '-paired'] = paired
for name in ['gossip-ablation', 'support-sensitivity']:
    if not (ROOT / (name + '.json')).exists() and not (ROOT / (name + '.json.gz')).exists():
        continue
    results[name] = {label: summary(data) for label, data in load(name)['batches'].items()}
(ROOT / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
