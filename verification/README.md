# Verification layer

An independent Lean 4 specification of Aincrad's consequential rules, a development-only Rust adapter that calls
the real engine, and an evidence dossier. The campaign, its decisions and its acceptance proofs are in
`docs/CAMPAIGN-LEAN-VERIFICATION.md`. Nothing here enters the production simulation loop.

## Layout

```text
lean/        Lake package (core Lean only); Aincrad/{Foundation,Semantics,World,Time,Battle,Content,
             Information,Durability,Composition,Proofs,Oracle,Audit}
adapter/     separate Cargo workspace (own Cargo.lock): the a2-verification tool and domain drivers
contracts/   <domain>.json obligation registers; profiles/ the exact semantic profiles
transitions/ <domain>.json: every implementation mutation entry point and its abstract effect
extraction/  <domain>.json: production field -> specification field mapping and omissions
surfaces.json  controller/publication field classification (information domain)
protocol/    SPEC.md and literal wire fixtures
corpus/      hand-authored, generated (recipes), regressions, mutations, releases, paired
reviews/     <contract id>.md written by review lanes
baselines/   reference.json, known-failures.json
drills/      real recovery drills
```

## Register schemas (the integrator owns these; lanes add entries, never fields)

All files are JSON, UTF-8, keys sorted, one entry per line group, stable IDs.

`transitions/<domain>.json`: `{"domain": "...", "entries": [Entry]}`, `Entry` =
`id` (e.g. `world.apply.transfer`), `symbol` (Rust path), `path` (`file:line`, line is a hint),
`kind` (`public-act` | `public-api` | `primitive` | `scheduled-event` | `internal` | `restore`),
`effect` (abstract effect name), `touches` (state components), `preconditions`, `failures`
(failure classes), `driver` (`public-api` | `owner-test` | `none`), `coverage`
(`unmapped` | `mapped` | `blocked`), `notes`.

`extraction/<domain>.json`: `{"domain": "...", "entries": [Entry]}`, `Entry` =
`production` (type.field), `path`, `spec` (specification field or null), `status`
(`modeled` | `parsed-unmodeled` | `unsupported` | `omitted`), `reason`.

`surfaces.json`: `{"surfaces": [{"surface","type","path","audience","fields":[Field]}]}`, `Field` =
`name`, `class` (`public-rules` | `own-state` | `authorized-perception` | `remembered-observation` |
`sourced-belief` | `explicitly-shared` | `consequence-disclosure` | `privileged-diagnostic`),
`provenance`, `precision`, `ordering`, `notes`.

`contracts/<domain>.json`: `{"domain","entries":[Contract]}`, `Contract` = `id`, `priority`, `area`,
`statement` (plain language), `formal` (theorem names), `depends` (definitions), `profile`, `symbols`,
`assumptions`, `witnesses`, `negatives`, `evidence` (required classes), `status` (an object keyed by class:
`model-proof`, `instance-proof`, `checker-run`, `conformance`, `bounded-exhaustive`, `recovery-drill`,
`mutation-detection`, each `pass|fail|not-run|inconclusive|unsupported|not-applicable`), `cases`, `gaps`,
`owner`, `reviewer`, `history`.

Evidence classes are never collapsed into one flag.
