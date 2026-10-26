# Roadmap

**Aincrad2 is the active implementation. Aincrad3 is paused while Goose develops.**
Preserve determinism, subjective information and ordinary game rules as aincrad2 changes.

## Now: the playable slice

[D205](DECISIONS.md#d205--build-the-playable-slice-before-qualifying-at-scale) makes this the next
milestone. Three floors with 200 people already clear in 20 of 20 seeds
([BALANCE](BALANCE.md#open)), which is enough world for a person to play in.

**Done when** a person joins a 200-person realm on floors 1 to 3 of the shipped pack, plays one
character from the Town of Beginnings through hunts, a party and a floor boss (or their death), and
the history page tells that life among the simulated ones. They play under the same rules as everyone
else and can recount a story nobody scripted.

1. **Play it in the text client.** `worldlab play --as` ([protocol §8](protocol.md#8-the-text-client-worldlab-play))
   already drives a character through the shared verbs. Play floors 1 to 3 end to end and fix what
   stops a person: missing information, verbs that cannot be reached, waits that do not end, and fights
   that cannot be followed.
2. **Connect the browser client to a live realm.** Replace the scripted state in `game/` with reads
   and commands through the local gateway and SDK ([OPERATIONS](OPERATIONS.md#local-gateway-and-sdk)).
   The known protocol gaps are listed under [BACKLOG](BACKLOG.md#browser-prototype).
3. **Set the pace for a person.** Choose how fast the realm runs in wall time for the slice, using the
   server's wall pacing, and judge it by playing.

Each step finishes with something to play.

## Later

1. **Progression at 500 and 1,000 people.** Stage B (five floors, 500 people, 18 of 20 seeds by day
   60) clears 9 to 11 of 20; the open pacing question is in [BALANCE](BALANCE.md#open). The method
   is in [TUNING](TUNING.md). A pass obtained mainly by lowering difficulty is not qualification.
2. **Scale to 10,000 players and 100 floors.** [SCALING](SCALING.md) records the limits and the
   order of work, starting with taking the chronicle out of memory.
3. **Depth.** Competing weapon and support builds and tempering; labyrinth and quest graphs; earned
   relationship roles; incidents in written media; local markets; floor-specific travel or
   progression turns. Constraints and content needs are in [CONTENT](CONTENT.md#4-open) and the
   owning subsystem docs.

The longer horizon includes harassment protection and the upgrade-swap scam; authored field and
seasonal events; relationship-band crossings; quest journal and dialogue; emergent culture;
chronicle and snapshot compaction; and realm lifecycle support. A new content DSL needs evidence that
KDL strains; any LLM realization is optional presentation with a template fallback, never authority
over the world.

## Not gating

These do not block the slice or any later step: the release-speed budget (a known red at about
24,000,000 µs against 5,000,000), owner-graded biography packets, memory-audit certificates, freeze
packets and formal verification (retired; Aincrad3 owns the Lean package). Take one up only when a
person playing, or a later step, needs it.

Read lives as well as metrics. Record changes of direction in [DECISIONS](DECISIONS.md). The
[vision](VISION.md) and repository invariants remain the boundary: no human-only causality,
observation-dependent outcomes, manufactured drama or authored outcomes masquerading as emergence.
