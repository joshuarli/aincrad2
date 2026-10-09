# Coding-agent campaign: causal social and psychological realism in aincrad2

Implementation, finding closure, exact fixture mapping and executed measurements are recorded in [the 2026-10-09 implementation report](social-psychology/IMPLEMENTATION-2026-10-09.md). The assignment below remains the original requirements.

## Assignment and activation

Implement a bounded, research-informed improvement of aincrad2’s social, societal and psychological systems, using existing primitives wherever possible. Deliver working integrated behavior, authored content, tests, migrations, measurements and updated documentation—not merely a plan, unused schema, or a collection of new meters.

This prompt was prepared from a read-only source audit at `f8f24aa3b3948fd9900d67ab95051a7249f62c66` in `joshuarli/aincrad2` on 8 October 2026, America/Los_Angeles. The audit did not run tests. Treat the findings below as source-anchored starting points to revalidate, not as proof of current failures on a later checkout.

**Scheduling preflight is mandatory.** The inspected `docs/ROADMAP.md` pauses campaign expansion while numeric-domain/semantic simplification and preparation for a Goose port take precedence. Merely attaching or saving this prompt does not override that order. Run this campaign after the owner explicitly activates it in the current work order. If activation is not established, complete only the read-only inventory and report the scheduling blocker; do not perform a port or silently rewrite the active roadmap. Once activated, make ordinary implementation decisions autonomously; do not ask the owner to choose routine types, thresholds or test names.

Do not reset existing work or run a giant parallel rewrite. Inspect live instructions and changes, compare relevant files with the pinned revision, preserve unrelated edits and record which findings are already fixed, changed, confirmed, or still risks.

## Product objective

The simulation must preserve this chain:

**Event → legitimate access/observation → subjective appraisal → belief/affect → feasible decision → action/result → locally learned consequences → bounded persistent history.**

Characters may be mistaken, biased, cruel, generous, frightened, loyal, inconsistent or slow to recover. The engine must not substitute hidden truth, numeric ID order, permanent random afflictions or an intended story for those mechanisms.

The target is believable human agents inside the existing death-game rules, not a clinical diagnosis model or an Earth simulator. Preserve irreversible death, explicit MMO information interfaces, canonical skill-slot/reset mechanics, available friend messaging, no-starvation design and the separation of simulation truth from narration. Do not eliminate risk, adversity, conflict, grief, antisocial behavior or rational reasons to remain safely in town.

## Nonnegotiable engineering contracts

Read live `AGENTS.md`, `docs/VISION.md`, `docs/ROADMAP.md`, relevant architecture, protocol and testing documents before editing. The following summarize the audited constraints; live higher-priority instructions control.

1. Preserve deterministic behavior for a given code/content fingerprint, seed and input log. No wall clock, unkeyed randomness, float simulation math, causal HashMap/HashSet iteration or nondeterministic parallel mutation. Use the repository’s fixed-point helpers, ordered collections and keyed streams. RNG tags remain append-only. Ascending ID remains the final tie-break, after meaningful stable preference/context terms.
2. Native agents read AgentView; external actors receive equivalent observations and use the same Turn/Act/action paths. No direct World/truth lookup from decisions. Resolver access to truth does not authorize revealing that truth to an actor.
3. Reuse persistent intentions, their hysteresis and causal receipt ownership; do not replace the planner with an LLM, a generic utility rewrite or a scripted biography generator.
4. Every new action, event, state field, fact kind and content entry needs its actual producers and consumers, validation, persistence, allocation accounting, UI/projection, explanation and telling coverage. Each newly persistent primitive must have at least two meaningful existing-system consumers, or document why a narrower extension is necessary instead.
5. Keep authoritative state bounded. No all-pairs social matrices, unlimited rumor graphs, full duplicate belief stores, or per-agent copies of world history. Add a size note and account for all dynamic allocations in the current memory gate.
6. Use current canonical calibration/content conventions: global coefficients belong in the repository’s canonical calibration mechanism; authored meanings and creature/setting-specific policy remain content. Do not scatter scientific-looking constants across Rust or hard-code paper-derived population percentages.
7. Version affected protocol/pack/snapshot formats and fingerprints. Unknown legacy event origin, intent or observation time stays explicitly unknown; never fabricate provenance from receipt time. Migrate supported records explicitly or reject incompatible formats safely. Do not reinterpret old positional IDs as new semantic categories.
8. Maintain a2-battle as the combat resolver and the bridge as the integration boundary. Psychological episodes must not receive duplicate permanent outcomes from world and battle paths. Do not use this campaign to launch the separate anatomy overhaul.
9. Preserve private episode information. An event participant, named third party, witness, recipient and omniscient reader are distinct roles.
10. Do not claim test, performance, balance or scientific-validation success without recorded commands and results. Discover exact current CLI flags/targets from the repository rather than inventing them.

## Research contract

Use the reference register at the end. These papers constrain abstractions; they do not supply validated permille constants for Aincrad. Distinguish empirical findings, reviews, theoretical frameworks and engineering choices. Do not treat every theory as consensus or every empirical sample as a universal population.

Operational principles:

- Stable dispositions coexist with situational variation. Preserve the existing six authored traits, but do not present them as a psychometrically validated personality inventory. [R03]
- Responses to adversity are heterogeneous; acute disruption, recovery and enduring difficulty differ. A severe single event can matter permanently, but a stress crossing does not require a permanent trait. [R06, R07]
- Memory accessibility, encoding, retention and confidence differ. A temporary impairment is not necessarily deletion of learned knowledge. [R08]
- Support must address a particular demand and be available through actual people/resources. The provider and recipient need not get identical outcomes. [R09]
- Grief need not follow fixed stages, and productive activity or a memorial does not prove loss has disappeared. Use the dual-process model as a lens, not a mandatory schedule. [R10]
- Emotion regulation depends on context; a 2025 person-specific framework is informative but still conceptual. Do not turn it into a universal coping algorithm. [R04, R05]
- Accuracy, perceived competence, integrity, attachment and willingness to risk vulnerability differ. A bad outcome does not establish bad intent. [R12, R13]
- Repetition can influence perceived truth. Do not “fix” realism by making every actor a perfect Bayesian or granting perfect provenance detection. [R14, R15]
- Weak ties, conditional participation, norms and institutions can change collective action. Costly punishment can support cooperation or undermine it, depending on context. [R16–R20]
- Perceived legitimacy is not affection, rewards or fear. Shared danger can enable help as well as fragmentation. [R21–R23]
- Motivation is not exhausted by greed/advancement, and human attraction is not universally different-gender. Do not infer attraction, integrity or competence from protected demographic categories. [R24, R25]
- Validation must separate code correctness, model behavior and real-world generalizability. [R01, R02, R26]

## Required implementation contracts

### 1. Evidence identity, validity and audience

Extend the current typed fact/receipt/source machinery rather than implementing free-form propositions or a theorem prover. Support:

- unique receipt identity for idempotent delivery;
- topic/value plus the relevant observation/asserted-valid/received times;
- acquisition route and immediate source;
- bounded competing/supporting evidence;
- explicit authoritative-interface versus observation/estimate/testimony/opinion semantics;
- audience and source-recognition limits.

Keep **auditor lineage** and **known lineage** separate. The auditor may know that three rumors have one origin. An actor may only use that fact when its view has grounds to know it. A re-delivered identical receipt must be a no-op. A genuinely new repetition may influence a separately bounded familiarity/bias term, but recognized duplicates must not become independent evidence by arithmetic accident. A copied claim whose origin is unknown may still fool an actor.

A later correct observation can update what is believed without declaring the original teller deceptive. Belief revision must consider known validity/change and the nature of the source. Do not use a midnight boundary as the principal truth criterion. For opinions, never consult a nonexistent objective truth.

Immediately fix crime witness teaching: observing one act may teach that act or a personal lower-bound summary, not the perpetrator’s hidden cumulative lifetime total. Audit all similar deed-count exporters. Preserve explicit access to public authoritative registries when the fiction supplies it.

### 2. Attribution and relational judgment

Construct appraisal from available information: goal/bond relevance, perceived threat/loss, control, expectation and warranted responsibility. Keep these terms small and usually derived. An actor’s inferred intention can be wrong; it cannot read another actor’s true mental state.

Extend existing directed ties with the minimum used competence/reliability domains and integrity evidence. Reuse fact aspects or compact summaries if they avoid redundant state. Preserve affection, familiarity and respect rather than re-adding them.

Remove the universal maximum-loyalty zeroing of negative rule-based trust changes. Loyalty may bias interpretation, encourage repair, raise the cost of leaving or sustain affection. Strong warranted evidence must remain capable of changing trust. Do not replace the zero with an unexplained minimum-loss constant and call the model finished.

Preserve a few exact unresolved-event/commitment anchors plus bounded aggregated routine history. Four vivid memories must not make all routine reliability or active debts causally irrelevant. A summary must not be narrated as an invented specific event.

Make apologies, explanations, restitution, forgiveness, reconciliation and recovered trust distinct possible transitions. Reconciliation must identify the particular incident and each participant’s judgment. Accepting a conversation is not agreeing that every accusation is resolved.

### 3. Psychological state and recovery

Replace the automatic permanent-mark crossing semantics with an explicit lifecycle. Keep acute activation/impairment distinct from accumulated burden and long-lived adaptations. Reuse fatigue, conditions, leisure and existing exposure/reprieve timing where possible. Define onset, ongoing effect, review/recovery and recurrence rules; support both persistent and recovering outcomes without preassigning a trajectory class to every person.

Remove generic mark-count penalties. A positive held outcome must not reduce coping capacity solely because it occupies the marks vector. Persistent changes must have their own defined functional effect, not a syndrome-collection bonus for selecting a fresh mark.

Remove arbitrary LoseSkill deletion. A contextual retrieval/performance impairment may reduce current success or willingness; it must not erase whichever proficiency happens to be second in an ordered map. Preserve the separate voluntary MMO skill-slot/reset rule.

Remove the extra stress-drink leap to the next tolerance/dependence threshold. Use the same dose/exposure/history semantics as equivalent ordinary use. Separate intoxication, short-term relief, subsequent costs and longer-term adaptation; define any avatar-physiology boundary. Do not build a clinical drug model or import diagnostic rates.

Do not route a stress roll directly into unowned social consequences such as abandoning all housing/groups, breaking the first pending promise or selecting the first local person for a quarrel. For involuntary impairment, apply only the justified capacity effect. For intentional social behavior, produce a contextual choice through shared action/resolver semantics, with reasons, feasibility and consequences. Existing genuine emergency reactions remain possible.

Fear associations must come from perceived cues, beliefs or a remembered episode, not an unseen member of an encounter table. Distinguish perceived uncertainty from actual danger. A mistaken rumor can legitimately cause fear; a secret content edit cannot do so without changing accessible cues.

### 4. Loss and support

Replace the single universal mourning completion rule with a bounded loss-specific record. Identify the deceased, when/how the loss became known, relevant bond/dependency and current consequences. Support multiple relevant losses without unbounded storage; compact older background burden without confusing identities.

A wake can supply recognition, company or practical support and reduce some acute distress. It must not set all guests’ grief about all deaths to zero. Return to work, enjoyment, remembrance and grief can coexist.

Use support episodes over existing verbs: listening/confiding, material aid, escort, teaching, shelter, treatment and ritual. Specify the target need, request/consent, provider availability, actual action and differentiated outcome. Allow unsuitable advice, refusal, helpful practical intervention or mutual benefit; do not force either equal relief or a universal caregiver penalty. Give actors a feasible chance to choose help and refusal without a hidden mood manipulation action.

### 5. Networks, motivation and communication

Keep the planner and its persistent goals. Add situation/domain-conditioned confidence and opportunity terms where the existing generic traits overgeneralize. Use existing skills, beliefs, career considerations, household ties and interests; do not regress current smith motivation into an old greed-only specification. Preserve valid goals and commitments through role changes where their purpose still exists.

Re-enable bounded automatic knowledge exchange only after the evidence/audience work passes. The baseline has gossip-facts=0 and therefore cannot demonstrate ordinary automatic rumor diffusion. Select relevant topics and recipients using actual contact, known ties, communication permissions, availability and cost; no global gossip broadcast. Explicit Tell, guides and paid information must use the same contracts.

Preserve weak professional/acquaintance ties when causally important, not only friendship. Correct persistent ID-based favoritism with meaningful stable preference/context terms before the final deterministic ID tie-break. Use a small set of overlapping identifications where necessary for household, craft, raid and shared-fate decisions. Social identification must not silently create inventory or command privileges.

### 6. Institutions, public goods and material alternatives

Reuse GuildRule, meetings, officers, membership, standings, commitments, works and ledgers. Make the consequences of leadership contests charter-dependent and actor-owned. Stop unconditional expulsion of unsuccessful challengers. A punitive institution remains possible through an explicit rule or modeled coercion, not an implicit universal default.

Separate legitimate authority, personal regard, dependency and credible coercion in decision explanations. Derive terms from existing evidence/resources where possible. A person can dislike an officeholder but accept the process; comply from fear without granting legitimacy; or stay because the only known bed/care/working equipment is controlled by the group.

Add only the norms needed by actual actions. Separate the actor’s endorsement, perceived approval and observed conduct. Specify audience, scope, jurisdiction and enforcement rights. A rule violation is not necessarily physically impossible: distinguish MMO-enforced permission boundaries from social norms that can be violated. Wrongful punishment or coercion may occur through existing feasible actions and should be recorded as such rather than described as automatically lawful.

Collective participation should consider known credible pledges, contribution capacity, expected benefit/burden distribution, history and enforcement. Reuse the existing treasury, duties and facilities. No new macroeconomic simulator is authorized. Do not equate inability to contribute with intentional free-riding; do not make punishment always increase cohesion.

Compute outside options from known reachable beds, care, craftspeople, equipment and relationships. Do not grant knowledge of secret alternatives. Use this in exit/voice/bargaining/work choices without changing personalities to manufacture compliance or refusal.

### 7. Romance and relationship agreements

Retain both-participants-adult eligibility and episode-specific consent. Consent must remain revocable and refusal is not automatically a broken-duty offense. Preserve the current privacy distinction between named third parties and actual recipients.

Remove different-gender equality checks as a universal human-psychology rule. Represent the minimum needed preferences/attraction, bond/agreement and current willingness separately. Use partner-neutral internal roles/narration where required. If the active owner explicitly limits the setting’s relationship forms, document that as a setting rule rather than claiming scientific necessity; do not infer orientation or interest from gender alone.

Fidelity and guilt must refer to the actual authored agreement and the actor’s endorsement; discovery and partner response follow information access. This campaign need not implement every relationship form. It must avoid silently making a private breach globally known or allowing one reconciliation to forgive all unrelated harms.

## Finding-by-finding closure register

For each finding below, create a reproduction or explicit behavioral test, then link the implementation and test results in the final campaign report. “Already fixed” requires a current code anchor and a passing regression. “Risk not reproduced” requires the tested boundary and result. Proposed extensions require working consumers or an explicit scope decision, not a false bug claim.

- **E01 (P0; Confirmed mechanism): Repeated claims become corroboration.** An exact duplicate receipt changes no state. A recognized copied claim is not a second independent observation. Unknown common origins are not magically exposed to the recipient. Source anchors: [C04, C05, C14].
- **E02 (P0; Confirmed mechanism): Being wrong becomes betrayal.** A changed vendor price does not by itself produce dishonesty evidence. A knowingly fabricated claim can support a different judgment when the listener has warrant. Source anchors: [C05].
- **E03 (P1; Confirmed representation limitation): Freshness and contradiction collapse time and alternatives.** A known later official revision can supersede an earlier observation without midnight changing the rule; an old report delivered now is not automatically fresh. Source anchors: [C04, C05, C18].
- **E04 (P1; Modeling boundary requiring classification): Direct perception is treated as certainty.** Looking at a vendor board gives its actual price. Entering an unfamiliar area does not reveal hidden encounter frequencies unless an explicit system interface provides them. Source anchors: [C05, C18].
- **E05 (P0; Confirmed information leak): A witness learns hidden lifetime criminal history.** Changing the number of earlier secret thefts leaves a first-time witness’s new knowledge unchanged. Source anchors: [C12].
- **E06 (P0; Cross-system regression risk): Visibility protections are specialized rather than a universal event contract.** A named absent lover, hidden witness or remote guild member receives no private information merely because an event references them. Source anchors: [C10, C12, C04].
- **P01 (P0; Confirmed mechanism): Ordinary stress crossings award permanent personality damage.** Low-level repeated stress does not inevitably collect permanent syndromes; severe episodes can still have persistent consequences with recorded reasons. Source anchors: [C07, C08].
- **P02 (P0; Confirmed mechanism): Successful coping marks also increase later failure pressure.** Adding an otherwise beneficial held mark does not lower coping capacity unless its definition explicitly includes a justified tradeoff. Source anchors: [C07, C08].
- **P03 (P0; Confirmed mechanism): A breakdown deletes an arbitrary learned skill.** A stress episode never removes the second skill solely due to ID order. Recovery restores temporary access without recreating lost progress. Source anchors: [C07].
- **P04 (P1; Confirmed mechanism): Stress drinking skips exposure history.** One stress-triggered use has no extra threshold jump compared with an otherwise identical use; history can still make a marginal exposure consequential. Source anchors: [C07, C19].
- **P05 (P0; Confirmed mechanism): A wake ends everyone’s mourning.** A wake for A does not end grief for B. Returning to work does not prove grief ended; remembering a loss does not automatically disable functioning. Source anchors: [C07, C09].
- **P06 (P1; Confirmed mechanism): Temporary strain causes permanent fact deletion.** A transient capacity penalty need not permanently erase established information; returning accessibility never reconstructs exact details already legitimately compacted away. Source anchors: [C05, C07, C08].
- **P07 (P1; Confirmed mechanism): Stress chooses arbitrary social victims and mirrored effects.** An uninvolved low-ID bystander is not systematically selected over the actual perceived provoker. The recipient may forgive, withdraw or resent independently. Source anchors: [C07].
- **P08 (P1; Confirmed mechanism): Confiding is an equal two-person repair spell.** The distressed recipient can benefit while the helper incurs time/fatigue or gains meaning. A refusal does not automatically constitute betrayal. Source anchors: [C07, C19].
- **P09 (P1; Design limitation): Traits operate too much like general-purpose behavioral causes.** A cautious expert may accept a well-prepared familiar task while declining an unfamiliar one. A career change need not erase an independently valid promise or personal goal. Source anchors: [C13, C15, C16, C17].
- **P10 (P1; Information-boundary risk): Fear eligibility can depend on unseen encounter content.** Changing an unobserved encounter-table creature does not change which creature the actor claims to fear; a believed rumor can still do so. Source anchors: [C07].
- **S01 (P1; Representation limitation): Trust is not sufficiently domain-specific.** A failed difficult repair can reduce estimated competence without automatically proving dishonesty; warm company does not automatically establish medical or tactical expertise. Source anchors: [C04, C06].
- **S02 (P0; Confirmed mechanism): Maximum loyalty suppresses all rule-based trust losses.** A highly loyal person can remain attached while recognizing deliberate betrayal and reducing trust. Test endpoints and repeated strong evidence. Source anchors: [C06].
- **S03 (P1; Bounded-memory design limitation): Four vivid memories can crowd out a relationship’s useful history.** Many mild fulfilled promises remain meaningful after four dramatic events. Compaction does not erase a live obligation or invent its exact historical details. Source anchors: [C04, C06, C20].
- **S04 (P1; Confirmed content setting): Automatic gossip is disabled.** Two clusters linked by a communicating acquaintance can exchange relevant news; disconnected clusters cannot without another permitted communication route. Source anchors: [C14, C17].
- **S05 (P1; Selection and validation risk): Stable tie-breaking can become stable social favoritism.** Across identity-permuted matched populations, low numeric IDs do not consistently monopolize care, announcements, partners or blame. Source anchors: [C06, C07, C17].
- **S06 (P2; Proposed extension, not a reproduced defect): Cross-cutting identity and shared fate need an explicit route into decisions.** A known rival can still cooperate in a rescue under shared-fate cues. Group favoritism does not automatically authorize attacking outsiders. Source anchors: [C04, C11, C19].
- **I01 (P0; Confirmed institutional mechanism): Losing an election automatically means expulsion.** The same failed challenge produces different legitimate consequences under tolerant and punitive charters; no unowned expulsion occurs. Source anchors: [C11].
- **I02 (P1; Representation limitation): Standing blends benefits with personal regard but not the full meaning of legitimacy.** A disliked leader can retain procedural legitimacy; a feared or indispensable leader need not be liked. Agents can express different reasons for the same compliance. Source anchors: [C11, C19].
- **I03 (P1; Proposed institutional extension): Norms need audiences, expectations and scope.** A guild-approved withdrawal can be condemned by a rival audience without the engine choosing one universal moral reputation. A belief about approval can be wrong. Source anchors: [C04, C06, C11, C12].
- **I04 (P1; Proposed extension using existing resources): Cooperation needs assurance, fairness and feasible contribution.** A member can join when enough credible support is pledged. Inability to pay is not automatically intentional free-riding. Punishment can incur costs, retaliation and legitimacy loss. Source anchors: [C11, C19].
- **I05 (P1; Proposed structural extension): Opportunity and dependency should explain work and membership.** Offering a credible reachable alternative can change exit or bargaining without changing personality. A secret alternative has no effect before it becomes known. Source anchors: [C11, C15, C19].
- **I06 (P1; Confirmed dependency; economic interpretation requires verification): A seller’s private knowledge changes the NPC’s quote.** With the buyer, visible item and channel unchanged, secretly changing only the seller’s knowledge does not alter the buyer’s offer. Choosing a fence can legitimately change terms. Source anchors: [C12].
- **R01 (P1; Confirmed eligibility restriction): Romance hard-codes different-gender eligibility.** Mutually interested consenting adults are not rejected merely by a gender equality check. A mismatched or uninterested person can decline regardless of a high friendship score. Source anchors: [C10].
- **R02 (P1; Confirmed mechanism): Reconciliation grants blanket forgiveness.** Reconciling over one incident does not erase unrelated claims. A person may resume contact while still distrusting, or forgive without resuming the bond. Source anchors: [C10].
- **R03 (P1; Authored norm treated as universal): Fidelity and guilt use a single assumed relationship rule.** A private breach does not reveal itself to an absent partner. Conflicting expectations can create hurt without the engine inventing a universally shared norm. Source anchors: [C10].
- **V01 (P0; Confirmed documentation drift): Some specifications no longer match shipped content.** Generated contract inventory agrees with the compiled pack for capacities, channels, thresholds and career eligibility. Historical measurements remain labeled historical. Source anchors: [C03, C14, C15, C17, C18].
- **V02 (P0; Integration and validation requirement): Psychological plausibility is not established by passing unit tests.** Every claimed result has exact code/content/seed/command provenance. No full-pass, performance or scientific-validation claim appears without its corresponding measurement. Source anchors: [C01, C03, C13, C20].

## Work packages and deliverables

Work in reviewable vertical changesets with a green targeted suite at each step. Do not simultaneously mutate the same belief/state schema in unrelated branches.

**Package 0 — Preflight and characterization.** Record live SHA, dirty state and fingerprints. Resolve active instructions. Map every writer/reader of belief confidence, sources, reputation, stress, marks, mourning, trust, privacy, guild standing and sanctions. Reconcile content and docs, notably the documented 160-belief limit versus shipped 480. Create characterization tests without presenting the old behavior as the desired final contract. Capture a current authorized world baseline and size/performance baseline.

**Package 1 — Evidence and subjective projection.** Deliver receipt identity, validity/access policies, copied-support handling, crime-history correction and observation contracts. Integrate Tell, guides, paid knowledge, crime, relationships and relevant bridge exports. Add noninterference and duplicate-delivery tests before enabling gossip.

**Package 2 — Appraisal and relationship evidence.** Deliver warranted blame, domain-specific reliability, loyalty correction, bounded relationship summaries and targeted repair. Migrate all affected writers; do not leave one subsystem writing the obsolete scalar semantics unnoticed.

**Package 3 — Psychological lifecycle and care.** Deliver temporary/persistent separation, recovery, loss records, support roles, dose-consistent habits, contextual fear and removal of arbitrary destructive outcomes. Ensure battle/world integration cannot award the same consequence twice. Migrate authored nerve entries and UI/telling; do not leave old permanent-outcome content as the default active path.

**Package 4 — Communication and opportunity.** Deliver bounded live information exchange, meaningful partner selection, relevant weak ties and domain/opportunity terms in the existing planner. Qualify information dynamics with gossip both disabled and enabled; explain the performance cost.

**Package 5 — Institutional agency.** Deliver charter-scoped consequences, legitimate versus coercive authority, context-specific norm expectations, conditional contribution and known outside options using existing resources. Add contrasting institution fixtures, not a single idealized cooperative guild.

**Package 6 — Relationship semantics.** Deliver preferences and adult-consent eligibility, scoped agreements and partial repair. Preserve all privacy/consent tests and update schema/narration as required.

**Package 7 — Qualification and documentation.** Complete migration, memory accounting, determinism, external/native parity, narration and held-out world experiments. Remove transitional dead code. Explain remaining intentionally authored departures from human realism.

Suggested final repository artifacts, with names adapted to current convention: a campaign design/rationale document; a finding closure register; an ODD-style model summary covering entities, scheduling, information, stochasticity, initialization and evaluation; a test/experiment report with commands, seeds, fingerprints and actual results; and updated relevant existing docs. Do not create redundant parallel specifications when an existing document is the proper home.

## Exact regression suite

Implement at least the following independently identifiable fixtures, using current test conventions. Fixture names here describe semantics; they are not claims that these tests already exist.

1. Exact duplicate Tell/receipt leaves state unchanged.
2. Recognized same-origin relays do not count as independent observations.
3. Hidden shared origin is not visible to an uninformed recipient.
4. Changed-world stale report updates accuracy without automatic dishonesty.
5. Known fabrication with available warrant can produce a different blame judgment.
6. Official known revision works before and after midnight with the same semantics.
7. A first theft witness learns no hidden previous theft count.
8. An absent person named in a private event learns nothing without delivery.
9. Buyer quote is invariant to seller-only hidden knowledge unless transaction channel/offer legitimately changes.
10. Maximum loyalty permits evidence-driven loss of trust while attachment may remain.
11. Difficult-task failure does not automatically imply fraud.
12. Routine fulfilled promises remain represented after vivid-memory compaction.
13. Live debt/dispute/loss anchors survive allowable relationship and belief compaction.
14. Low acute stress can resolve without a permanent trait.
15. A positive held mark does not worsen coping only by increasing marks.len().
16. A severe episode may have enduring effects; the model does not ban that possibility.
17. Stress does not delete the second proficiency or bypass canonical skill-reset rules.
18. Temporary retrieval impairment and retained knowledge are distinguishable.
19. Equivalent ordinary and stress-triggered substance exposures have no extra threshold jump.
20. Wake for A does not clear loss B, and returning to work does not mark either fully resolved.
21. Support recipient and provider can have different effects and costs; refusal is valid.
22. A stress social action targets a contextually relevant person rather than first ID by default.
23. Changing an unseen encounter-table creature cannot create a specific acquired fear.
24. Equivalent continuous exposure divided into scheduler slices yields equivalent accumulated state.
25. Multiple distinct episodes and intervening recovery remain capable of differing from one uninterrupted episode.
26. World/battle boundary produces each adaptation/learning consequence once and preserves recovery state.
27. A failed challenger remains in a tolerant charter, while a punitive charter uses an explicit consequence.
28. Jurisdiction, authorization and physical feasibility are distinct from private endorsement.
29. A disliked legitimate leader, feared illegitimate leader and materially indispensable leader yield distinguishable reasons.
30. Credible known pledges can change participation while secret pledges cannot.
31. Inability to pay and deliberate noncontribution are distinguished when evidence allows; not through mind-reading.
32. Punishment can carry material/reputational/retaliatory costs, not only cooperation bonuses.
33. A known feasible outside option can change exit without changing traits; an unknown option cannot.
34. Cross-cluster relevant information can travel through an available weak tie, not an inaccessible one.
35. Overlapping social identity affects relevant choices without granting extra guild rights.
36. Mutually willing adults are not rejected by an unqualified same-gender check; unavailable or uninterested partners may refuse.
37. Romantic consent is revocable, private information stays private, and refusal is not automatic default liability.
38. Reconciliation concerns a specified incident and can be asymmetric or partial.
39. Save/restore preserves relevant evidence, loss, adaptation and institution state; incompatible legacy data is handled explicitly.
40. Native/external observation equivalence, deterministic replay, audience-specific narration and bounded-allocation checks hold.

Do not make every psychological test expect a single universal human outcome. Exact tests apply to engineering contracts and carefully specified fixture conditions. For probabilistic behavioral responses, test controlled counterfactual distributions with the fixed seed set and appropriate tolerances, while preserving exact reproducibility within each run.

## Behavioral experiments and gates

First run focused tests in touched modules. This campaign has a specific integration risk across serialized state, protocol projection, content compilation, battle/world transfer and event narration; after targeted gates are green, execute the repository’s applicable full integration/determinism/content/telling checks under the active work order. Use the current Makefile and CLI to determine exact commands. Do not run formatting or unrelated cleanup campaigns contrary to AGENTS.md.

For world behavior, use paired baseline/candidate seeds at the currently authorized scale. The inspected roadmap uses three-floor/200-player screening before larger 500/1,000-player qualification, with wider fresh-seed gates; re-read current values rather than copying a historical target blindly. A single seed is a smoke test, not qualification. Keep a held-out set untouched until the candidate is frozen.

Measure mechanisms as well as outcomes: exposure-conditioned adaptation rates, impairment duration/recovery, loss-specific support, source inflation, correction uptake, attribution categories, trust-domain divergence, privacy violations, weak-tie information reach, provider burden, isolation, contribution/burden distribution, expulsion reasons, known exit options, deaths, functioning society and boss progression. Report denominators and distinguish living-agent snapshots from full-cohort trajectories.

Run ablations and sensitivity tests on the small number of most important new parameters. Compare, for example, known-provenance recognition on/off, context-aware appraisal versus baseline, practical support availability, and tolerant versus punitive charters. Behavioral improvements should not depend on one exquisitely tuned seed. Do not fit hidden outcome quotas for marriage, trauma, betrayal, crime, occupations or successful clear rates and call that realism.

Measure per-agent/whole-world memory, runtime and decision cost with the same toolchain/environment. Never invent a performance bound from asymptotic reasoning alone. New state must have explicit capacities and overflow/compaction behavior; tests should force those limits.

## Completion report

Finish with the implemented behavior and relevant commits/diff, the 33-finding closure table, exact test/experiment commands and results, code/content fingerprints and seeds, migration behavior, memory/runtime changes, revised documentation and remaining uncertainties.

A feature is not complete because its type exists, a scenario reads well, or tests merely assert implementation details. It is complete only when authored live paths use it, all relevant consumers obey the contract, explanatory output is truthful, persistence works and the applicable gates have actually been run.

If an environmental or scheduling blocker prevents full completion, leave a coherent tested checkpoint and list what was executed, what remains and why. Do not label a source audit as an executed regression, a passing test suite as empirical psychological validity, or a historical measurement as a current result.

## Deliberate exclusions

No Goose port or numeric-domain overhaul under this prompt; no canonical LLM actor; no full psychiatry/neurochemistry/sexuality/economy simulator; no forced prosocial society; no demographic essentialism; no compulsory grief stages or sanity meter; no omniscient blame or provenance detector; no automatic equation of mental distress with violence; no arbitrary new survival need; no unbounded actor history; no changes to unrelated battle anatomy or cooking campaigns.

## Code anchors at the audited revision

- **C01** [AGENTS.md](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/AGENTS.md) — Architecture, determinism, testing, authoring and protocol constraints.
- **C02** [docs/VISION.md](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/docs/VISION.md) — Death-game premises, subjective agency, no starvation, causal rather than scripted outcomes.
- **C03** [docs/ROADMAP.md](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/docs/ROADMAP.md) — Current campaign pause and numeric-domain/Goose sequencing; qualification stages.
- **C04** [crates/model/src/state.rs](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/model/src/state.rs) — Belief, Source, Relationship, Memory and event data shapes.
- **C05** [crates/sim/src/social.rs#L25-L155](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/social.rs#L25-L155) — Belief compaction, reinforcement, contradiction and misinformation attribution.
- **C06** [crates/sim/src/social.rs#L245-L325](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/social.rs#L245-L325) — Communication, relationship retention, trust/affinity changes and memory.
- **C07** [crates/sim/src/life/nerve.rs#L1-L173](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/life/nerve.rs#L1-L173) — Stress crossings, mark selection, arbitrary outcomes, confiding and wakes.
- **C08** [content/rules/world/nerve.kdl#L1-L160](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/content/rules/world/nerve.kdl#L1-L160) — Shipped thresholds, permanent marks, mark penalty and relief parameters.
- **C09** [crates/sim/src/life/leisure.rs#L1-L145](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/life/leisure.rs#L1-L145) — Existing leisure, lifestyle, social company and global mourning timer.
- **C10** [crates/sim/src/relationships.rs#L1-L210](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/relationships.rs#L1-L210) — Episode consent, privacy, gender restriction, fidelity and reconciliation.
- **C11** [crates/sim/src/guild_politics.rs#L1-L175](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/guild_politics.rs#L1-L175) — Standing components, constitutions, leadership contests and automatic expulsion.
- **C12** [crates/sim/src/crime.rs#L1-L175](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/crime.rs#L1-L175) — Testimony versus objective ledger, witness teaching, robbery and stolen-goods pricing.
- **C13** [crates/sim/src/mind.rs](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/mind.rs) — Persistent goals, plans and plan-owned causal receipt.
- **C14** [content/rules/world/tuning.kdl#L1-L155](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/content/rules/world/tuning.kdl#L1-L155) — Current belief limit 480, relationship limit 64, gossip disabled, fixed-point policies.
- **C15** [content/rules/world/careers.kdl](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/content/rules/world/careers.kdl) — Current career considerations, including smith interest/experience/independence.
- **C16** [content/rules/world/considerations.kdl#L1-L135](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/content/rules/world/considerations.kdl#L1-L135) — Trait, cost, opportunity and capability considerations.
- **C17** [docs/agents.md](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/docs/agents.md) — Decision, goal, career and commitment specifications; some details require reconciliation with current content.
- **C18** [docs/knowledge-and-social.md#L1-L220](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/docs/knowledge-and-social.md#L1-L220) — Knowledge contracts and merger specification; contains outdated belief-limit documentation.
- **C19** [crates/sim/src/life.rs](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/life.rs) — Existing household, care, medicine, crafting and resource subsystems.
- **C20** [crates/sim/src/memory.rs](https://github.com/joshuarli/aincrad2/blob/f8f24aa3b3948fd9900d67ab95051a7249f62c66/crates/sim/src/memory.rs) — Resident allocation accounting, not a psychological memory module.

## Research references

- **R01** Henrich, J., Heine, S. J., & Norenzayan, A. (2010). The weirdest people in the world? Behavioral and Brain Sciences, 33, 61–83. DOI: [10.1017/S0140525X0999152X](https://doi.org/10.1017/S0140525X0999152X). Review/generalizability critique. Do not treat a convenience sample as a universal human prior.

- **R02** Open Science Collaboration (2015). Estimating the reproducibility of psychological science. Science, 349, aac4716. DOI: [10.1126/science.aac4716](https://doi.org/10.1126/science.aac4716). Coordinated replication. Distinguish a plausible theoretical mechanism from a validated parameterization.

- **R03** Fleeson, W. (2001). Toward a structure- and process-integrated view of personality: Traits as density distributions of states. Journal of Personality and Social Psychology, 80, 1011–1027. DOI: [10.1037/0022-3514.80.6.1011](https://doi.org/10.1037/0022-3514.80.6.1011). Experience-sampling studies. Stable individual tendencies coexist with substantial within-person behavioral variation.

- **R04** Gross, J. J. (2015). Emotion regulation: Current status and future prospects. Psychological Inquiry, 26, 1–26. DOI: [10.1080/1047840X.2014.940781](https://doi.org/10.1080/1047840X.2014.940781). Integrative review/framework. Separate emotional response from the selection and implementation of regulation.

- **R05** Kaur, K., Lohani, M., Williams, P., & Asnaani, A. (2025). A person-specific emotion regulation flexibility framework: Taking an integrative approach. Emotion Review, 17, 229–246. DOI: [10.1177/17540739251323517](https://doi.org/10.1177/17540739251323517). Recent conceptual synthesis, not a settled causal law. Strategy effectiveness depends on person, goal and context.

- **R06** Bonanno, G. A. (2004). Loss, trauma, and human resilience: Have we underestimated the human capacity to thrive after extremely aversive events? American Psychologist, 59, 20–28. DOI: [10.1037/0003-066X.59.1.20](https://doi.org/10.1037/0003-066X.59.1.20). Review. Resilience and recovery are distinct possibilities; adversity need not produce enduring disorder.

- **R07** Galatzer-Levy, I. R., Huang, S. H., & Bonanno, G. A. (2018). Trajectories of resilience and dysfunction following potential trauma: A review and statistical evaluation. Clinical Psychology Review, 63, 41–55. DOI: [10.1016/j.cpr.2018.05.008](https://doi.org/10.1016/j.cpr.2018.05.008). Review/statistical evaluation. Preserve heterogeneous trajectories; do not copy population prevalence into a fictional death game.

- **R08** Shields, G. S., Sazma, M. A., McCullough, A. M., & Yonelinas, A. P. (2017). The effects of acute stress on episodic memory: A meta-analysis and integrative review. Psychological Bulletin, 143, 636–675. DOI: [10.1037/bul0000100](https://doi.org/10.1037/bul0000100). Meta-analysis. Stress effects depend on memory phase and context, not a universal permanent capacity deletion.

- **R09** Cohen, S., & Wills, T. A. (1985). Stress, social support, and the buffering hypothesis. Psychological Bulletin, 98, 310–357. DOI: [10.1037/0033-2909.98.2.310](https://doi.org/10.1037/0033-2909.98.2.310). Review. Distinguish social network availability from support functions matched to demands.

- **R10** Stroebe, M., & Schut, H. (1999). The dual process model of coping with bereavement: Rationale and description. Death Studies, 23, 197–224. DOI: [10.1080/074811899201046](https://doi.org/10.1080/074811899201046). Theoretical model. Loss-oriented and restoration-oriented activity can alternate; no mandatory stage script.

- **R11** Koob, G. F., & Volkow, N. D. (2016). Neurobiology of addiction: A neurocircuitry analysis. The Lancet Psychiatry, 3, 760–773. DOI: [10.1016/S2215-0366(16)00104-8](https://doi.org/10.1016/S2215-0366(16)00104-8). Review/framework. Separate acute use, repeated-use adaptation and dependence; not a complete social theory of addiction.

- **R12** Mayer, R. C., Davis, J. H., & Schoorman, F. D. (1995). An integrative model of organizational trust. Academy of Management Review, 20, 709–734. DOI: [10.5465/amr.1995.9508080335](https://doi.org/10.5465/amr.1995.9508080335). Conceptual framework. Perceived ability, benevolence and integrity are distinguishable; trusting action also involves vulnerability.

- **R13** Malle, B. F., Guglielmo, S., & Monroe, A. E. (2014). A theory of blame. Psychological Inquiry, 25, 147–186. DOI: [10.1080/1047840X.2014.877340](https://doi.org/10.1080/1047840X.2014.877340). Theoretical synthesis. Separate a bad outcome, anger and blame; blame requires interpretation and warrant.

- **R14** Ecker, U. K. H., et al. (2022). The psychological drivers of misinformation belief and its resistance to correction. Nature Reviews Psychology, 1, 13–29. DOI: [10.1038/s44159-021-00006-y](https://doi.org/10.1038/s44159-021-00006-y). Review. Corrections, prior beliefs, social motives and cognitive processes all matter; avoid universal correction failure.

- **R15** Fazio, L. K., Brashier, N. M., Payne, B. K., & Marsh, E. J. (2015). Knowledge does not protect against illusory truth. Journal of Experimental Psychology: General, 144, 993–1002. DOI: [10.1037/xge0000098](https://doi.org/10.1037/xge0000098). Experiments. Repetition can increase perceived truth; represent this separately from genuinely independent corroboration.

- **R16** Granovetter, M. S. (1973). The strength of weak ties. American Journal of Sociology, 78, 1360–1380. DOI: [10.1086/225469](https://doi.org/10.1086/225469). Network framework. Bridging ties can matter for information and opportunity, not just strong friendships.

- **R17** Granovetter, M. (1978). Threshold models of collective behavior. American Journal of Sociology, 83, 1420–1443. DOI: [10.1086/226707](https://doi.org/10.1086/226707). Formal model. Participation can depend on others; a population mean does not specify collective behavior.

- **R18** Ostrom, E. (2000). Collective action and the evolution of social norms. Journal of Economic Perspectives, 14, 137–158. DOI: [10.1257/jep.14.3.137](https://doi.org/10.1257/jep.14.3.137). Institutional synthesis/model. Cooperation depends on groups, goods, behavioral history and rules, not self-interest alone.

- **R19** Fehr, E., & Gächter, S. (2002). Altruistic punishment in humans. Nature, 415, 137–140. DOI: [10.1038/415137a](https://doi.org/10.1038/415137a). Experiment. Costly punishment can sustain cooperation under the tested conditions; not a universal social optimum.

- **R20** Herrmann, B., Thöni, C., & Gächter, S. (2008). Antisocial punishment across societies. Science, 319, 1362–1367. DOI: [10.1126/science.1153808](https://doi.org/10.1126/science.1153808). Cross-societal experiments. Punishment can also target cooperators and undermine cooperation.

- **R21** Tyler, T. R. (2006). Psychological perspectives on legitimacy and legitimation. Annual Review of Psychology, 57, 375–400. DOI: [10.1146/annurev.psych.57.102904.190038](https://doi.org/10.1146/annurev.psych.57.102904.190038). Review. Perceived rightful authority differs from coercion, liking or expected rewards.

- **R22** Drury, J., Cocking, C., & Reicher, S. (2009). The nature of collective resilience: Survivor reactions to the 2005 London bombings. International Journal of Mass Emergencies & Disasters, 27, 66–95. DOI: [10.1177/028072700902700104](https://doi.org/10.1177/028072700902700104). Observational survivor/witness accounts. Shared danger can accompany mutual help; this is not proof that every crisis produces solidarity.

- **R23** Balliet, D., Wu, J., & De Dreu, C. K. W. (2014). Ingroup favoritism in cooperation: A meta-analysis. Psychological Bulletin, 140, 1556–1581. DOI: [10.1037/a0037737](https://doi.org/10.1037/a0037737). Meta-analysis. Group affiliation belongs in a cooperation model; do not equate preferential help with mandatory outgroup aggression.

- **R24** Deci, E. L., & Ryan, R. M. (2000). The “what” and “why” of goal pursuits: Human needs and the self-determination of behavior. Psychological Inquiry, 11, 227–268. DOI: [10.1207/S15327965PLI1104_01](https://doi.org/10.1207/S15327965PLI1104_01). Theoretical synthesis. Autonomy, competence and relatedness offer motives beyond income or advancement; no new survival meters required.

- **R25** Bailey, J. M., et al. (2016). Sexual orientation, controversy, and science. Psychological Science in the Public Interest, 17, 45–101. DOI: [10.1177/1529100616637616](https://doi.org/10.1177/1529100616637616). Review. Human attraction varies; a universal different-gender eligibility rule is not a general human model. No demographic rates imported here.

- **R26** Grimm, V., et al. (2020). The ODD protocol for describing agent-based and other simulation models: A second update to improve clarity, replication, and structural realism. Journal of Artificial Societies and Social Simulation, 23(2), 7. DOI: [10.18564/jasss.4259](https://doi.org/10.18564/jasss.4259). Model-documentation guidance. Record mechanisms, scheduling, rationale, initialization and evaluation so results can be inspected and reproduced.
