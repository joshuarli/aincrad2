# Information-boundary findings (lane inv-info, phase P0)

Source registers: `surfaces.json` (field classes), `extraction/info.json` (projectors), `transitions/info.json`
(entry points and the content-access audit). Nothing here was run: every finding is from reading code at the commit
this branch starts from. Each entry is classed `safety` (a leak under a clean noninterference policy; O1 applies) or
`policy-question` (observed behaviour the policy table must either bless or forbid). Nothing was fixed.

## Existing coverage

World side, `crates/sim/src/blindness_tests.rs` (paired worlds, observer's owned `Observation`, borrowed view and
both turns compared at every wake, with a `should_panic` positive control):

- `who_did_an_unnoticed_theft_is_unknown_to_a_bystander`, `..._to_the_victim` (A47)
- `another_persons_purse_is_unknown_to_a_bystander`
- `another_persons_incidents_are_unknown_to_a_bystander`, `another_persons_incidents_after_tellings_...` (A48)
- `another_persons_impressions_are_unknown_...`, `another_persons_presumed_entries_and_answer_counts_...`,
  `another_persons_answer_counts_toward_a_third_party_...` (A50)
- `a_boss_pattern_known_to_someone_the_observer_has_no_relationship_with_...` (two tests), A49 only partly
- `the_event_an_incident_was_learned_at_...`, `the_event_a_belief_was_learned_at_...` (learned-event pointers of own stores)
- `that_a_hearer_found_a_told_fact_wrong_...`, `..._disbelieved_a_told_incident_...`, `..._lost_or_was_told_otherwise_...`
  (A34 partly), `who_else_signed_to_a_call_...`

Battle side: `crates/battle/src/privacy_tests.rs` (blind viewer: berserk offers cannot tell unobserved geometry apart;
malformed cue body), `crates/sim/src/observation.rs:416` (`BattleRequest` keeps no inventory identity of a remote
source), `tide_tests.rs` (tide sign, not its visibility).

Not covered anywhere: any paired world that differs in recorded chronicle events the observer is not party to; any
content mutation (A33/X9); hidden health, cooldown or anatomy of a combatant the viewer cannot see (A33, A36 fixture
uses one species); rendering/tracing on vs off (A37); journal and `ActionOutcome.events` against hidden causes (A35);
server receipts across principals (A44, needs PostgreSQL); the `Failure` oracles in F03.

## Findings

### F01 species, side and names of unseen combatants (policy-question, X8)

`Battle::perceive` assigns `out.species` and `out.side` at `perception.rs:398-399` and the not-visible block at
`:414-418` clears health, life, posture, injuries, gear, flags and slot but not species or side. The projection
`sim/src/observation.rs:23` then returns `kind: pack.species[seen.species].name` and, through `name()` (`:18`), a
person's name for a combatant whose `visible` is `false`. Species also selects body parts and tags read by
`ViewLens` (`perception.rs:452,479,492,509,513`), `sensed_targetable` (`contracts.rs:70`) and doctrine (`decide.rs:105,
107,130,221,223,242`). Membership is gated by `detects` (hearing 1 band, scent 2, tremorsense 0), so the leak is the
species and allegiance of who is audible. Coverage: none (privacy fixture has one species).
Reproducer: two battles, blind viewer, one enemy at band 1 whose species differs but is otherwise equal; the
`CombatView.enemies[i].species` and `BattleOther.kind` differ.

### F02 threat of an unseen attacker (policy-question)

`out.threat` is computed at `perception.rs:419-420` after the clearing block, from the viewer's own damage ledger, so
it survives blindness and shows how much each combatant has hurt the viewer. Arguably felt, not seen; `regard()`
feeds doctrine (`perception.rs:507`). Not in `BattleRequest`. Coverage: none. Reproducer: blind viewer hit by actor 1
vs actor 2 in paired runs; `Perceived.threat` moves for ids the viewer cannot see.

### F03 refusal oracles about boss and floor state (safety)

`World::call_raid` (`social.rs:726-731`) returns `Failure::BossFallen` when the named boss has fallen (and stores the
belief via `learn_fallen`), then `Failure::RouteBarred` when the boss's floor has not opened, then
`NotAllowedHere` for an unsafe or wrong-floor place. The boss id is any valid index; no knowledge of the boss or floor
is required. This is deliberate in the comment ("whoever tries is told so"), but it reads truth on behalf of someone
who holds no belief. INF-07 asks that a reason not reveal hidden phase or target existence. Coverage: none (only
`boss.rs` asserts the failures for own fights). Reproducer: two worlds equal for the actor, one boss fallen / one
floor not opened; the actor submits `Act::AnnounceRaid` for every boss id and compares the `Failure`. Owner may
downgrade to policy-question if the disclosure is intended.

### F04 content reads that carry hidden structure (audit result for X9 / INF-03)

Full table in `transitions/info.json`, ids `info.content.*`. Summary:

- `BossDef.below_hp` and `hp` are never read by decision code. `phases.len()` is read once (`briefing.rs:65`):
  policy-question, it silently drops held beliefs about phases past the true count.
- `BossDef.location` is read without a `knows_location` gate at `guild_works.rs:43` (safety candidate). The leader
  sets `GuildAim::Boss(standing_boss)` with no location check (`guild_works.rs:36`), and any marshal or squad captain
  then orders members to the room's location taken from content. Reproducer: guild with aim `Boss(b)`, marshal whose
  map and beliefs do not hold the room; `Act::GuildOrder{at}` is emitted anyway (`routes.rs:761-764` gates the same
  read on `knows_location`).
- `raid_min_level` is read at 8 sites (permitted as authored ask; not in `Observation`, so external controllers cannot
  reproduce it, see F05).
- `Content.encounter_tables` of the person's own location (`actions.rs:1025`) and the contents of unread shop books
  (`materials.rs:131`) remain policy questions. The recipe table of untaught recipes (`craft.rs:168`,
  `model/craft.rs:46-50`) is documented as a work-out mechanic in `COOKING.md` §5: it is authorized static
  knowledge under INF-03, not a hidden-state leak. The 2026-10-13 real-pack pair changes one book-taught recipe's
  difficulty by one at the observer's work-out threshold, flipping `craft_recipes(untaught)` eligibility while
  Observation, review and full Turn stay equal. The current setup is non-distinguishing at the Turn boundary;
  equality is not a general safety result. A learned-recipe control adds it to ordinary candidates below the
  threshold. A separate isolated loaded-pack fixture starts with equal observations, changes the proficiency-goal
  review plan on that same threshold, installs each resulting plan in mind, then observes the subsequent Turn
  change; post-review observations are measured separately. This exercises one bounded authorized path, not every
  content read. External-controller availability of recipe data remains a distinct F05 parity question.
- The battle pack's `bridge` and `bosses` are never read by perception or decision paths (reads exist only in
  `pack_validation.rs`, `scenario.rs`, `footprint.rs`). `a2-agent` has no dependency on `a2-battle`, so the battle
  pack is reachable only from `Doctrine`.
- `FactKindDef.truth`, `secrecy`, `lie_allowed` are not read by decision code.

Coverage: three of the 30 content reads have paired or focused coverage; the other 27 remain unmapped. The
recipe threshold cases above are bounded examples, not a content-access checker or a general noninterference proof.
Reproducer for other reads in this class: clone `Content`, change the authored value in the clone only (such as an
encounter table group), run `assert_blind_between` with the two content packs.

### F05 native battle input is wider than the external projection (policy-question, INF-09)

`CombatView` carries `tide`, `environment`, `facts`, `patterns`, `me.stats`, `capacities`, `items`, `doctrine`,
`retreat_below`, `potion_below`, `since`, `proficiency`, `weapon_abilities`. `BattleRequest` projects none of them
(`extraction/info.json`, `CombatView.*` and `SelfState.*` rows). Not a leak (own or perceived data) but the "same
subjective fields" claim of `docs/agents.md` does not hold for fights; `tide` is derived from the engine's global
tempo (`perception.rs:308`). Coverage: none for visibility, `tide_tests.rs` for sign.

### F06 dense global identifiers and counters (policy-question, INF-01)

`EventId` is a chronicle index; `ItemId`, `MessageId`, `CommitmentId`, `PostingId`, `MarriageId`, `BatchStatus.batch`,
`EpisodeId`, `SessionOpportunity.id` (one `next_opportunity` counter for every controlled actor,
`runtime/src/lib.rs:131`) and `SessionOpportunity.revision` (the actor's wake generation) are global or
monotone counters. `EventId` pointers cross in `MemoryStatus.event`, `LossStatus.event`, `HandedDown.event`,
`RememberedMeal.event`, `ShockStatus.event`, `AffairSource::*`, `AffairBelief.incident`, `Proposal::Reconcile`,
`GoalOrigin::Event`, `ReasonRef::Event` and `JournalEntry.event`. A gap or a shift discloses how many events,
items or opportunities happened elsewhere. `docs/knowledge-and-social.md` §3 says `learned_event` never reaches a
controller; that holds for beliefs and incidents but not for this class. Coverage: none (the existing tests mutate
state without recording chronicle events). Reproducer: two worlds equal except that an unobserved pair of people
trades an item (one extra recorded event); the observer's next `EventId`, `ItemId` or opportunity id differs.

### F07 journal reasons may cite events the viewer is not party to (safety candidate, unverified)

`World::journal` shows `reasons` for events whose first actor is the viewer (`observation.rs:367`); stored reasons
include causal `ReasonRef::Event` pointers added by `record_with_causes` and `receipt.rs:203`, and
`journal_reason` prints `event N`. Nothing checks that each cited event satisfies `event_known(·, viewer)`.
Reproducer: for every player and every journal entry, assert each `Event(e)` in `reasons` has `event_known(e, viewer)`.

### F08 theft choices list the contents of open homes (policy-question)

`subjective_crime_among` (`crime.rs:441-456`) lists every lot of every dwelling at the location whose tenure is
open, as `TheftTarget::Home` with exact goods and `ItemId`s and who put each there, whether or not the person was
ever inside. Own group store likewise. Coverage: none. Reproducer: add a lot to an open home's store; a non-tenant
bystander's `here.crime.thefts` changes.

### F09 two belief projectors disagree on confidence (policy-question, INF-02/09)

`Beliefs::get` scales stored confidence by the retrieval share (`view.rs:171,242`); `World::belief_status`
(`observation.rs:70`, used for `ActionOutcome.learned`, `verbs.rs:745`) does not. `retained_confidence` is the
stored value in both. The same belief shows two confidences in one `Observation`. Reproducer: a person with
retrieval share below 1000 who learns a belief during an episode; compare `last_outcome.learned[i].confidence` with
`beliefs[j].confidence`.

### F10 exact game head counts (policy-question)

`observe_game` (`life/game.rs:50`) returns the exact head of every in-season game at the location, ungated by
perception or search; `WaterHere.stock` is exact but gated by `knows_water`. Coverage: none.

### F11 shared moment state in a personal journal (policy-question)

`KnownMoment.first_finder` and `.name` are read from global moment state (`life/whimsy.rs:147`), not from the
person's own discovery, and can change after the person found it. Reproducer: another person names a moment the
observer already holds; the observer's `whimsy.moments[i].name` changes with no event they witnessed.

### F12 exact personal numbers of others (policy-question)

`PerceivedPlayer` shows exact `level`, `age`, weapon `ItemId`, `plus` and `durability`
(`observation.rs:146`) and the private nerve-course flag `asked_turnback` (`p.nerve.course.asked_turnback`).
Durability and the flag are not things one sees. Coverage: none. Reproducer: change a bystander's weapon durability
or nerve flag; the observer's `here.players[i]` changes.

### F13 observation depends on state outside the view (policy-question, INF-02/03)

(a) `attended_players` samples strangers with a quota from the curve over the total number of co-located persons
(`observation.rs:119-130`): adding an unseen stranger can change which strangers are shown. (b) `offer_available`
filters offers by `World.storylet_cooldowns` (`observation.rs:374`), which is own consumed-offer history not in the
view. (c) Offers consume the world seed (`storylet.rs:469`). Coverage: crowd attention tests check boundedness and
reproducibility, not equivalence under an added stranger.

### F14 server surface leaks realm-wide counters (policy-question, INF-11)

`Receipt.position`, `Event.id` (`realm:position:ordinal`) and `ProjectionRef.position` carry the global realm
position; `Store::submit` errors "command ingress full" and "realm is paused, recovering, or draining" disclose
realm-wide state; `Store::health` and `publications` take no principal. Grant errors are uniform (good) and
receipts/events are principal-scoped in SQL. Coverage: database tests are ignored and need
`A2_SERVER_TEST_DATABASE`.

### F15 runtime getters are unscoped (policy-question)

`GameSession.world` is `pub`; `GameSession::opportunities()` and `AdvanceResult.decisions/outcomes` span every
actor. The server scopes them (`lib.rs:194-199`, `collect_outcomes`); any other embedder must. Documented as host
duty; no type prevents misuse.

### F16 free-form refusal text (policy-question, INF-07)

`Receipt.reason` and `InputOutcome.result::Err` carry runtime strings, including
`"illegal combat intention: {error:?}"` (Failure debug name) from `encounters.rs:387`. A closed vocabulary would make
INF-07 checkable. `Reject`/`LegalityReason` themselves never reach a controller (external `BattleMove` failures are
`InvalidParams`, `verbs.rs:524-542`) and their target and part reasons restate the perceived view.

## Excluded side channels (every information report lists them)

Wall-clock and scheduling latency, panics and their messages, allocation and memory counters, `DecisionTallies`
(non-causal counters written during decisions, `model/src/instrumentation.rs`), RNG stream consumption order,
encoded size and canonical-JSON byte layout, PostgreSQL timing and lock behaviour, and the telling pack's prose
(not hashed). The `{reasons}` text and journal prose are classified, not excluded.

## Corrections and gaps in the campaign document

- X9's "today" list of content reads is incomplete: it omits `raid_min_level` at `actions.rs:287,363`, `routes.rs:653,
  708`, `social.rs:340`, the unguarded `BossDef.location` at `guild_works.rs:43`, and the encounter-table, recipe and
  book reads of F04.
- X9 lists the battle pack's `bridge` and `bosses` as hidden facts reachable by decision code. Structurally true
  (`Doctrine` holds `&BattlePack`) but no decision path reads them, and `a2-agent` cannot reach the pack at all.
- X8/§4 species and threat lines are accurate (`perception.rs:399`, `:414-420`).
- `battlelab check` does not forbid `a2-agent` or `a2-model` from reaching `a2-battle`, `a2-cardinal` or
  `a2-release`; the `compile_fail` doctest in `agent/src/lib.rs` passes on any compile error.
- The statement in `docs/knowledge-and-social.md` §3 that learned-event pointers never reach a controller is true
  of beliefs and incidents only (F06).
