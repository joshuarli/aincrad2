# Battle mutations (R6)

Unapplied patches under `../mutations/<id>/` against `crates/battle`; the harness
(`a2-verification mutation-check --mutation <id>`) applies each to a temporary copy of the
engine under `.work/mutation/`, rebuilds the adapter against it and requires `conform`
over `anatomy.trace.jsonl` to fail exactly the listed cases, each first at the named field.
A mutated build that does not compile is not a detection.

| id | the defect | detector (field of the first divergence) | R6 row |
|---|---|---|---|
| `repeated-eye-destruction` | re-applying a loss to a part already gone is not a no-op | `events` of the step | repeated eye destruction |
| `detached-tissue-bleed` | a wound on a severed part keeps bleeding | `post` (blood, wound clock) | detached-tissue bleed |
| `injury-identity-reuse` | the identity counter does not advance, identities repeat | `post` (counter, identities) | repeated extraction (the engine half: an identity consumed more than once) |
| `subtree-loss-skipped` | a lost part does not take the parts hanging from it | `events` of the step | nonvital-parent / vital-child survival error |
| `tissue-mismatch-wound-accepted` | a bone wound lands on a vine | `events` of the step | wound accepted on mismatched tissue |
| `grouped-vital-shortcut` | a grouped vital part is judged by its tag as well as its group | `events` of the step | head/vital-tag survival shortcut |
| `body-dangling-slot-accepted` | a body part accepts a slot ID outside the slot table | `result` at admission | dangling body-slot reference |

Fight-domain mutations (conformance over `fight.trace.jsonl`):

| id | the defect | detector | R6 row |
|---|---|---|---|
| `head-target-fallback-to-torso` | a blow whose chosen part cannot be struck falls back to the weighted draw | `events` | head-target fallback to torso |
| `post-sever-unreleased-attack` | losing a source no longer cancels its unreleased action | `events` | post-sever unreleased attack |
| `released-projectile-overcancellation` | released work is retired whatever its kind when its source is lost | `events` | released-projectile overcancellation |
| `duplicate-boss-surge-or-reward` | a fighter already dead is felled again | `events` | duplicate boss surge or reward |
| `decisive-fall-no-tide` | a decisive death records its milestone but omits the tide shift | `events` | decisive fall without tide |
| `guard-kill-boss-credit` | a kill is credited across no side check | `post` | guard-kill boss credit |
| `same-side-helper-filtered` | an assist is credited to a helper on the fallen fighter's side | `post` | same-side helper credited |
| `held-field-downs-not-died` | a held field leaves its downed opponents alive | `events` | held-field enemy death |

Not driven: repeated extraction proper (a world action; `world.boss.settle_boss_attempt`).
