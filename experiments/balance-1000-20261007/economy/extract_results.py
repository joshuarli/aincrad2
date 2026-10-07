import collections
import html
import json
from pathlib import Path
import re


ROOT = Path('/home/josh/d/a2-balance-1000-2026-10-07')
OUT = Path(__file__).parent
FROZEN = Path('/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content')


def read(path):
    return json.loads(path.read_text())


def summary_metrics(path):
    text = path.read_text()
    value, _ = json.JSONDecoder().raw_decode(text[text.index('{'):])
    return value['values']


def week(path):
    report = read(path)
    sample = next(sample for sample in report['series']['samples'] if sample['time'] == 10080)
    sources = dict(zip(report['columns']['money_sources'], sample['flows']['money_sources']))
    sinks = dict(zip(report['columns']['money_sinks'], sample['flows']['money_sinks']))
    return {
        'minute': sample['time'], 'floor_one': sample['floors'][0],
        'coin_sources': sources, 'coin_sinks': sinks,
        'coin_inflow': sum(sources.values()), 'coin_outflow': sum(sinks.values()),
        'sink_to_inflow_permille': sum(sinks.values()) * 1000 // sum(sources.values()),
        'initial_wallet_is_outside_window': sources['birth'] == 0,
    }


def observations(metrics, health):
    keys = [
        'deaths', 'town_stayers', 'climb.living_level_p90', 'climb.living_level_max',
        'climb.floor1.boss.attempts', 'climb.floor1.boss.raids_announced',
        'climb.floor1.boss.raids_mustered', 'room.found', 'room.emptied',
        'normal_encounter_participant_deaths', 'apothecary.bought', 'apothecary.used_in_fights',
        'home.nights.rough', 'home.nights.bunk', 'home.nights.home', 'events.rest', 'pack.full',
        'wealth_gini_permille', 'ledger.col.sink.beds', 'ledger.col.sink.food',
        'ledger.col.sink.gear', 'ledger.col.sink.remedies', 'ledger.col.sink.pastimes',
        'ledger.col.sink.rent', 'ledger.col.source.monsters',
    ]
    item_ids = dict((name, int(id)) for name, id in re.findall(r'^item "([^"]+)" (\d+)$', FROZEN.joinpath('ids.lock').read_text(), re.M))
    gear = {name: {'held': metrics.get(f'ledger.items.{id}.held', 0),
                   'bought': metrics.get(f'ledger.items.{id}.source.bought', 0)}
            for name, id in item_ids.items()
            if name.startswith('Tolbana Iron') or name in ["Novice's Traveling Cloak", 'Kobold Hide Vest']}
    reviews = health['anomaly_report']['behavioral_review_candidates']
    return {
        'metrics': {key: metrics.get(key) for key in keys},
        'gear_kind_counts': gear,
        'gear_count_scope': 'held includes unworn items and estates; bought is cumulative, not current equipment',
        'equipped_weapon_types_among_living': {k: v for k, v in metrics.items() if k.startswith('weapon_type.')},
        'identity': health['identity'], 'terminal_reason': health['terminal_reason'],
        'clears': health['floors'], 'horizon_burden': health['horizon_burden'],
        'horizon_living_rank_ii_plus': len(health['horizon_ranks']['living_ii_or_above']),
        'horizon_living_rank_v': len(health['horizon_ranks']['living_v_or_above']),
        'progression': health['progression'],
        'route_history': health['progression_history']['route_discovery'],
        'mechanical_failures': health['anomaly_report']['mechanical_failures'],
        'behavioral_review_counts': dict(collections.Counter(row.get('kind', 'unlabeled') for row in reviews)),
        'invariant_error': health['invariant_error'],
    }


def wallets(path):
    text = path.read_text()
    body, bank = text.split('<template id="report-fragments">', 1)
    fragments = re.findall(r'<template>(.*?)</template>', bank, re.S)
    body = re.sub(r'<!--f(\d+)-->', lambda match: fragments[int(match[1])], body)
    values = []
    for match in re.finditer(r'<template ([^>]*data-sheet="p\d+"[^>]*)>', body):
        if 'data-gone="true"' in match[1]:
            continue
        # Wallet is in the summary before any nested battle template. Brief sheets retain it.
        end = body.index('</template>', match.end())
        found = re.search(r'<dt>Wallet</dt><dd>(.*?)</dd>', body[match.end():end], re.S)
        if found:
            values.append(int(html.unescape(re.sub('<[^>]*>', '', found[1])).split()[0].replace(',', '')))
    values.sort()
    return {'living_observed': len(values), 'p50': values[len(values) // 2],
            'below_ten_col': sum(value < 10 for value in values),
            'below_one_hundred_col': sum(value < 100 for value in values)}


baseline_health = {row['seed']: row for row in read(ROOT / 'baseline/health.json')['seeds']}
economy = ROOT / 'economy'
result = {'scope': 'diagnostic 30-day runs started before the staged day-7 contract update; none adopted', 'screens': {}, 'pairs': []}
for variant in ['keep-one-day-s1', 'preparation-share-600-s1-retry', 'f1-gear-half-price-s1']:
    metrics = read(economy / variant / 'metrics.json')[0]['metrics']['values']
    health = read(economy / variant / 'health.json')['seeds'][0]
    result['screens'][variant] = observations(metrics, health)
candidate_health = {row['seed']: row for row in read(economy / 'f1-gear-half-price-3seed/health.json')['seeds']}
candidate_metrics = {row['seed']: row['metrics']['values'] for row in read(economy / 'f1-gear-half-price-3seed/metrics.json')}
for seed in [1, 2, 42]:
    base = observations(summary_metrics(economy / f'baseline-summary-s{seed}.txt'), baseline_health[seed])
    candidate = observations(candidate_metrics[seed], candidate_health[seed])
    result['pairs'].append({'seed': seed, 'baseline': base, 'half_price': candidate,
                          'baseline_day7': week(economy / f'baseline-weekly-s{seed}.txt'),
                          'half_price_day7': week(economy / f'f1-gear-half-price-3seed/s{seed}/weekly.txt')})
result['horizon_wallets_seed1'] = {
    'baseline': wallets(ROOT / 'baseline/s1/history.html'),
    'half_price': wallets(economy / 'f1-gear-half-price-3seed/s1/history.html'),
}
OUT.joinpath('results.json').write_text(json.dumps(result, indent=2) + '\n')
print('Saved', OUT / 'results.json')
