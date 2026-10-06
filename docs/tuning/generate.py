#!/usr/bin/env python3
"""Render a verified numeric inventory; compiler outcomes and world effects stay separate."""
import argparse
import collections
import csv
import hashlib
import json
import pathlib
import re


def portable(raw):
    roots = set()
    for number in raw['numbers']:
        for variant in number['variants']:
            outcome = variant['outcome']
            target = outcome.get('overlay') or outcome.get('pack')
            if target:
                roots.add(str(pathlib.Path(target).parent.parent))
    def normalize(value):
        if isinstance(value, dict):
            return {key: normalize(item) for key, item in value.items()}
        if isinstance(value, list):
            return [normalize(item) for item in value]
        if isinstance(value, str):
            for root in sorted(roots, key=len, reverse=True):
                value = value.replace(root + '/world/', 'content/').replace(root + '/overlays/', 'generated-overlays/')
            return value
        return value
    result = normalize(raw)
    for number in result['numbers']:
        for variant in number['variants']:
            variant['outcome'].pop('overlay', None)
            variant['outcome'].pop('pack', None)
    return result


def anchor(selector):
    return 'n-' + hashlib.sha256(selector.encode()).hexdigest()[:16]


def escape(value):
    return str(value).replace('|', '&#124;').replace('\n', ' ')


def measurements(paths, baseline):
    by_parameter = collections.defaultdict(list)
    manifests = []
    for path in paths:
        report = json.loads(path.read_text())
        if report.get('format') != 1 or report.get('command') != 'sweep':
            raise ValueError(f'{path}: expected sweep experiment format 1')
        if report['baseline_fingerprint'] != baseline:
            raise ValueError(f'{path}: measured baseline differs from inventoried baseline')
        parameter = report['parameter']
        if not isinstance(parameter, str):
            raise ValueError(f'{path}: parameter must be its resolved selector')
        report['source_manifest_sha256'] = hashlib.sha256(path.read_bytes()).hexdigest()
        report['artifact_label'] = path.name[:-len('-experiment.json')] if path.name.endswith('-experiment.json') else path.parent.name
        report['_source_bytes'] = path.read_bytes()
        manifests.append(report)
        by_parameter[parameter].extend(report['trials'])
    return by_parameter, manifests


def build(raw, experiment_paths, output):
    raw = portable(raw)
    if not raw.get('provenance', {}).get('baseline_fingerprint_verified'):
        raise ValueError('expected refreshed evidence with an explicitly verified baseline identity')
    if raw['source_fingerprint'] != raw['provenance']['baseline_fingerprint_verified']:
        raise ValueError('verified baseline does not match inventoried baseline')
    effects, manifests = measurements(experiment_paths, raw['source_fingerprint'])
    selectors = {number['selector'] for number in raw['numbers']}
    unknown = set(effects) - selectors
    if unknown:
        raise ValueError(f'experiments contain unknown selectors: {sorted(unknown)}')
    readers = sorted({json.dumps(reader, sort_keys=True) for number in raw['numbers'] for reader in number['readers']})
    reader_index = {reader: f'r{index:05d}' for index, reader in enumerate(readers)}
    reader_table = {reader_index[reader]: json.loads(reader) for reader in readers}
    categories = collections.defaultdict(list)
    for number in raw['numbers']:
        number['readers'] = [reader_index[json.dumps(reader, sort_keys=True)] for reader in number['readers']]
        trials = effects[number['selector']]
        strongest = sorted((effect for trial in trials if trial['status'] == 'measured' for effect in trial['effects'] if effect['metric'].startswith('funnel.') and effect['metric'].endswith('permille')), key=lambda effect: (-abs(effect['difference']), effect['metric']))[:3]
        number['effects'] = {'status': 'measured' if any(trial['status'] == 'measured' for trial in trials) else 'unmeasured', 'trials': trials, 'strongest_funnel_rates': strongest}
        number['anchor'] = anchor(number['selector'])
        categories[number['category']].append(number)
    raw['read_sites'] = reader_table
    raw['experiments'] = [{key: value for key, value in report.items() if key not in ('trials', '_source_bytes')} | {'artifact': report['artifact_label'] + '-experiment.json'} for report in manifests]
    for number in raw['numbers']:
        number['effects']['trials'] = [{key: value for key, value in trial.items() if key != 'effects'} for trial in number['effects']['trials']]
    raw['artifact_format'] = 1
    encoded = json.dumps(raw, ensure_ascii=False, indent=2) + '\n'
    if re.search(r'(?<![A-Za-z0-9_])/(?:home|tmp)/|\.cache/', encoded):
        raise ValueError('portable inventory contains an absolute transient path')
    output.mkdir(parents=True, exist_ok=True)
    labels = [report['artifact_label'] for report in manifests]
    if len(labels) != len(set(labels)):
        raise ValueError('experiment artifact labels must be unique')
    for report in manifests:
        (output / (report['artifact_label'] + '-experiment.json')).write_bytes(report['_source_bytes'])
    (output / 'catalogue.json').write_text(encoded)
    with (output / 'catalogue.tsv').open('w', newline='') as file:
        writer = csv.writer(file, delimiter='\t', lineterminator='\n')
        writer.writerow(['selector', 'value', 'category', 'authored_path', 'authored_line', 'mapping', 'compiled_fields', 'read_site_ids', 'compiler_variants', 'world_effect'])
        for number in raw['numbers']:
            writer.writerow([number['selector'], number['value'], number['category'], number['authored_path'], number['authored_line'], number['mapping']['status'], '; '.join(f"{field['owner']}.{field['field']} @ {field['pointer']}" for field in number['compiled']), ','.join(number['readers']), '; '.join(f"{variant['value']}: {variant['outcome']['status']}" for variant in number['variants']), number['effects']['status']])
    lines = ['# Native reader evidence', '', 'These are static type-level matches. A typed match does not establish that an authored entity reaches this function during a run. Candidate matches may refer to another owner.', '', '| ID | Owner.field | Function and source | Evidence | Expression |', '|---|---|---|---|---|']
    for key, reader in reader_table.items():
        source = f"[{escape(reader['function'])}]({ '../../' + reader['path'] }#L{reader['line']})"
        lines.append(f"| <a id=\"{key}\"></a>{key} | `{reader['owner']}.{reader['field']}` | {source} | {reader['evidence']} | `{escape(reader['expression'])}` |")
    (output / 'readers.md').write_text('\n'.join(lines) + '\n')
    for category, numbers in sorted(categories.items()):
        lines = [f'# {category}', '', '[Inventory index](README.md) · [Reader evidence](readers.md) · [Machine-readable catalogue](catalogue.json)', '', '| Selector | Value | Authored source | Compiled destination | Read evidence | Compiler variants | World effect |', '|---|---:|---|---|---|---|---|']
        for number in numbers:
            authored = f"[{number['authored_path']}:{number['authored_line']}]({'../../content/' + number['authored_path']}#L{number['authored_line']})"
            fields = '<br>'.join(f"`{field['owner']}.{field['field']}` ({escape(field['pointer'])})" for field in number['compiled']) or escape(number['mapping']['status'])
            matches = []
            for key in number['readers']:
                reader = reader_table[key]
                label = f"{reader['function']} ({reader['evidence']})"
                matches.append(f'[{escape(label)}](readers.md#{key})')
            matches = '<br>'.join(matches) or 'No discovered reader'
            variants = '<br>'.join(f"{variant['value']}: {variant['outcome']['status']}" for variant in number['variants'])
            world_effect = number['effects']['status']
            for effect in number['effects']['strongest_funnel_rates']:
                world_effect += f"<br>`{effect['metric']}`: {effect['difference']:+d} [{effect['interval'][0]}, {effect['interval'][1]}], {effect['pairs']} pairs"
            lines.append(f"| <a id=\"{number['anchor']}\"></a>`{escape(number['selector'])}` | {number['value']} | {authored} | {fields} | {matches} | {variants} | {world_effect} |")
        (output / f'{category}.md').write_text('\n'.join(lines) + '\n')
    counts = collections.Counter(number['mapping']['status'] for number in raw['numbers'])
    variants = collections.Counter(variant['outcome']['status'] for number in raw['numbers'] for variant in number['variants'])
    measured = sum(number['effects']['status'] == 'measured' for number in raw['numbers'])
    lines = ['# Generated tuning inventory', '', f"{len(raw['numbers'])} authored numbers across {len(categories)} categories. {measured} {'has' if measured == 1 else 'have'} paired world measurements; the rest are explicitly unmeasured.", '', f"Baseline pack: `{raw['source_fingerprint']}`.", '', '[Tuning guide](../TUNING.md) · [TSV](catalogue.tsv) · [JSON](catalogue.json) · [Reader evidence](readers.md)', '', 'All active world declarations under `rules/`, and every active world boss declaration, are enumerated. This includes aliases, integer properties, vector cells and numeric keys. It is a broad superset of possible boss influences, not a proven causal call graph. Floor-local items, locations, monsters and battle-local numbers are outside this inventory.', '', f"Static mapping statuses: {dict(sorted(counts.items()))}. Compiler perturbations: {dict(sorted(variants.items()))}.", '', '| Category | Numbers | Measured | Table |', '|---|---:|---:|---|']
    for category, numbers in sorted(categories.items()):
        lines.append(f"| {category} | {len(numbers)} | {sum(number['effects']['status']=='measured' for number in numbers)} | [{category}]({category}.md) |")
    lines += ['', '## Reading the evidence', '', '`mapped` means at least one compiled destination and a typed source access were found. `uncertain` includes unresolved destinations and matches inferred only from field names. `unread` means no native source access was discovered; it is not a proof of runtime unreachability. `unmapped` preserves failed compiler probes rather than inventing a field mapping.', '', '`valid` means the numeric source change and generated overlay produce identical serialized fields. `source-edit` means a one-token source compilation was retained because an overlay cannot express the same edit. `invalid` preserves Cardinal rejection. `unsupported` preserves no serialized change or an unrepresentable target. Exact rejection explanations are in JSON.', '', '`unmeasured` means no paired world experiment was supplied. A compiler success, an unread field, a small interval, or an absent effect measurement must not be relabeled as zero effect.', '', '## Provenance and regeneration', '', 'The original raw compiler proof is identified by its hash in `catalogue.json`; it was retained untouched. Legacy proof metadata was attached only after an explicit IO-only compatibility review and an exact serialized baseline fingerprint check. Native readers were refreshed using the corrected matcher. The current compiler/source hashes and observed file timestamps are recorded separately; they are not claimed to have been captured by the original binary.', '', 'For a fresh compiler proof:', '', '```sh', 'cargo test -p a2-worldlab --lib tuning_catalogue::tests::generate_complete_catalogue -- --ignored --nocapture', '```', '', 'That intentionally expensive evidence job prints its retained scratch directory. Refresh an existing identity-captured proof with:', '', '```sh', 'cargo run -p a2-worldlab --example tuning_inventory -- RAW_PROOF FROZEN_WORLD REFRESHED_JSON', 'python3 docs/tuning/generate.py REFRESHED_JSON --output docs/tuning', '```', '', 'The exceptional `--reviewed-io-compatibility` flag was used for the original pre-identity proof. It requires an independent review that only IO failure classification changed; baseline equality alone does not prove arbitrary compiler updates preserve perturbations. Do not use it to accept a changed numeric compiler.', '', 'Append `--experiment PATH/experiment.json` for each measured scalar sweep. Its exact baseline fingerprint must match this inventory. Transient absolute paths and generated overlay filenames are omitted from the portable catalogue; reproduce a scalar with its full selector through `worldlab sweep`.', '']
    (output / 'README.md').write_text('\n'.join(lines))
    return raw


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('input', type=pathlib.Path)
    parser.add_argument('--output', type=pathlib.Path, required=True)
    parser.add_argument('--experiment', type=pathlib.Path, action='append', default=[])
    args = parser.parse_args()
    result = build(json.loads(args.input.read_text()), args.experiment, args.output)
    print(f"{len(result['numbers'])} numbers; {len(result['read_sites'])} reader sites; {args.output}")


if __name__ == '__main__':
    main()
