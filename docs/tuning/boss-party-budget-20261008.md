# Boss party budget, 2026-10-08

The owner explicitly asks for harder, scarier bosses alongside shorter travel and
dungeon exploration times. This is an authorized **difficulty** change and
supersedes the earlier instruction to preserve boss profiles and raid asks while
shortening dungeon geometry. Guilds remain the intended main source of cooperative
strength; a solo clear does not qualify that goal.

## Counterfactual

The frozen half-length dungeon candidate at code `4b9930ac`, with the same native
three seeds (1, 2, 42), 200 players, three floors and a 90-day cap, clears Floor 2 on
days 31/30/29 and Floor 3 on days 44/44/41. All 15 boss fights are solo. No boss
fight applies a guild standard or guild order. 589 of 600 starting players remain
alive and all three runs pass state validation. Those are paired diagnostic
observations, not a population qualification.

## Measurement contract

The world boss phase HP sum stores persistent damage between attempts. Native
`World::boss_setup` converts that stored value into a starting vitality *share*;
it does not override the battle species maximum vitality. A real endurance change
therefore changes the battle species vitality scale together with world phase HP.
Blood capacity is measured too, because a larger vitality pool alone can still die
by blood loss. The same bridge and resolver apply to every controller.

Reference sweeps keep the qualifying levels at 2/3/4 on Floors 1/2/3. Prepared
parties carry available local swords and torso armor, two local draughts apiece,
and sword proficiency 600. Three is the intended reference roster; four checks a
stronger company, two checks going short, and one diagnoses ordinary solo combat.
Each roster compares true, stale and absent briefing. Legacy Floor 2/3 scenarios
at levels 15/20 cannot establish viability at the current qualifying levels.

The existing `boss-floor1` company and its health-suite thresholds are retained:
35–75% true-briefing wins, at least 20 percentage points lower with the stale
briefing, and under 5% solo wins. Any failure is recorded, never repaired by
weakening an assertion. Reference sweeps screen combat balance only; the combined
native campaign must establish that autonomous parties actually form and cooperate.

## Selected combat candidate

All ten floor bosses now ask for three participants, with level asks unchanged.
The existing raid ask projections and UI display that same content contract; no
protocol type or version changes are needed. This raises the content roster
invariant and combat difficulty together, and applies to every controller.

Floor boss world phase HP, battle vitality and battle blood scales double.
Recommended power doubles as the visible preparation estimate. Rewards, XP,
drops, phase thresholds, summons and entry bars are unchanged. Weapon powers are:

| Floor | Main weapon | Other attacking weapon | Accuracy change from baseline |
|---|---:|---:|---|
| 1 | axe 15 | nodachi 20; tail 8; unused talwar 20 | axe/nodachi +20 |
| 2 | axe 15 | horns 10 | each +50 |
| 3 | limb 18 | vine 12 | each +50 |
| 4–6, 8 | 15 | 10 | each +50 |
| 7, 9 | 15 | 10 | each +60 |
| 10 | katana 15 | — | +120 |

Floors 4–10 also double shock and poise scales. Kagachi's initial screen suffered
repeated shock and poise interruptions after a missed attack and never hurt a
solo reference fighter. Higher resilience and accuracy remove that measured
failure without changing anatomy or adding content identities. Authored cues use
more forceful descriptions of the same visible weapons, limbs and fighting line;
cue timing and specificity are unchanged.

Fields 2–10 retain their one-person minimum and qualifying level. Their world
phase HP, vitality, blood and recommended power rise by one quarter (integer
floor), weapon power doubles and each equipment accuracy penalty is reduced by
25 points. The first floor has no authored field boss file. Fields are stronger
entry encounters; their role still permits a prepared solo fighter.

## Focused evidence

The tool was rebuilt once with `cargo build --profile iteration --offline -j2
-p a2-battlelab`, reusing `.work/root-integration-target`. All final reference rows
below use paired seeds 1–100, twelve cells per floor, the same executable and
prepared scenario on both content variants. Baseline content is the immutable
`.work/faster-harder-paired-20261008/baseline-content`. Every baseline prepared
three-person true-briefing row wins 100/100, as does every baseline solo row.

| Floor | Three, true wins | Three, absent wins | True deaths | Absent deaths | True serious injuries | Four, true wins | Solo, true wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 92/100 | 84/100 | 57/300 | 113/300 | 305 | 98/100 | 0/100 |
| 2 | 97/100 | 100/100 | 11/300 | 1/300 | 407 | 100/100 | 0/100 |
| 3 | 100/100 | 99/100 | 0/300 | 2/300 | 149 | 100/100 | 0/100 |
| 4 | 100/100 | 98/100 | 0/300 | 3/300 | 161 | 100/100 | 0/100 |
| 5 | 79/100 | 76/100 | 59/300 | 53/300 | 397 | 100/100 | 0/100 |
| 6 | 100/100 | 100/100 | 0/300 | 0/300 | 1 | 100/100 | 0/100 |
| 7 | 100/100 | 100/100 | 0/300 | 0/300 | 138 | 100/100 | 0/100 |
| 8 | 100/100 | 100/100 | 0/300 | 0/300 | 88 | 100/100 | 0/100 |
| 9 | 100/100 | 100/100 | 0/300 | 0/300 | 135 | 100/100 | 0/100 |
| 10 | 100/100 | 100/100 | 3/300 | 1/300 | 55 | 100/100 | 0/100 |

Deaths count participants, not fights. Serious injuries count injury instances,
not distinct people; one participant can carry several. No final reference cell
times out. All final solo true-briefing floor boss attempts lose, while a prepared
three- or four-person company remains viable. A win does not mean a cheap win:
Illfang's prepared three-person company loses 57 participants across 100 fights,
and without briefing loses 113. The native campaign must measure whether those
costs leave a viable front. Equipment weight matters: the unchanged first-floor
reference in starting cloaks wins more often than the local-vest reference; the
prepared scenario is a transparent diagnostic, not a claim that its gear dominates
all starting equipment.

Knowledge is not uniformly beneficial in these current doctrines. Floors 2 and 3
have no meaningful true-versus-stale clear-rate gap; Floor 2's unbriefed companies
sometimes pay less because reactions change attack timing. Those observations
remain open calibration findings. Guild orders, standards and supplied armor are
not inferred from these isolated companies. The combined native world runs are
required to establish actual guild delivery and cooperative boss fights.

The first screen (twofold endurance and one extra weapon power) left first-floor
solo and company wins at 20/20. Raising attack power restored threat. A later
Illfang screen killed 52/120 prepared three-person participants; lowering its
weapon power and accuracy selected the less costly final candidate above.

Field reference sweeps over seeds 1–100 retain solo entry viability: Bullbous Bow
wins 100/100 in true, stale and absent cells with zero participant deaths;
Nephila Regina wins 97/100 true and stale (two deaths each), and 99/100 absent
(zero deaths). Both three-person field references win 100/100 without deaths.

`battlelab check --only boss-tail` passes: the tail breaks in 79/200 fights, with
80 sweeps before breaking and none afterwards. Two separate native `battlelab
digests --seed 42` processes emit identical output. `git diff --check` passes.
The selected battle content and narration compile through every sweep.

The existing `boss-clears` health suite already fails on the frozen baseline:
its company wins 100%, stale wins 100%, and solo wins 100%. The final candidate
still fails its 35–75% reference-company band and 20-point stale penalty, but
solo wins fall to 0%. No assertion, scenario or bound is weakened to hide this.
Full gate success is not claimed; the accepted difficulty change does not resolve
that separate first-floor calibration debt automatically.

Raw JSON sweeps, selected source hashes, tool hash and suite logs are retained in
`.work/faster-harder-paired-20261008/boss-budget`. Current Cardinal bridge validation
and combined native world judging remain with the integration owner. No final
population clear-rate claim is supported by these isolated reference sweeps.

