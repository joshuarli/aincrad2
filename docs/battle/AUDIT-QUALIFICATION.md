# Battle audit implementation and qualification

## Pull reconciliation and prior focused record

The 2026-10-09 rebase preserves incoming owner changes through `873b14d9`
and the portability and battle implementation. The combined schemas use battle
pack 17, protocol 38 and World save 59. No tests or builds were run after this
pull. Semantic review and narration evidence need refreshing for the new content.

Before this pull, native checks passed 84/84, runtime audit checks
41/41, semantic checker checks 9/9, and all 106 historical repository test names
passed exact focused reruns, including the allocation feature case. See the
[historical failure disposition](repository-failure-disposition.json) and
[current completion review](AUDIT-COMPLETION-REVIEW.md).

The pre-pull semantic review was validated against pure production fingerprint
`5df9e87f5bfc02a565079c7660efe7d8e03a07a8f2b6e34e16067abb2e5612ad`:
2081 named contracts, 15302 required field subjects and all ten production
floors. Unused ooze remains explicitly reviewed as a static template. Narration
examples use the merged layered fingerprint and actual event receipts.

Current contracts use World pack 64, battle pack 17, text pack 15, scenario 7,
protocol 38, World save 59, run 17 and native battle snapshot 2. There are 64
event kinds. Source selection uses exact `u32` instance IDs and factored target
groups; protocol fields contain no 64-bit integers. Maximum-domain evidence
distinguishes the real two-actor instance-76799 submission, the separate owned
projection exceeding `u32` logical pairs, and the real clock-255/64-part
submission. No native 65536-actor fight was qualified.

**The user requested merging and committing now and deferred full
qualification.** Final `make ci`, the full joint weapon/body matrix, three-seed
World comparison, yearlong native/owned check and paired candidate release
measurements were not run for this closeout. Baseline measurements and partial
campaign results remain historical evidence, not a final gate pass or a speed
claim. No complete audit success is claimed.

## Original qualification record

Baseline: `fd13ecea2d49ea7ed3f0dfac418bc095774b4ad9`. This records the
original implementation of [the audit](../BATTLE-SYSTEM-AUDIT.md). **That audit was not
complete.** The focused campaign and fast battle health gate passed, but the
[completion review](AUDIT-COMPLETION-REVIEW.md) identifies mandatory implementation
and acceptance-matrix gaps. Baseline failures are recorded below; they are not
the only blockers.

## Reproducible environment

Rust `nightly-2026-09-15`; GitHub release mold **3.0.0**, executable reports
commit `8de38c35a2df16a25f7ff87ac3ad07156a925beb`. Existing Linux
`.cargo/config.toml` uses `cc -fuse-ld=mold`. Tool and focused test builds use
the existing `iteration` and `iteration-test` profiles. Qualification tools also
build under `release`. No formatter was added.

## Implemented contracts

Target restriction, exact part identity, vertical contact, source-specific
reach and live legal offers share the same engine checks. Armor interception
and local followups use actual contact. Damage, death and phase ledgers survive
recorder-off resolution. Eyes are individual organs; penalties name capacities;
tissue eligibility excludes organic wounds on stone, bone-only or gel bodies.
Survival groups, order-independent subtrees, destruction versus detachment,
source cancellation and same-tick release are explicit.

Hands allocate actual functional grip. Illfang draws a carried two-hand blade
and can fail to do so after hand loss. Dropped gear has a ground location.
Draw updates the actual holding slot as well as the mounted part. Individual
treatment masks and carried structural condition preserve injuries
through the world bridge. Removed tissue retains history while retiring active
bleeding; stump trauma is counted once. Replacement prosthetics retire the old
tissue's bleeding and functional penalty while retaining its injury history;
manufactured parts do not acquire organic wounds. World PvE and PvP use the
same carried-injury reconciliation. PvP and trap injury records no longer evict
active wounds at the old twelve-entry presentation limit. Lost equipment transfers to the encounter
location and cannot reappear as owned equipment in the next setup.

Decisive defeat is separate from command and individual perceived morale.
Friendly-fire kills do not earn hostile-kill tide. Boss carry stores body, gear,
phase, guards, extracted instances and target-specific killer. A dead boss does
not clear a room still held by guards, regenerate on retry, summon an unseen
form or teach skipped phases. Retried living bosses open in their retained form.

Complete inventory: `battlelab audit` exports schema-1 JSON. At the current
layered pack it contains 701 abilities, 675 equipment definitions, 25 bodies,
187 species, 20 wound definitions, 155 statuses and 19 boss bridges. Export
production-only rules with `--layer content`.

This is a complete definition export, not a completed semantic review. The
compiler does not yet enforce all functional prose claims, and exported absent
fields have not been individually classified as not applicable or missing.

Showcase scenarios: `audit-two-headed-drake`, `audit-cyclops`,
`audit-headless-gel` and `audit-large-party`. They use the ordinary engine.
Regenerating sources is optional in the original campaign and has not been
authored; source identity is not silently reused as regeneration.

## Focused evidence

The 32 focused battle campaign tests and five focused world regressions pass.
Core engine/text tests pass (17/14), as do all 173 battlelab tests outside the
separately executed fast-health wrapper. Campaign cases are in `crates/battlelab/src/audit_tests.rs`, core physics and
tempo tests, and `crates/sim/src/boss.rs`. They cover restricted and exact calls,
headless and inaccessible targets, both head sources and final-head death,
parent-order independence, casting independent of eye loss, carried fracture
grip, visor state, local followups, reach of secondary targets, 70-target RNG
keys, same-tick lethal trades, tail wind-up cancellation, decisive defeat with
guards and no killer, malformed snapshots, treatment dimensions, removed-tissue
bleeding, complete injury retention and inorganic eligibility.

The fast health run reproduced 3,610 fights; 500 random battles agreed under
Off/Log/Full recording; 200 permutations agreed; 95 battles restored at every
decision, including 35 with learned facts and 35 with observed habits; and
219 decisions across 40 hidden-state twin duels produced identical views.
Bridge coverage passes for every world monster, weapon, armor, remedy and
field tool. All 60 event kinds have narration fallback templates. Float and
causal-container lints pass. Full release-profile fast health results and
paired measurements are archived in [audit-results.json](audit-results.json).

## Baseline failures and scope

The full `make ci` recheck on 2026-10-09 **failed**, with 106 individual test
failures across analysis, Cardinal, cards, content, protocol, sim and both
worldlab targets. The world determinism stage stopped on seed 3 at minute
200,177 with 12,801 decisions in the same minute (`world.rs:294`). This was a
world execution assertion, not proof of nondeterministic hashes. Do not classify
all these failures as baseline failures: the earlier baseline comparisons covered
selected tests and a differently scoped world-library run. The recheck passed
all 174 battlelab tests, core battle/text 17/14, all 30 fast battle-health suites,
layout and the float/container lints. The
[completion review](AUDIT-COMPLETION-REVIEW.md) records the build repairs and the
subsequent stowed-weapon corpus assertion correction; no full CI success is claimed.

The separately compiled baseline fails five battlelab tests (scar recall,
stress/reaction presentation, lord prose, known-only sentence counts and mixed
sweep misses). Those now pass. The mixed-contact narration fixture deliberately
raises defender evasion; a successful production sweep is not guaranteed to miss.
The lord narration fixture verifies each actual phase event and requires a sample,
rather than requiring most fights to reach a form that anatomical death can skip.

The baseline world library has 27 failing tests, including four boss calibration
fixtures built around level-ten parties. Those same four boss fixtures remain
failing; 15 other boss-world tests pass, including all three new persistence and
extraction regressions. The newly exposed phantom-phase expectation now compares
the retained form with actual phase records. A separate selected-wrong-belief
lethal-fight fixture passes with a controlled lethal setup. The protocol
relationships fixture still lacks `mark`. The focused combat run has 49 passes and the same three baseline fixture
failures; armor tests pass 9/9 and medicine tests 22/22. No full `make ci`
success is claimed.

The fast battle gate passes without relaxed bounds. Illfang's reference company
clears **58.2%** with correct information, **31.5%** with the old story and **0.5%**
unbriefed; a lone adventurer clears **0%**, with **zero timeouts**. Authored
vitality/shock/poise scales are 2400/2500/2500, replacing 2000/1250/1000: the
baseline's early shock collapse prevented the final form from fighting and yielded
100% clears. The quarry mason's experience is 18 rather than 25, allowing the
level-six reference to land a hit after disarm removes its attack openings.

The extraction company is explicitly briefed on Skull Splitter, with the same
four members, equipment, tail order and retreat policy. **183/200** fights break
the tail after **183** prior sweeps, and no disabled tail starts another sweep.
Ordered aim selects an exact live eligible part. Conditioning uses an intact
controlled observer; permanent blindness is not treated as a learned dodge.
Channel identity accepts zero blunt severings while still requiring edged
severings, blunt fractures, minimum limb-hit samples and the original ratio bounds.
Future-floor aggregate balance and optional regeneration remain separate work;
no extra calibrated floor or regenerating species is claimed here.

## World pilot and release cost

Paired seeds 1, 2 and 3 use 100 players, Floor 1 and a 30-day cap. Baseline
clears on days **5, 4, 8**; the changed build clears on **5, 6, 9**. All six
worlds clear. Three seeds demonstrate timing changes but do not estimate boss
risk precisely. Selected world metrics and full isolated scenario sweeps are
archived with the measurements.

Quiet, sequential release-profile benchmarks use the best of three passes:

| Scenario | Build | Fights/pass | Off µs | Log µs | Full µs | Log events/fight |
|---|---|---:|---:|---:|---:|---:|
| party-vs-kobolds | baseline | 1000 | 152.2 | 194.5 | 201.5 | 651 |
| party-vs-kobolds | changed | 1000 | 274.2 | 289.2 | 299.2 | 651 |
| audit-large-party (12 vs 12) | baseline | 300 | 1704.9 | 2009.1 | 2167.7 | 8281 |
| audit-large-party (12 vs 12) | changed | 300 | 1288.1 | 1443.1 | 1477.1 | 2810 |
| audit-two-headed-drake | changed | 1000 | 83.8 | 99.3 | 105.1 | 267 |

The small fight's increased cost includes complete anatomical offers and live
physical checks. Large fights also change duration and event counts, so lower
whole-fight time is not a per-event speedup. The baseline cannot run the new drake
contract; its row has no comparable baseline. These are measured costs, not a
claim of unchanged performance. Pack/schema changes and memory sizes are in
[AUTHORING.md](AUTHORING.md) and [architecture.md](../architecture.md).

## Acceptance coverage map

All cases below use the ordinary engine or world bridge. Test names are abbreviated
from `audit_tests.rs`; shared physics, tempo and world tests supply the other checks.
This map lists existing evidence only. It does not certify every required subcase;
the [completion review](AUDIT-COMPLETION-REVIEW.md) records the missing contracts
and qualification work for each suite.

| Audit suite | Focused evidence and shared qualification |
|---|---|
| Restricted targeting | skull splitter; headless choice; giant reach/opening; exact named head; visor; ordered aim; live eligible offers |
| Contact-local effects | actual-contact followup; secondary reach; physical margin/armor tests; channel matrix; interception suite |
| Material eligibility | inorganic tissue; prosthetic replacement; production ability inventory; drake/cyclops/gel sweeps |
| Eyes and sensing | first/second eye and casting; one/many/multihead finite eyes; alternate sense privacy; visor carryover; snapshot restore |
| Survival and detachment | independent redundant heads; nonvital neck subtree; removed-tissue history; actual deaths and tempo causes |
| Source lifecycle | duplicate bites; tail startup cancellation; lethal same-tick release; source-specific legality; snapshot at every decision |
| Hands and gear | carried fracture; real two-hand draw; missing hand; draw/reentry holding slot; functional grip/recovery contracts |
| Tide and command | decisive defeat without killer with guards; friendly-fire and tempo unit tests; side fairness; morale cascade |
| Boss aftermath | retained body/form/loadout; dead boss with guards; no phantom form; extraction dedup; actual phase and death ledgers |
| Injury and care | fracture carry; dimension-specific bandage; all active injuries retained; retired tissue and prosthetic history |
| Scale and boundaries | 48+ choices; 70-target RNG identities; maximum 64 parts/256 sources; excess counts rejected; invalid IDs/items/scripts/snapshots; complete wound/armor iteration |
| Determinism and telling | cross-process repeats; Off/Log/Full equivalence; input permutations; restoration; all-event fallbacks; party narration and quality; Sheet stress/headline |

## Reproduce

```sh
cargo build --release -p a2-battlelab -p a2-worldlab
target/release/battlelab audit > /tmp/battle-audit-inventory.json
cargo test --profile iteration-test -p a2-battlelab --lib audit_
target/release/battlelab check
cargo run --profile iteration -p a2-cardinal -- check-bridge content content
target/release/battlelab sweep boss-floor1 --json
target/release/battlelab bench audit-large-party --fights 300
target/release/worldlab batch --seeds 1..3 --players 100 --floors 1 --day-cap 30 -o /tmp/battle-audit-world
```

The baseline
benchmark uses a separate checkout at the pinned commit and a separate target
directory; the shared 12-versus-12 scenario is copied alone into its scenario layer.
