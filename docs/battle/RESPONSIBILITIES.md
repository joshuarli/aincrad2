# Old combat duties and their new owners

`sim::combat` does more than damage. Nothing on this list may be silently lost. A row is
ticked when its new owner has a test, and the test is named beside it.

- [ ] **Exchange loop, variance, ambush first strike, searching-skill check** → Engine: timeline, pipeline, perception (searching is a perception stat)
- [ ] **Party XP, `xp_per_level`, `party_xp`, danger share and group danger, level-gap bands** → World (bridge reads `Outcome.contribution` and applies existing tuning)
- [ ] **Loot, col, drops, loot-owner rotation** → World
- [ ] **Weapon durability per encounter, `durability_per_encounter`** → Carryover (per-piece integrity from hits and blocks); the tuning key is retired
- [ ] **Weapon kill counts** → `Outcome.contribution`, applied by the bridge
- [ ] **Potion rule (`potion_below`); lethal damage cannot be reversed by a potion** → Doctrine and abilities; engine invariant
- [ ] **Retreat rule (`retreat_below`), "retreat consumes only the encounters actually fought", victory-before-retreat** → Doctrine flee plus bridge episode handling
- [ ] **`saved_survivors` and relation effects (`party-hunt` etc.)** → Rule-level social events applied by the bridge
- [ ] **Death receipts with `Reason`s, `zone-danger` belief reason** → Bridge, from briefing facts and death events
- [ ] **`combat_metrics` (bands, deaths, wins) read by `analysis/metrics.rs`** → Bridge computes from `Outcome`; keys migrated (B1.9)
- [ ] **`validate_battles` and the retained-record rule (fatal, raid, boss)** → Engine invariants plus the bridge's retention rule
- [ ] **Boss occupancy ("a second group cannot engage an occupied boss"), reset timer, last-attack envy, briefed snapshot, stale patterns** → World-side until M7, then bridge plus M5 knowledge
- [ ] **Raid plumbing** → B1: raid encounters use the engine; boss fight legacy until M7
- [ ] **Roughly 16 `sim::combat` tests** → `TEST-MIGRATION.md`: each intent mapped to a new test
