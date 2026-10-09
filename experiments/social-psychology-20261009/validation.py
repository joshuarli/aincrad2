#!/usr/bin/env python3
"""Collect executed fixture results and distinguish pristine failures."""
import json
import gzip
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SCRATCH = Path('/workspace/scratch')

def tests(path):
    if path.exists():
        output = path.read_text()
    else:
        with gzip.open(ROOT / (path.name + '.gz'), 'rt') as stream:
            output = stream.read()
    return {name: status for name, status in re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)$', output, re.M)}

reference = tests(SCRATCH / 'workspace-reference.log')
final = tests(SCRATCH / 'workspace-final.log')
initial = dict(final)
rechecks = {}
for name in ['analysis-final.log', 'gossip-validation-final.log', 'recruitment-final.log', 'worldlab-final.log', 'worldlab-prose-final.log', 'parity-final.log']:
    path = SCRATCH / name
    if path.exists() or (ROOT / (path.name + '.gz')).exists():
        measured = tests(path)
        rechecks[name] = measured
        final.update(measured)
failed = sorted(name for name, status in final.items() if status == 'FAILED')
report = {'rechecks': rechecks, 'initial_new_failures': sorted(name for name, status in initial.items() if status == 'FAILED' and reference.get(name) != 'FAILED'), 'reference_test_results': {status: sum(s == status for s in reference.values()) for status in ['ok', 'FAILED', 'ignored']},
          'final_test_results': {status: sum(s == status for s in final.values()) for status in ['ok', 'FAILED', 'ignored']},
          'preexisting_failures': [name for name in failed if reference.get(name) == 'FAILED'],
          'new_failures': [name for name in failed if reference.get(name) != 'FAILED'],
          'resolved_reference_failures': [name for name, status in reference.items() if status == 'FAILED' and final.get(name) == 'ok'],
          'fixtures': []}
for case in json.loads((ROOT / 'fixtures.json').read_text()):
    measured = []
    for fixture in case['fixtures']:
        needle = fixture['name']
        matches = {name: status for name, status in final.items() if name == needle or name.endswith('::' + needle)}
        measured.append({**fixture, 'executed_results': matches})
    report['fixtures'].append({'required_case': case['required_case'], 'fixtures': measured})
(ROOT / 'validation.json').write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps({key: value for key, value in report.items() if key != 'fixtures'}, indent=2))
