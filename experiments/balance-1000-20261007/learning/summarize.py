import collections
import json
from pathlib import Path
root = Path('/home/josh/d/a2-balance-1000-2026-10-07/learning')
rows = []
for batch in sorted(root.iterdir()):
    health_path = batch / 'health.json'
    if not health_path.exists():
        continue
    try:
        health = json.loads(health_path.read_text())
    except json.JSONDecodeError:
        continue
    metrics = {row['seed']: row['metrics']['values'] for row in json.loads((batch / 'metrics.json').read_text())}
    for seed in health['seeds']:
        h = seed['learning_history']
        first = h.get('first_attainment', [])
        attainment = collections.defaultdict(set)
        for row in first:
            if row['rank'] in ('II', 'V') and row['minute'] <= 7 * 1440:
                attainment[row['rank']].add(row['player'])
        costs = collections.defaultdict(lambda: collections.Counter())
        for p in h.get('practice', []):
            for source, counts in p['sources'].items():
                for key in ('actual_points', 'uses', 'known_practice_minutes', 'unmeasured_duration_uses', 'instantaneous_uses'):
                    costs[source][key] += counts[key]
        f1 = seed['floors'][0]
        ranks = seed['horizon_ranks']
        m = metrics[seed['seed']]
        ii = [r for r in first if r['rank'] == 'II']
        rows.append({'batch': batch.name, 'seed': seed['seed'], 'identity': seed['identity'], 'f1_clear_day': f1['clear_day'],
                     'clear_living_II_plus': len(f1['clear_ranks']['living_ii_or_above']) if f1['clear_ranks']['available'] else None,
                     'clear_living_V': len(f1['clear_ranks']['living_v_or_above']) if f1['clear_ranks']['available'] else None,
                     'horizon_living_II_plus': len(ranks['living_ii_or_above']), 'horizon_living_V': len(ranks['living_v_or_above']),
                     'ever_attained_II_by_day7_including_casualties': len(attainment['II']), 'ever_attained_V_by_day7_including_casualties': len(attainment['V']),
                     'first_II_minute': min((r['minute'] for r in ii), default=None),
                     'II_attainment_skill_counts': dict(collections.Counter(r['skill'] for r in ii)), 'deaths': seed['horizon_burden']['deaths'],
                     'attempts': m['climb.floor1.boss.attempts'], 'calls': m['climb.floor1.boss.raids_announced'],
                     'route_ready_now': seed['progression']['current_route_ready'], 'first_current_shortfall': seed['progression']['first_current_shortfall'],
                     'living_requested_level_now': next(s['count'] for s in seed['progression']['steps'] if s['check'] == 'people at the requested level'),
                     'sources': dict(costs), 'fishing': seed['fishing']['counts'],
                     'skill_histograms': {r['skill']: r['living_rank_histogram'] for r in ranks['per_skill']},
                     'invariant_error': seed['invariant_error']})
(root / 'summary.json').write_text(json.dumps(rows, indent=2) + '\n')
for row in rows:
    print({k: row[k] for k in ('batch','seed','f1_clear_day','clear_living_II_plus','clear_living_V','deaths','attempts','horizon_living_II_plus','horizon_living_V','ever_attained_II_by_day7_including_casualties','first_II_minute')})
