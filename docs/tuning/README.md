# Generated tuning inventory

2446 authored numbers across 42 categories. 1 has paired world measurements; the rest are explicitly unmeasured.

Baseline pack: `d4b12aa169ae8a4d607547f7b57eefbdfab1d71bbb2b06f6cebb257136de4256`.

[Tuning guide](../TUNING.md) · [TSV](catalogue.tsv) · [JSON](catalogue.json) · [Reader evidence](readers.md)

All active world declarations under `rules/`, and every active world boss declaration, are enumerated. This includes aliases, integer properties, vector cells and numeric keys. It is a broad superset of possible boss influences, not a proven causal call graph. Floor-local items, locations, monsters and battle-local numbers are outside this inventory.

Static mapping statuses: {'mapped': 1504, 'uncertain': 778, 'unmapped': 160, 'unread': 4}. Compiler perturbations: {'invalid': 367, 'source-edit': 262, 'unsupported': 26, 'valid': 3898}.

| Category | Numbers | Measured | Table |
|---|---:|---:|---|
| angling | 21 | 0 | [angling](angling.md) |
| apothecary | 20 | 0 | [apothecary](apothecary.md) |
| background | 81 | 0 | [background](background.md) |
| book | 12 | 0 | [book](book.md) |
| boss | 64 | 1 | [boss](boss.md) |
| career | 33 | 0 | [career](career.md) |
| chance | 5 | 0 | [chance](chance.md) |
| chronicle | 182 | 0 | [chronicle](chronicle.md) |
| commitment | 1 | 0 | [commitment](commitment.md) |
| condition | 149 | 0 | [condition](condition.md) |
| consideration | 87 | 0 | [consideration](consideration.md) |
| crafting | 20 | 0 | [crafting](crafting.md) |
| curve | 148 | 0 | [curve](curve.md) |
| drift | 11 | 0 | [drift](drift.md) |
| dungeon | 6 | 0 | [dungeon](dungeon.md) |
| expeditions | 12 | 0 | [expeditions](expeditions.md) |
| fact | 150 | 0 | [fact](fact.md) |
| fare | 30 | 0 | [fare](fare.md) |
| feast-day | 5 | 0 | [feast-day](feast-day.md) |
| fighting | 1 | 0 | [fighting](fighting.md) |
| fighting-style | 5 | 0 | [fighting-style](fighting-style.md) |
| furnishing | 22 | 0 | [furnishing](furnishing.md) |
| goal | 18 | 0 | [goal](goal.md) |
| habit | 20 | 0 | [habit](habit.md) |
| household | 39 | 0 | [household](household.md) |
| item | 56 | 0 | [item](item.md) |
| leisure | 55 | 0 | [leisure](leisure.md) |
| lifestyle | 36 | 0 | [lifestyle](lifestyle.md) |
| materials-rules | 20 | 0 | [materials-rules](materials-rules.md) |
| medicine | 59 | 0 | [medicine](medicine.md) |
| method | 53 | 0 | [method](method.md) |
| pastime | 55 | 0 | [pastime](pastime.md) |
| pastime-taste | 28 | 0 | [pastime-taste](pastime-taste.md) |
| population | 66 | 0 | [population](population.md) |
| recipe | 193 | 0 | [recipe](recipe.md) |
| rel-rule | 100 | 0 | [rel-rule](rel-rule.md) |
| scale | 80 | 0 | [scale](scale.md) |
| storylet | 70 | 0 | [storylet](storylet.md) |
| trait | 193 | 0 | [trait](trait.md) |
| trap-kind | 13 | 0 | [trap-kind](trap-kind.md) |
| tuning | 92 | 0 | [tuning](tuning.md) |
| verb | 135 | 0 | [verb](verb.md) |

## Reading the evidence

`mapped` means at least one compiled destination and a typed source access were found. `uncertain` includes unresolved destinations and matches inferred only from field names. `unread` means no native source access was discovered; it is not a proof of runtime unreachability. `unmapped` preserves failed compiler probes rather than inventing a field mapping.

`valid` means the numeric source change and generated overlay produce identical serialized fields. `source-edit` means a one-token source compilation was retained because an overlay cannot express the same edit. `invalid` preserves Cardinal rejection. `unsupported` preserves no serialized change or an unrepresentable target. Exact rejection explanations are in JSON.

`unmeasured` means no paired world experiment was supplied. A compiler success, an unread field, a small interval, or an absent effect measurement must not be relabeled as zero effect.

## Provenance and regeneration

The original raw compiler proof is identified by its hash in `catalogue.json`; it was retained untouched. Legacy proof metadata was attached only after an explicit IO-only compatibility review and an exact serialized baseline fingerprint check. Native readers were refreshed using the corrected matcher. The current compiler/source hashes and observed file timestamps are recorded separately; they are not claimed to have been captured by the original binary.

For a fresh compiler proof:

```sh
cargo test -p a2-worldlab --lib tuning_catalogue::tests::generate_complete_catalogue -- --ignored --nocapture
```

That intentionally expensive evidence job prints its retained scratch directory. Refresh an existing identity-captured proof with:

```sh
cargo run -p a2-worldlab --example tuning_inventory -- RAW_PROOF FROZEN_WORLD REFRESHED_JSON
python3 docs/tuning/generate.py REFRESHED_JSON --output docs/tuning
```

The exceptional `--reviewed-io-compatibility` flag was used for the original pre-identity proof. It requires an independent review that only IO failure classification changed; baseline equality alone does not prove arbitrary compiler updates preserve perturbations. Do not use it to accept a changed numeric compiler.

Append `--experiment PATH/experiment.json` for each measured scalar sweep. Its exact baseline fingerprint must match this inventory. Transient absolute paths and generated overlay filenames are omitted from the portable catalogue; reproduce a scalar with its full selector through `worldlab sweep`.
