# Battle inventory findings (item G0.2, lane inv-battle)

Read-only inventory. Nothing was fixed or run. `safety` = panic, overflow, leak or accounting;
`behavior` = semantics a statement must state or a reviewer must decide. Scenarios named are in
`tests/battle/scenarios/`; no finding was reproduced by running (no builds in this lane), so each
reproduction is the authored scenario that reaches the code path.

## Corrections to the campaign spec (section 4 and X6/X8)

- **C-1 decisive species count.** `decisive=#true` appears on 19 species, not 15: ten floor bosses
  (`content/floors/{1..10}/boss.kdl`) and nine field bosses (`content/floors/{2..10}/field-boss.kdl`).
  The Illfang bridge entry is `content/floors/1/boss.kdl:344` (`boss mirrors-boss=...`); `:315` is the
  species.
- **C-2 StaleSource is not unreachable.** `Known.generation` is always `SourceGeneration(0)`
  (`engine.rs:216`, `boundary.rs:117`, `perception.rs:226`), but `engine.rs:569` compares it with the
  caller-supplied `intent.generation`, so `Battle::submit` with a non-zero generation returns
  `IllegalIntent(StaleSource)` and `run` turns it into Wait. No `Act` can produce it
  (`verbs.rs:542` copies the offered generation). The statement is "no engine transition changes
  `Known.generation`", not "the branch is dead".
- **C-3 clock-generation bump sites.** X8 names `anatomy.rs:250` and checks at `engine.rs:450,654`.
  The bump also happens in `reset_clock` (`engine.rs:913`, used by cancel, interrupt, reaction delay,
  shift_time, Rouse, Freeze, switch, tempo) and the token is also compared at `engine.rs:742`, `:748`
  and `:845` (`ReleasedWork.source_generation`).
- **C-4 hooks already exist.** `Battle::state()` is `pub` and every `State`, `Fighter`, `Clock`,
  `PartState`, `Known` field is `pub`, so `next_event`, `next_uid`, `seq`, `Clock.generation` and
  `Fighter.next_injury` (and `Fighter.counter`, `nerve_counter`) are readable by an external crate
  today (`bridge.rs:337` already does). What is not readable is listed in the extraction register
  (`visibility: pub(crate)` or `private`): `Battle.st`, `.pack`, `.visual_audience`, `.reads`,
  `.read_of`, `.targets`, `.spare`, private `.admission`, `.fingerprint`, `.scratch`.
- **C-5 tie-break wording.** `BATTLE.md` section 4.1 and the `Occ` comment name an event id as the last
  key; the code uses the insertion counter `State.seq` (`engine.rs:397-401`).
- Confirmed true: `contracts.rs:113-119` and the grouped-vital early return at `:116`; subtree loss at
  `anatomy.rs:135-151` with no per-child trigger; restricted part chosen at startup, `None` at
  `pipeline.rs:336`; interception before locate at `pipeline.rs:64-69`; tide formula at
  `anatomy.rs:292-293` with shipped step 25, surging 75, bound 100 (`rules.kdl:100,131-132`); blind
  observation keeps species and threat (`perception.rs:399,414-420`); eyes are ordinary parts
  (`bodies.kdl:333,336`).

## Findings

| id | class | where | what | reproducing scenario |
|---|---|---|---|---|
| F-01 | behavior | `state.rs:253`, `anatomy.rs:129,150`, `engine.rs:289` | `Fighter.vital_lost` is write-only: nothing reads it (`settle` recomputes `survival_lost`). Its doc says "death follows at the next check". At `:129` it is set for a vital-tagged part even when that part is in a survival group, where the rule ignores the tag. A spec that models the flag would be wrong. | `audit-two-headed-drake-heads` (grouped heads) |
| F-02 | behavior | `engine.rs:569` | see C-2. | any scenario; needs a hand-built `ActionIntent` |
| F-03 | behavior | see C-3 | doc incompleteness only. | |
| F-04 | behavior | `engine.rs:539-541,462-464,1259-1264` | `outcome()` moves `log` and `trace` out with `mem::take`; `advance`/`advance_through` on a finished battle return a second `Outcome` with an empty log and `log_digest` of the empty log (state digest unchanged). Callers that read the log after a second `Done` get nothing. | any scenario, call `advance()` twice after the end |
| F-05 | safety | `engine.rs:380,913,1069`, `statuses.rs:105`, `nerve.rs:16`, `anatomy.rs:250`, `space.rs:273`, `engine.rs:937-939` | unchecked arithmetic: `next_event += 1`, `clock.generation += 1`, `fighter.counter += 1`, `next_uid += 1`, `nerve_counter += 1`, zone id `max + 1` on `u8` (panics at 256 zones), `known.uses -= 1` / `held.2 -= 1` in `interrupt` (u8/u16; `uses` is saturating on the way up, so it can under-count after 255 uses). All bounded in practice by `max_events` (60,000 / 160,000) except the zone id and the saturated `uses`; none is pinned by a test. | `kernel-stalemate` for the event bound; zone case needs a synthetic pack |
| F-06 | behavior | `engine.rs:716-719,736` | a tempo-credited action has startup 0: its Resolve is queued at the current tick while a Ready occurrence is being processed, so it pops before the remaining Ready occurrences of the tick. The phase order "decisions last" is violated for credited actions, and a later source decides after seeing the blow. | `tempo-ambush`, `tempo-prepared` |
| F-07 | behavior | `effects.rs:162-176` vs `engine.rs:1046-1054` | `Effect::Summon` calls `enter` only: no `rebind_origins`, no `observe_anatomy` for the newcomer or the others, no `orient`. `ScriptAction::Spawn` does the first two. Summoned bodies have `damage_origin None`, so their blows have no origin key and a delayed death is attributed to nobody. | needs a content ability with `effect "summon"` (tests/battle layer only) |
| F-08 | behavior | `engine.rs:490-493` | `MedicalDeath` on a Fled or Surrendered actor runs `die`, which is guarded only by `life == Dead`: the departed body is killed after it left, emits `Died`, moves ally morale (`allies_see_fall`, `was_down` false) and a decisive species would emit `BossDefeated`. Whether the world can issue it for a Fled body was not checked. | encounter with a fled participant that bleeds out |
| F-09 | behavior | `engine.rs:41,631-635` | `Battle.visual_audience` (audience numbering cache) is outside `State` and not snapshotted. It is reset at the sight and life changes found, so parity after restore is plausible but unproved; BTL-20 restore parity should include a Log-recorder run restored mid-fight. | `audit-two-headed-drake-eyes` with a restore between eye losses |
| F-10 | behavior | `effects.rs:16`, `num.rs:32-41` | the per-effect counter uses raw tag `0x686974`, in neither `RngTag` (battle) nor the world enum (as in section 4); `RngTag::{StatusProc, DoctrineTie, ScriptSpawn}` are never used. Discriminants have no pin test. | any damaging ability |
| F-11 | behavior | `world.rs:431`, `boss.rs:230-238` | `BossReset` clears `injuries`, `gear`, `guards`, `extracted`: a severed boss part (Illfang's tail spine) is whole again and may be extracted again after the reset; `next_injury` is kept. A regrowth path exists on the world side although the engine has none; BTL-15 "at most once" holds per reset epoch only. | world level: a failed `FightBoss` attempt that severs the tail, then another after `boss-reset-minutes` (boss.rs tests build this); `boss-floor1-tail` is the engine-level scenario |
| F-12 | behavior | `pipeline.rs:111-112,336`, `engine.rs:435` | a restricted blow whose chosen part is destroyed by an earlier Resolve of the same tick was already released at the head of the phase, so it lands as a Miss (no part), not as a cancellation. Same-tick vs earlier-tick give different observable records (Miss vs ActionInterrupted TargetLost). | needs two blows on one tick; `kernel-mirror-pair` is the nearest authored same-tick pair |
| F-13 | safety | `engine.rs:83-85,87-133` | `Battle::new`/`resolve` do not call `validate_setup`; every world fight uses them, so a malformed bridge-built setup panics (assert, expect, index) instead of returning the `Err` that `try_new` and kept-fight restore give. | none in shipped content; synthetic setup |
| F-14 | behavior | `pipeline.rs:111` | an intercepted restricted blow loses its part restriction: the protector is struck at a weighted-random living part (ability None). The ImpactRecord keeps intent and actual apart, but a head-only technique can land on a leg of the protector. | none named; needs a restricted ability against a warded target (protect/cover ability) |
| F-15 | behavior | `engine.rs:1020-1027`, `pack.rs:156-171` | boss phases are evaluated only at the boss's own upkeep (10 ticks): a threshold crossed mid-interval is entered up to 10 ticks late, and a boss killed or downed before its upkeep never enters it; several crossed thresholds all run at once in index order. | `boss-floor1` |
| F-16 | behavior | `bridge.rs:761-790` | a practice bout "leaves nothing of body, nerve or blade" but advances `fight_count` and `next_episode`, runs `practise_families`, and a kept record may be stored (no death). | duel/leisure practice commitments |
| F-17 | behavior | `anatomy.rs:85-96` | detachment is keyed on the channel's name `"slash"` (string compare), so renaming the channel or adding another edged channel silently changes severing. | `rules.kdl:329` |

## Gaps

- No recorder/restore parity was checked by running (F-09).
- `knowledge`, `perception` and `decide.rs` were inventoried only where they mutate engine state
  (`observe_cue`, `forget_intents`, `react_to_action`, `remember`); the doctrine AI is not a
  transition.
- `a2_battle::work` (cooking, stalking contests) is one entry (`world.bridge.work_bout`); its profile
  semantics were not inventoried.
- Shipped-content reachability of each effect is from a grep of `effect "..."` names; abilities
  reached only through `reaction`, `trigger` or `periodic` blocks were not separated.
