# Read-side soundness and life-history markers

Owned implementation: `crates/worldlab/src/marker_mind.rs`.
API: `observe(&balance_markers::Context) -> Result<Vec<serde_json::Value>>`.
It emits 41 exact marker names from `docs/BALANCE-MARKERS.md` for days 7, 14 and
30. Root supplies bands, gate status, batch aggregation and completed-campaign
checkpoint annotations. No simulation state, resolver or content is changed.

## Gate behavior

**Mechanical failures and invariant breaks** uses the existing anomaly detector,
with passive events clipped to the verified checkpoint horizon, plus invariant
validation of the supplied earlier verified snapshots. Episodes crossing the
checkpoint are censored there and their later XP/coins are removed. A complete
passive trace from login is required to report zero failures as observed. A known
failure is reported even if other historical coverage is missing. The details
name the supported checks; passing saved snapshots does not prove every
intermediate causal state.

**Living people who went a day without a decision** reads the new `DecisionMade`
passive records. It retains any interval of at least 1,440 elapsed minutes with
no decision, including an earlier gap followed by resumed activity and a trailing
gap at the horizon. Login, capture and death bound the interval. Each actor is
counted once, including an actor whose gap occurred while alive but who later
died. Gaps after death are excluded. `Context.passive_gate_records` must establish
the new trace-format capability: a new empty capture is observed and detects a
failure, while an old trace without decision records is unobserved. Partial
capture cannot pass the gate.

## Watch readings

Observed where the data permits:

- Living actors at their individual belief limit, including authored capacity
  modifiers; sustained waiting flagged by the existing health policy, once a full
  fourteen-day detection window exists.
- Voluntary intention changes and career changes, normalized by elapsed living
  actor-time; career changes whose recorded reasons cite a shock event; goal
  achievement versus abandonment; career-aligned waking time of completed episodes.
- Earned ways of life and their concentration; the most common five-method run,
  counting each living person once per sequence and requiring a recorded sequence.
- Living holders of another person's deed, living actors with positive fame and
  fame concentration in the ten most famous living actors.
- Living actors who have had a first moment; living actors who finished a quest;
  open-floor quests finished within the first elapsed week, censored at the day read.
- Saved story matches completed by the checkpoint, authored patterns represented,
  and living people cast in at least one such match.

Rows without the required data remain unobserved, including these specific gaps:

- Rejected actions and rejected acts do not identify unique turns with any refusal.
- Intention-duration counters include replacement and abandonment, so they cannot
  identify successful finish alone.
- Current goal state does not preserve every abandoned goal's failure count, and
  commitment phase does not preserve every proposal acceptance on a shared raid call.
- "Visible" temper drift has no authored reading threshold. Nonzero drift counts
  are retained as details rather than mislabeled as a reading.
- The whimsy marker names six flavours; the authored inspiration type currently
  defines only wonder, stillness and delight. First-moment counts by these three
  are retained as details, and echoes are excluded from the journal counts.
- "Weighty" events lack an agreed cutoff in the marker contract.
- Inspiration consumption, quest reward ancestry/use, abandoned quests, complete
  authored-list use/reachability and feast-day participation remain unobserved.
- Snapshot careers, gear and traits do not establish past proposal reasons,
  shock timing, step failure rates, or distant-town fame without the appropriate
  historical evidence.

## Focused checks

Nine inline tests were written before/alongside the implementation. They cover:
historical and trailing no-decision gaps, death censoring, partial capture bounds,
empty new versus legacy capture, observed-zero versus unobserved-zero denominators,
future-event exclusion, malformed past skill learning and censored episode rewards.
The parent performs the shared compiler and focused-test run after the domain
modules are ready, avoiding competing Cargo builds. This component ran no Cargo
command, new campaign, formatter, CI, push or dependency installation.

A text check matched all 41 marker names exactly against the current marker
document; no mismatches were found. Compiler/test results are pending the parent's
combined run and must not be claimed from this text check.
