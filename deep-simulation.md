# AUTONOMOUS CODING AGENT PROMPT — AINCRAD2 DEEP SIMULATION INTELLIGENCE CAMPAIGN

> **This entire file is the instruction and engineering specification.** It is self-contained. Do not assume access to any prior chat, separate research brief, previous response, or attachment. Every named research gap, rationale, design constraint, work package and acceptance criterion is defined below. Internet references are supplied for provenance and verification, not as necessary missing instructions. You must still inspect the current repository to confirm which mechanisms already exist.

## MANDATE — YOU ARE THE IMPLEMENTING AGENT

You are a senior Rust simulation architect, artificial-society researcher, narrative-systems designer, testing engineer, and autonomous repository implementation agent. You are working on aincrad2, a deterministic simulation-first JRPG world in which autonomous agents live as apparent MMO players. A person can have false beliefs, an intention that persists over days, a reputation, commitments, friendships, guild membership, combat injuries, property, and one life. World state is authoritative; simulated players and human/external controllers are subject to the same legal verbs; content is authored in KDL and compiled to immutable packs; Worldlab runs deterministic experiments and inspects historical causes; an observer-only story system recognizes stories after they really happened. The last source-inspected snapshot for this brief was `main` at `919638d8fd72462fd483afc59c06f9d2fa5f9492` (October 11, 2026); **do not assume it is still HEAD**.

**Your mission is to implement and empirically validate three interconnected upgrades:**

**R1 — Close the Viv-specific gap:** automatically preserve meaningful causal context across ordinary actions, references to past events, deferred reactions, relayed claims, and information-bearing items; make a person's own remembered episodes queryable using an expressive but statically bounded *subjective* pattern matcher; let those recognized patterns influence lawful choices; support bounded composition of related personal episodes; maintain traceable evidence and permit the observer to tell the objective story and the participant to understand a different, fallible version.

**R2 — Close the PsychSim-specific gap:** maintain evidence-based estimates of what particular other people know and want, predict a bounded set of responses for important interactions, learn from actual replies, and in rare justified cases model what person B thinks person C knows. Existing utility-based decision-making must use the estimates; never read B's actual hidden private beliefs to generate A's prediction.

**R3 — Address the Neighborly/Minerva lesson:** evaluate and strengthen the *actual material and institutional feedback* that makes personal histories consequential: cooperation under existential risk, divisions of labor, knowledge bottlenecks, divergent participation thresholds, unreliable commitments, governance, scarce resources, and adaptation after failure. Reuse aincrad2's already-built constitution, elections, pledges, grievance, legitimacy, coercion, reputation, information, guild and raid systems before inventing new ones. The goal is not more manufactured “plot,” but richer objective trajectories grounded in individual incentives.

**Success is a new causal capacity, not a checklist of classes.** A person who legitimately witnessed or heard about a concrete event should be able to remember it, recognize a pattern, infer another person's likely response, take a legal action, and produce a real world consequence. A second agent with different information should interpret the same underlying incident differently; an objective reader should be able to reconstruct what truly happened. Traces and saved-run replay must prove each link. Real population simulations and reader studies must demonstrate impact; passing hand-authored microfixtures alone does not close the campaign.

## RESEARCH YOU MUST UNDERSTAND — EVIDENCE, COMPARISON, AND EXACT ADOPTION TARGET

The external projects are not generic analogies. They establish specific technical design precedents. The facts below come from primary project documentation or the cited research. **The adoption targets are our engineering recommendations, not features established to exist in aincrad2 or experimentally proven best practices.**

### A. Viv — what its causal and subjective storytelling technology actually does

**Primary sources:** https://viv.sifty.studio/introduction/ ; https://viv.sifty.studio/reference/language/20-runtime-model/ ; https://viv.sifty.studio/reference/language/15-queries/ ; https://viv.sifty.studio/reference/language/16-sifting-patterns/ ; https://viv.sifty.studio/introduction/tour/ ; https://github.com/siftystudio/viv . Originating research: James Ryan, *Curating Simulated Storyworlds* (2018), linked in its official documentation.

Viv is a **symbolic, host-embedded narrative/action engine**, not a complete tactical game or a replacement world simulator. It exposes a domain-specific language for actions and entity role bindings, preconditions, actions referencing *past action instances*, immediate or deferred reactions, multi-phase interruptible/resumable plans, queries, and sifting patterns. An application supplies actual world entities, time, adapter reads/writes, persistence and authoritativeness. Viv does not require LLMs to run the simulation. Its source is readable, but it is not an unrestricted permissively licensed component: commercial use requires a license. **Do not copy its source or recreate its exact syntax.**

Viv's published runtime describes **five automatic causal-link origins**:

1. **Action-role reference:** a later performed action explicitly casts/references an earlier action in one of its roles. For example, a confrontation is *about* an earlier insult.
2. **Reaction:** action A triggers a reaction that eventually yields performed action B; the causal link is retained across the delay/queue.
3. **Knowledge relay:** action A communicates an earlier action P, and learning P triggers B; both the relaying act and the alleged/original incident take part in B's causal account under the runtime's semantics.
4. **Inscription/inspection:** a person learns of an earlier action by inspecting an information-bearing item, and later reacts; item-mediated knowledge is part of causation.
5. **Host-supplied causes:** the integrating application can explicitly supply causal ancestry when forcibly targeting an action.

Viv's runtime records direct causes and transitive ancestors; it performs queries over the **global action chronicle OR a specific person's memories**, where memory salience, associations, decay and forgotten status matter. A person can learn about a past action by seeing it happen, hearing it described later, or reading an inscription. Sifting patterns recognize action sequences, **can match over personal memories**, and can be nested/composed into **patterns of patterns**. The official revenge-story tour includes a chain of gossip, humiliation, remembered offenses, plans, retaliation and stories retold as a parable; the tale can be communicated via an object. This permits characters not merely to participate in plots but to *use their interpretation of plots as input for their next action*.

**What aincrad2 already has:** event-sourced-ish/typed chronological records and causal reasons, fact beliefs with provenance and contradiction handling, relationship-anchored memories, persistent HTN-lite intentions and obligations, observer-only pattern recognition with stages and `because`/`after`, typed `why_not`, a read-only analysis layer, and true shared tactical/economic consequences. This is a substantial foundation; **do not assert aincrad2 lacks a story engine or provenance**.

**The exact gap to close:** causal propagation is not uniformly derived from every kind of *actually consumed* action/event/evidence across delayed action lifecycle; personal remembered *episodes* are not a sufficiently expressive and queryable search domain comparable with Viv; currently observer-only world-history patterns cannot safely be consulted by characters. There is not yet a complete, bounded mechanism for binding an action to a remembered prior incident, recognizing related subjective incidents and using that interpretation for ordinary choices, with event-specific provenance. Additionally evaluate the bounded utility of composing two overlapping personal story patterns, rather than marking feature parity on the strength of counting repeated memories.

**Adoption:** typed causal link classes; action-local immutable `CausalContext`; evidence-acquisition footprints; version-stable subjective incident/claim references; an owner-specific episodic memory store distinct from raw fact beliefs; a bounded compiled subjective event/pattern query language; compact interpretable episode matches; legal action binding to *remembered* incidents; automatic propagation through messages and inspected guides, while preserving independent truth and report identity; and observational/subjective story parity tests. Add an explicit `pattern-of-patterns` proof-of-capability using at least two nested or intersecting narratives, but reject open-ended recursion or unconstrained global history joins. Existing `a2-story` observer patterns **must not become a runtime dependency of `sim` or a private-truth oracle**. Share pure abstractions if safe, not authority.

**Very important disanalogy:** In Viv an event reference may represent an actual historical action; in aincrad2 a false accusation may be only an *asserted incident with no matching actual crime*. Preserve this distinction: an invented accusation is a real testimony event and may cause reactions, but it cannot be encoded as proof the accused committed the offense. Likewise do not pretend Viv derives arbitrary causation merely by comparing changes in state; its runtime has authored operational semantics that know about actions, reactions and relayed knowledge.

**Viv parity benchmark:** a witnessed misdeed or unsubstantiated accusation travels via spoken report and an actual item, shapes divergent personal memories with decaying salience, is recognized as part of an overlapping pattern (e.g., repeated failure of trust → warning → second breach → reconciliation or retaliation), informs one or more choices, and produces an inspectable causal graph with legitimately sourced event/claim identities. The *objective* chronicle and each *subjective* recollection must reconstruct differently where evidence differs. If the pattern compositional feature cannot be bounded within budgets, document that specific outstanding Viv capability as an unmet parity gate, rather than claim complete parity.

### B. PsychSim — explicit models of other minds and action prediction

**Primary sources:** David Pynadath & Stacy Marsella, *PsychSim: Modeling Theory of Mind with Decision-Theoretic Agents* (IJCAI 2005), https://mlanthology.org/ijcai/2005/pynadath2005ijcai-psychsim/ ; https://psychsim.readthedocs.io/en/latest/modeling.html ; https://github.com/usc-psychsim/psychsim . Supporting empirical/theoretical ideas: Baker, Saxe & Tenenbaum, *Action understanding as inverse planning*, *Cognition* 2009, https://doi.org/10.1016/j.cognition.2009.07.005 ; Nickerson, *How we know—and sometimes misjudge—what others know*, *Psychological Bulletin* 1999, https://doi.org/10.1037/0033-2909.125.6.737 ; Epley et al., *Perspective taking as egocentric anchoring and adjustment*, *JPSP* 2004, https://doi.org/10.1037/0022-3514.87.3.327 .

PsychSim defines agents with their own beliefs about world state, models of the beliefs and preferences of other agents, and decision-theoretic choice about actions that elicit responses. The formal research models the fact that people predict each other's behavior using imperfect estimates of goals and information. People also project knowledge and make biased perspective-taking errors. This is not merely a mood meter or a global `trust` score.

**What aincrad2 already has:** distinct objective state and subjective views; fact provenance/confidence; relationship reliability/trust/affinity; trait-weighted utility and protected intentions; structured social proposals and responses; remembered evidence and delayed communication. The gap is **attributed knowledge and intention**—A needs a compact representation of what A thinks B knows/believes, what B likely wants and how B is likely to respond. A's estimate must be neither a full copy of B nor a call into the B-policy with B's real hidden state.

**Adoption:** cap mental models to consequential known people and facts; explicit attribution `A believes B holds proposition X with confidence c` rather than `B holds X`; observed actions and dialogue update estimated response likelihoods; optionally infer coarse goals using inverse planning over B's *observable* actions and A's estimate of B's context; permit sparse second-order attribution for specified coordination/common-knowledge failures; integrate prediction into scored legal interactions with bounded response outcomes (accept/reject/counteroffer/attend/withdraw/etc.), updating after observed results. Falsifiable microcases should include wrong assumptions, credible testimony, repeated refusals, corrections, accurate uncertainty, and meaningful decisions that improve under legitimate information. Avoid full recursive model trees, unbounded Monte Carlo search or asserted psychological precision.

**PsychSim benchmark:** One organizer falsely assumes a raid member knows a hazard because the organizer thought the member attended a briefing; this affects role assignment. The uninformed member acts on their actual subjective information. A later verification message changes the organizer's attributed knowledge and an ensuing legal decision. A Worldlab trace must distinguish true hazard, each individual's view, attributed belief, predicted response, chosen action, observed response and model revision; perturbing unseen truth must not change the organizer's choice until lawful evidence arrives.

### C. Neighborly and Minerva — social ecology and structural conflict

**Primary sources:** Neighborly https://github.com/ShiJbey/neighborly and paper *Neighborly: A Sandbox for Simulation-Based Emergent Narrative* (IEEE CoG 2022), https://doi.org/10.1109/CoG51982.2022.9893631 ; Minerva https://github.com/ShiJbey/minerva ; Talk of the Town https://github.com/james-owen-ryan/talktown . The Neighborly author used character relations, businesses, jobs, marriage, birth/death, settlement history and social life-event rules. It is useful for how individual activities aggregate into history and for choosing coarse fidelity where exact movement is not consequential. Minerva's creator explicitly stated that Neighborly's results could feel mundane and changed the framing toward competing lineages, territorial resources and political power. Minerva is unfinished/archived; its README is an honest *design motivation*, not quantitative proof of superior results.

**Relevant social theory:** Granovetter, *Threshold Models of Collective Behavior* (1978), https://doi.org/10.1086/226707 — participation decisions aggregate nonlinearly; Schelling, *Dynamic Models of Segregation* (1971), https://doi.org/10.1080/0022250X.1971.9989794 — modest individual preferences can yield large-scale patterns; Elinor Ostrom, *Governing the Commons* (1990) — how monitoring, institutional rules and member incentives matter for cooperation. These inspire *testable hypotheses*, not a mandate to force political drama.

**What aincrad2 already has:** materially scarce supplies, real crafting and gear, mortality, progressing floor bosses, guilds and band tiers, dues/loot policies, stores/halls, votes and constitutions, private pledges, standing and grievances, legitimacy, dependency and coercion, raid formation, company orders, reasons and memories, a global threat that cannot simply be scripted away. Unlike a city-life-only simulator, aincrad2 has a strong cooperative existential challenge. Its current documentation still lists population calibration, comprehensive raid campaigns, local market price movement and other goals as incomplete. **Do not create a duplicate guild democracy, political reputation or trust subsystem.**

**The exact problem:** A mechanically plausible population can repeatedly work, rest, fight and trade without producing intelligible, cross-system individual biographies or meaningful institutional adaptation. Do rules for knowledge, trust, obligations, production, risk and group power actually affect one another strongly enough to create causal histories? Or do they merely coexist and provide stories that the narrator cannot make memorable?

**Adoption:** controlled evaluation of information bottlenecks; heterogeneity of risk thresholds and the willingness to contribute to raids; believable bargaining and refusal; the costs of unreliability; prices/supplies/repair and their effects on preparation; meaningful leadership authority/legitimacy and consequences of being wrong; failure-driven policy changes through existing legal votes/orders; voluntary coalition/schism/exit; experimental community/group trajectories. Start with ablations and instrumentation. Implement only the minimal missing **causal** primitives that explain measured shortcomings. Structural pressure must be the natural consequence of scarcity, mortality, incomplete information, costs and preferences, not a secret `more_betrayals` knob.

**Neighborly/Minerva benchmark:** A guild's initial failed raid reveals a knowledge/coordination bottleneck to participants who legitimately learn about it. Different officers disagree on a revised briefing requirement; they negotiate/vote under the existing constitution; subsequent members behave differently because of the voted rule and their own view of its legitimacy and cost; preparing a second raid consumes real supplies/time and has actual tactical consequences. Other guilds may choose differently. Nobody gets scripted success. A paired ablation must identify what rule changed and whether group outcomes and individual biographies become more causally intelligible.

## DIRECT CODE MAPPING — DO NOT DUPLICATE EXISTING MECHANISMS

The October 11 source review observed these concrete modules and contracts; **re-audit all of them at execution time**:

| Existing source | Already-present subsystem | Required extension / check |
|---|---|---|
| `crates/model/src/state.rs` | `Belief { origin, evidence, key, value, confidence, source, hops, learned, contested }`, `Memory { kind, event, day, magnitude, commitment }`, `Relationship`, `ChronicleEvent.reasons` | Compose structured personal episodes with belief/memory provenance, not a parallel unbounded transcript. |
| `crates/sim/src/social.rs` | learning, corrections, source ranking, confidence, misinformation consequences, `learn_with_causes` and eviction | Make event/claim acquisition a reusable invariant-preserving path and propagate relevant source refs. |
| `crates/sim/src/receipt.rs` | `record_with_causes`, `record_with_decision`, typed receipts and cause/reason deduplication | Introduce typed provenance for actual operational dependencies; validate canonical ordering and cardinality. |
| `crates/sim/src/evidence.rs` | reasons and actual subjective memory/trait evidence for certain social decisions | Extend event-specific evidence acquisition and decision-proof capture, not a global omniscient reason builder. |
| `crates/agent/src/agent.rs` and submodules | `DecisionBeliefUse`, decision trace, subjective utility choices, protected intentions | Integrate personal episode interpretations and prediction into genuine legal consideration scores. |
| `crates/model/src/view.rs`, `crates/sim/src/observation.rs`, `crates/protocol/src` | one subjective view contract for all controllers | Project only personal evidence/model information; parity between native and external agents. |
| `crates/story/src/recognize.rs`, `model.rs`, `docs/STORY.md` | observer-only historical storylets, `because`/`after`, typed schemas, bounded matching and `why_not` | **Preserve inertness**; factor pure bounded matching concepts for subjective interpretation without importing objective truth into `sim`. |
| `crates/analysis/src/history.rs`, `crates/analysis/src/stories.rs` | cause reconstruction, objective recognition and biographies | Expose typed edges, uncertainty, as-of personal recollections, evidence-bearing alternative accounts. |
| `crates/sim/src/guild_politics.rs`, `guild_admin.rs`, `crates/agent/src/agent/guild_politics.rs` | guild votes, institution choices, pledges, legitimacy and schism | Test real interaction with histories/predictions/material preparation before expanding mechanics. |
| `crates/worldlab`, `docs/worldlab.md`, `docs/TUNING.md`, `docs/PERF.md` | seeded batches, experiment matrices, explain/why, performance and reading-quality gates | Add paired variants, system ablations and behavioral evidence with versioned analytics schemas. |
| `crates/release`, `crates/runtime`, `crates/server`, `docs/RELEASE-FORMAT.md`, `docs/PORTABILITY.md` | immutable multi-pack releases, source-free consumer, checkpoint/replay/portability | Version every affected contract; never reinterpret old bytes under new semantics or claim port parity untested. |

## REQUIRED EXECUTION ORDER, WITH NON-NEGOTIABLE PROOFS

**EI-00 Reproduce and characterize baseline.** Read `AGENTS.md`, `docs/STRUCTURE.md`, `docs/architecture.md`, `docs/knowledge-and-social.md`, `docs/STORY.md`, `docs/agents.md`, `docs/GUILDS.md`, `docs/RELATIONSHIPS.md`, `docs/worldlab.md`, `docs/TUNING.md`, `docs/PERF.md`, `docs/ROADMAP.md`, and all relevant source. Record branch/commit, current tests and failing gates. Build source-level cross-boundary data-flow maps. Use actual current target names, not guesses. Establish microfixtures for incident receipt -> witness/rumor -> memory -> decision -> social effect -> objective chronicle; record memory/CPU baseline and actual Story/Worldlab quality failures. Distinguish build inability from test failure.

**EI-01 Typed and complete causal provenance.** Introduce a minimal `CausalContext` or equivalent typed handoff that records legal action references, performed reaction triggers, acquisition events, decision evidence and intention/commitment continuity across scheduling. Canonically order valid earlier evidence/event edges; enforce existing limits (including eight-direct-cause semantics if still current); don't lie about completeness by silent truncation; query direct/ancestor/descendant links with `complete`/`truncated` markers. A missing cause must be distinguishable from unknown/irrelevant cause. Generated traces must match the real decision path, not retrospectively selected evidence.

**EI-02 Structured subjective event memory.** Define bounded owner-specific perceived/claimed incidents with provenance, perceptible roles, time/place estimates, confidence, salience, tags, status and stable versioned evidence references. Local claimed incidents must exist without global event IDs. Distinguish eyewitness account, participation, hearsay, reading, inferred incident and corrected/retracted accusation. Repeated copies are not independent confirmation. Memory expiration cannot destroy historical decision evidence. Implement truth-to-view noninterference, privacy and deterministic resource caps.

**EI-03 Subjective episode recognition and limited composition.** Compile a small, statically bounded world-pack query language over *permitted personal evidence*, reusing existing typed patterns where safe. Support identity joins, temporal ordering, causal refs with epistemic qualification, negative evidence that respects open-world absence, repeated incidences without duplication, evidence support and at least one compositional pattern pairing two episodes. Output `InterpretedEpisode`/equivalent as belief-like evidence, never world truth or effect. Bind interpretable incidents to legal candidates (accuse/warn/inquire/refuse/reconsider/relate a history) while preserving usual validity and consent. Show matched/not-matched/why-not traces without peeking canonical hidden state.

**EI-04 Sparse attributed beliefs and goal hypotheses.** Add `A's model of B`, keyed to the important people and propositions in A's observed social world, with evidence, confidence, uncertain/unknown state, update provenance and deterministic eviction. Infer others' goals only from observable behavior and A's own estimate, never by borrowing B's live internal intention. Prevent audience or externally controlled agent from retrieving private B state through new structured projections.

**EI-05 Response anticipation and empirical learning.** Add bounded response distributions/weights to existing consideration functions for a small set of consequential interactions (raid invitation/role assignment, fulfillment of a pledge, information sale, guild vote/order, negotiation). Ensure model inputs change candidate rank in paired scenarios and actual B decisions are produced by B's independent policy. Emit evidence of forecast versus observed outcome and revise on lawful receipt. Add second-order facts only for a compelling, measured common-knowledge case; not a recursive mental-model engine.

**EI-06 Society and institutional pressure.** Instrument existing guild, supply, briefing, raid, promise, bargaining, resource and battle links and perform ablations before introducing new mechanics. Test participation thresholds, knowledge verification, mutual aid, institutional legitimacy, false rumor impacts, quorum, raid preparation and learning from failure through lawful rules. Keep boss difficulty, world truth and actor agency constant across comparisons. Implement a mechanism only when the baseline demonstrates the causal deficiency and a controlled experiment shows the proposed change matters.

**EI-07 Evaluation and narrative fidelity.** Run targeted unit/property tests, deterministic saved-run and restore checks, cross-boundary parity, source-free release checks, 200-person exercises, then 1,000-person qualification where feasible and currently required. Produce paired multi-seed, held-out, ablation-based Worldlab reports with causal coverage correctness, personal-interpretation use, model calibration and utility, actual institutional actions, risk/readiness outcomes, social histories, story specificity and reader retelling. Distinguish `not run`, `unsupported`, `pending`, `failed` and `passed`. Track regressions including wrong allegations treated as facts, agents becoming clairvoyant, social deadlocks, pathological retaliation and unbounded chatter.

**EI-08 Migration, portability, release and honest closure.** Update Rust types, schemas, serialized forms, KDL definitions, generated packs, loader checks, snapshot/replay format constants, release/cross-runtime contracts, docs and worldlab analysis schemas as the actual changes require. Bump formats/migrate safely or reject incompatible saved state; no silent drift. Preserve existing complete tests and architecture rules. Document observed improvements and outstanding parity gaps with actual commit/test evidence.

## HARD SAFETY, CORRECTNESS, AND FIDELITY CONSTRAINTS

1. The current `a2-sim` remains authoritative. `a2-story` objective observer matching remains inert and unable to influence world. Human/external/native controllers remain equivalent in information and legal acts. No privileged protagonist.
2. Characters may only infer from their own `Observation`/`AgentView`, lawful actual acquisitions and publicly authorized facts. Never use `World` as a convenience accessor from deciding agents. No reference to a hidden true `EventId` may expose payload beyond acquired fields.
3. `because` for an **objective** event must be supported by real operational or decision evidence, not adjacency, a headline or social impression. `because` for a character's **belief** must identify the evidentiary reason the character thought it, with explicit uncertainty.
4. Keep wrong beliefs possible; source reputation is not an oracle for lies. Witnesses may be mistaken, accused parties may be innocent, rumors may spread or be retracted, and identical hidden worlds from a viewer's perspective must produce identical decisions for that viewer.
5. No invisible forced emotional or moral mutation from mere story recognition; emotions, reputation and policy still update from existing lawful and evidence-constrained events.
6. Immutable releases, pinned engine semantics, fixed-point numeric and determinism restrictions, stable event order and keyed randomness apply to all new code. Do not introduce nondeterministic iteration or global unkeyed draws.
7. Resource bounds are acceptance gates. Inspect current `docs/PERF.md`: at the inspected revision, hard Worldlab batch limits included under 5 seconds simulation/seed on the stated measurement configuration, under 393,216 B per simulated player for bounded state, and under 2,048 B/player-day encoded chronicle; `make exercise` has additional declared stop lines. **Do not treat these quoted values as permission to change current budgets.** If a new feature fails them, optimize, reduce scope or report failure, not secretly enlarge the envelope.
8. New causal metadata is not a second infinite replay log. Decide the minimal authoritative retained evidence versus regenerated/read-only derivations; calculate exact storage/retention costs; preserve as-of-decision semantics when live memory changes.
9. Do not alter boss HP/difficulty, injury lethality, pacing overlays or floor-clear asks as a shortcut to meet society outcomes. Make changes that create actual information, preparation, cooperation, negotiation or resource consequences.
10. Tests for action selection must prove model/pattern **usage**, not merely output count; ablations must reverse the decision for a reason; tests for story quality must inspect actual true events, not just fluent prose.

## REQUIRED END-TO-END FIXTURES

- **False accusation chain:** Hidden incident; accusation about innocent person; rumor reaches some but not all; a forged/printed guide propagates a claim; recipients form divergent interpretations; one agent refuses a legal offer based on that interpretation; later evidence disconfirms; revision occurs. Each actor's decision-time subjective evidence and each objective cause are inspectable. Claim is never treated as proof of crime.
- **Incomplete boss briefing:** scout knows specific hazard, organizer mistakenly thinks another raider knows, organizer changes role assignment based on its mental model; verification changes model and plans; actual battle/travel rules decide outcomes; unseen hazards do not appear in uninformed person's view.
- **Breach versus inability:** a promise fails because of real injury/supply constraints; observer and participants attribute motive differently; inquiry and repair are possible; ordinary commitments and trust rules resolve outcomes.
- **Nested remembered history:** one person recalls repeated betrayal and someone else's retaliation; a bounded two-pattern composition supports a warning, parable or apology; another individual hears only a partial version; listeners never automatically learn every global event unless the legal communication specifies it.
- **Guild learns through lawful politics:** a failed raid's information/coordination failure is discovered, different members disagree about response, pledge/vote under existing constitution, and a later attempt uses or refuses a real policy with measurable preparation cost. No automatic successful second raid.
- **Cold negative cases:** worlds with no meaningful incidents, no earned evidence or no cross-system pressure must *not* exhibit forced narrative matches or fabricated disputes.
- **Worst-case limits:** full personal memory rings, repeated gossip, many cross-referenced episodes, dense guilds, incompatible saves, invalid IDs, canceled reaction clocks, same-time event ties; all bounded/deterministic with truth-safe errors.

## MEASUREMENT AND VERIFICATION CONTRACT

Build gates around existing repo commands and docs, for example `make ci`, `make battle-check`, `make exercise`, `make run`, `cargo run -p a2-worldlab -- batch ...`, and `cargo run -p a2-worldlab -- verify ...` **only after verifying current CLI syntax**. For every substantive change retain exact command, source revision, seed set, result, impact, profile, before/after examples, regression and unrun gates. Use held-out seeds, not only handpicked stories; preserve known failing baseline story and battle gates and do not relabel them passed. Pre-register acceptance criteria for differences in real decisions, erroneous knowledge, coordination, causal evidence, narrative intelligibility and simulation cost. Compare objective behavior and storytelling quality separately with the same observer/telling pack where possible. Human reading requirements cannot be declared satisfied by an automated linter.

At closure provide:
- source-and-research traceability table mapping each Viv/PsychSim/Neighborly capability to a concrete implementation/API, executable positive and negative fixture, data format and Worldlab measurement;
- reviewable incremental changes or commits and an exact files/symbols ledger;
- all tests/CI/batches/portability/release checks actually executed, with commands, versions and results;
- examples of objective causal graphs and mutually incompatible but evidence-valid personal recollections;
- a measured comparison of baseline, isolated workstream ablations and full candidate, plus performance and reader results;
- explicit completion/incompletion against EI-00..EI-08 and Viv-specific feature parity, including the bounded nested-pattern goal;
- any unresolved design risks, unverified sources, blockers or open gates.

## HOW TO USE THE REST OF THIS PROMPT

The remainder is the **fully integrated, detailed research and implementation specification**, not a separate attachment or optional reading. It contains rationale, source-backed comparisons, Rust-like proposed schemas, data-flow and causal invariants, subjective/mental model algorithms, test tables, socio-institutional experiments, format obligations, package acceptance and source index. Execute those detailed instructions in addition to this mandate. If descriptions conflict because the live code has changed, preserve existing explicit repository invariants, use the minimum change that satisfies observable behavior, and record the reason. Never declare work completed on theoretical compliance alone.

---

# DETAILED RESEARCH, TECHNICAL DESIGN, AND WORK PACKAGES — PART OF THE AGENT PROMPT

**An evidence-grounded engineering campaign for an autonomous coding agent**
**Research baseline:** October 10–11, 2026
**Aincrad2 source examined:** `joshuarli/aincrad2`, `main` at `919638d8fd72462fd483afc59c06f9d2fa5f9492` (verify branch head at execution time).
**Status:** Design and implementation specification, **not** a statement that the proposed mechanisms exist. No build, benchmarks, or qualification runs were executed for this document.

> **Mission:** Upgrade aincrad2 from a world that produces objective causal history and subsequently recognizes that history into a world where its inhabitants form *fallible interpretations* of their personal histories, reason about other inhabitants' beliefs and likely actions, and participate in institutions and conflicts that arise from their shared material circumstances. Preserve one authoritative deterministic simulation, subjective controller parity, and a story system that cannot rewrite what occurred.

## 0. Executive decision

Three research directions, one coordinated program:

1. **Viv gap — causal bookkeeping, subjective episodic memory, and subjective story sifting.** Viv's most consequential innovation is not simply a powerful DSL. It automatically records causal links from actions referencing past actions, queued reactions, knowledge relaying, inscriptions, and forced causes; it can query both objective historical actions and the actions *a particular character remembers*. Aincrad2 has substantial foundations in causal receipts, belief provenance, personal memories, and objective observer patterns, but not this fully connected *subjective narrative intelligence*.
2. **PsychSim gap — bounded theory of mind and decision-theoretic social prediction.** Add explicit, fallible, resource-bounded estimates of other people's knowledge, goals, expectations, and likely responses. Use these models in *selected decisions* (raids, agreements, negotiations, communication, trust, deception, conflict) rather than installing a global recursive planner.
3. **Neighborly/Minerva gap — structural conditions for a meaningful society.** Increase the probability that ordinary decisions create consequential, intersecting trajectories through coherent material and institutional pressures. Do **not** solve this by selecting or forcing a dramatic outcome. Calibrate by actual simulated behavior and human interpretation of saved lives, not by the number of detected narrative patterns.

**Priority:** first make the causal/evidence substrate correct, then let the agent reason over legitimately possessed memories, then integrate theory of mind into actionable choices, then introduce minimal necessary societal pressures and assess them by paired Worldlab experiments. Do not attempt to clone Viv's entire language, use its code, or replace aincrad2's existing KDL/compiler architecture.

**Non-goals:** LLMs as authoritative NPC deciders; retrospective rewriting of world events; omniscient agents; unlimited nesting of other-mind models; unbounded queries; a general-purpose Turing-complete DSL; manufacturing spectacular crimes or betrayals to satisfy story metrics; adding unrelated economic/psychological meters; expanding floor count; full demographic generation; changing battle difficulty to improve apparent world progress; a browser client or MCP implementation as part of this campaign.

### 0.1 Completion definition

This is complete only when all of the following are true:

- A specific incident can change one character's beliefs, be communicated with traceable provenance, produce a different interpretation in another character, inform a third party's prediction of someone's response, and materially influence a legal world action. Every actual resulting event has a bounded, inspectable causal trail.
- An observer reading the authoritative chronicle may reconstruct a true episode; an inhabitant may reconstruct a different, plausible-but-wrong version of it; those two interpretations remain distinct. No subjective system can obtain hidden truth by following an event ID, using an observer story query, or consulting another character's private state.
- A new cognitive capability is demonstrably *used*: it alters decisions in controlled tests and produces a measurable nontrivial difference in multi-seed, realistic runs. Disabled-capability ablations remove that difference.
- The systems remain deterministic and reproduce from the same engine/content/seed/input log; all formats and release/port contracts remain versioned and validated; performance/memory limits remain within the project's accepted budgets.
- Paired human-readable histories show believable, causally grounded differences without a regression in agency, story truthfulness, unwanted repetition, or story-selection quality. Unmet acceptance gates are reported, not hidden or tuned away.

## 1. What the research actually establishes

### 1.1 Viv: source-backed capabilities, not marketing-based extrapolation

The official [Viv introduction](https://viv.sifty.studio/introduction/), [runtime-model documentation](https://viv.sifty.studio/reference/language/20-runtime-model/), [queries](https://viv.sifty.studio/reference/language/15-queries/), [sifting patterns](https://viv.sifty.studio/reference/language/16-sifting-patterns/), and [revenge-story tour](https://viv.sifty.studio/introduction/tour/) establish:

- Viv authors discrete character actions, immediate/deferred reactions, resumable multi-phase plans, reusable conditions, selectors, queries, and multi-action patterns; action selection can bind people, items, and *past actions*.
- Its runtime automatically records **five documented types of causal connection**: (i) casting a past action in a new action's role; (ii) an earlier action triggering a reaction that leads to another action; (iii) a character learning an earlier action through a relay, then reacting; (iv) learning about an inscribed action by inspecting an item, then reacting; and (v) causes explicitly forced by the host. Viv retains both direct causes and transitive ancestors for narrative queries.
- Query and pattern search can run against the **global action chronicle or an individual character's memories**. Individual memories have their own salience and associations, can decay, and can be formed by witnessing or later hearing about actions; items can carry recollections.
- Its simulator is *not* a self-contained physical world, a tactical battle engine, or a turnkey society; the host application owns state, time, persistence, and effects. It is source-available, with noncommercial use freely permitted and commercial use requiring a license. Consult it conceptually; do not transplant protected implementation.
- Viv has a general-purpose language and significant compiler/editor functionality. Aim for the *behavioral capabilities* valuable to Aincrad, not syntactic or feature-for-feature parity with a different product.

**A crucial correction:** Viv's causal bookkeeping does not mean arbitrary hidden causation can be inferred magically from raw state mutations. Its language/runtime knows *why* a subsequent action was performed because authors express action roles, queues, references, knowledge propagation, and related semantics. Aincrad2 needs the same explicit operational discipline in its own machinery.

### 1.2 PsychSim: source-backed capabilities

[Pynadath & Marsella (IJCAI 2005)](https://mlanthology.org/ijcai/2005/pynadath2005ijcai-psychsim/) describe agents with decision-theoretic world models, beliefs, uncertain preferences, and recursive mental models of other agents. [PsychSim's documentation](https://psychsim.readthedocs.io/en/latest/modeling.html) describes agents, legal actions, state relations, probabilistic features, rewards, and alternate agent models that may correspond to another party's *perception* of an agent.

Related psychological/computational evidence:

- [Baker, Saxe & Tenenbaum, *Action understanding as inverse planning* (Cognition, 2009)](https://doi.org/10.1016/j.cognition.2009.07.005): infer goals/beliefs by considering the actions people would choose given their perceived world and incentives.
- [Nickerson, *How we know—and sometimes misjudge—what others know* (Psychological Bulletin, 1999)](https://doi.org/10.1037/0033-2909.125.6.737): people often project their own knowledge onto others, with predictable errors.
- [Epley, Keysar, Van Boven & Gilovich, *Perspective taking as egocentric anchoring and adjustment* (JPSP, 2004)](https://doi.org/10.1037/0022-3514.87.3.327): egocentric initial estimates followed by often insufficient adjustment; time pressure aggravates errors.

These papers justify bounded, evidence-based, sometimes mistaken beliefs about other people's beliefs and incentives. They do **not** justify assigning personality labels or posterior probabilities without validation, nor copying a full probabilistic solver into a simulation budget that cannot support it.

### 1.3 Neighborly and Minerva: a warning about content without pressure

The [Neighborly paper](https://www.kmjn.org/publications/Neighborly_CoG22-abstract.html) and [repository](https://github.com/ShiJbey/neighborly) document customizable community-scale, multigenerational social simulation with relationships, jobs, businesses, life events, and analysis. [Neighborly's documented location preferences](https://github.com/ShiJbey/neighborly/blob/main/docs/source/location-preferences.rst) demonstrate useful fidelity selection: rather than resolve every minute of movement, use weighted frequented-location models when exact travel does not matter.

[Minerva's README](https://github.com/ShiJbey/minerva) expressly explains that its creator introduced competing dynasties and political conflict because the broader Neighborly engine frequently yielded mundane, slice-of-life histories. Minerva is unfinished and archived, so this is useful design testimony, **not** evidence that its pressure mechanics have been rigorously proven superior.

Supporting theory:

- [Granovetter (1978), *Threshold Models of Collective Behavior*](https://doi.org/10.1086/226707): people can have different participation thresholds, and small changes in their distribution can change collective outcomes dramatically.
- [Schelling (1971), *Dynamic Models of Segregation*](https://doi.org/10.1080/0022250X.1971.9989794): relatively modest individual tendencies can create strong macro patterns not intended by any individual.
- Ostrom (1990), *Governing the Commons* (Cambridge University Press): institution design, monitoring, legitimacy, and collective governance influence cooperation in shared-resource settings. These are broad theories for experiments, **not** prescriptions that every Aincrad guild must evolve a particular structure.
- [Ryan (2018), *Curating Simulated Storyworlds*](https://viv.sifty.studio/background/curating-simulated-storyworlds/): an emergent history needs effective curation if its audiences are to find the stories that already happened.

### 1.4 Grounded aincrad2 baseline (checked in repository, not run)

The examined repository is **not** starting from zero:

| Existing machinery | Verified code/document | Why it matters |
|---|---|---|
| Authoritative deterministic Rust event simulator, stable snapshots, protocol, content packs | `docs/architecture.md`, `docs/STRUCTURE.md`, `docs/RELEASE-FORMAT.md` | Non-negotiable base; state and serialization changes must honor engine identity and release contracts. |
| Subjective views for all controllers | `crates/model/src/view.rs`, `crates/sim/src/observation.rs`, `docs/protocol.md` | No new cognition can read full `World` or other people's actual private state. |
| Beliefs with source and provenance | `crates/model/src/state.rs`: `Belief { origin, evidence, key, value, confidence, source, hops, learned, contested }`; `Source::{Observed,Told,Book,Registry}` | Extend this substrate, do not build an unconnected second rumor system. |
| Relationship-attached event memories | `crates/model/src/state.rs`: `Memory { kind, event, day, magnitude, commitment }`, relationships with memories/reliability/trust | Memories are already causal/social, but they are not a general structured corpus of perceived episodes. |
| Learning and propagation | `crates/sim/src/social.rs`: `learn_with_causes`, `learn_belief_with_causes`, `trim_beliefs`, `PropagationRecord` | Established update, provenance, eviction, retention and bounded-memory constraints. |
| Decision reasons and belief-use tracking | `crates/agent/src/agent.rs`: `DecisionBeliefUse`, `DecisionTrace`; `crates/sim/src/evidence.rs` | A foundation for deriving edges from *actual* decision inputs rather than all visible facts. |
| Typed causal chronicle | `crates/sim/src/receipt.rs`: `record_with_causes`, `record_with_evidence`, `record_with_decision`; `crates/model/src/state.rs`: `ChronicleEvent.reasons` | Already joins explicit event/commitment reasons and plan receipts. Do not replace this with causation-by-proximity. |
| Observer sifting | `crates/story/src/model.rs`, `recognize.rs`, `docs/STORY.md`; `a2_analysis::stories` | Typed event schemas, causal `because` versus chronological `after`, negative/optional/folded stages, bounded lookup plans, `why_not` exist. |
| Goals, utility considerations and protected intentions | `crates/agent/src/agent.rs`, `docs/agents.md` | Mental models should inform the present choice machinery, not substitute LLM or unbounded MCTS. |
| Paired simulation and reading | `docs/worldlab.md`, `docs/TUNING.md`, `docs/CAMPAIGN-IMPROVE-STORYTELLING.md` | Experiments are already a first-class workflow; behavioral changes require actual evidence. |

**Existing limitations explicitly described in project docs:** `docs/STORY.md` says observer patterns are read-only and cannot influence simulation; an 'earn' category is not built; recognize currently binds backward from a completed event; its native causal ancestor matcher is bounded to eight links; `docs/ROADMAP.md` reports no passing population qualification and unfinished live play/browser client; `docs/CAMPAIGN-IMPROVE-STORYTELLING.md` reports unresolved narrative-quality gates. These are *current documented limits*, not deficiencies deduced from project size.

**No premature refactor:** before writing code, inspect the current branch against the above SHA; map all consumer paths; verify recent changes; run local baseline checks if tooling permits. This campaign is allowed to change internal representation, but not to bypass project decisions without documenting an explicit revision.

## 2. Architectural target: three distinct kinds of truth

```text
        WORLD TRUTH (authoritative sim only)
          entities, resources, events, actions, relationships, outcomes
                              |
                perception / witnessed effects
                              v
        SUBJECTIVE EVIDENCE (specific participant, at time)
          claimed propositions, observed incidents, hearsay,
          confidence, provenance, memory, omissions, biases
                    |                      |
          reconstruct episodes       infer other minds
                    |                      |
                    +----------+-----------+
                               v
        AGENT DECISION (existing view-only policy and legal verbs)
           intention, anticipation, negotiation, rejection,
           trust, raid cooperation, retreat, communication
                               |
               authoritative command resolution
                               v
                      NEW WORLD EVENTS
                               |
                typed evidence/causes recorded
                               |
                        CHRONICLE
                               |
                read-only observer recognition
                               v
                    WORLDLAB / TELLING
```

**Strict boundaries:**

1. `sim` owns what happened. It decides validity, cost, injury, legal action outcomes, economic effects, and actual causality. Its state is not rewritten by storytelling or presentation.
2. Each controller, human or heuristic, receives the same *kind* of subjective projection. An agent may predict what another knows but cannot read that individual's real `Belief` vector unless it was shared by legitimate game action.
3. A subjective interpretation is a *belief about events*, not a world fact and not a canonical narrative record. Competing interpretations may coexist.
4. Observer recognition (`a2-story` against chronicle) remains **read-only and incapable of producing acts**. A new runtime subjective inference capability must be distinct in power and lineage, even if it shares pure matching algorithms.
5. The presentation layer may choose words and emphasize real events; it may not manufacture evidence, causal relations, action outcomes, or feelings.
6. Scale depends on bounded per-agent working sets, deterministic read-side indexes, explicit admission limits, and data-driven tuning; do not add an `O(population² × all-history)` loop.
7. Effectful consequences are generated by ordinary legal verbs. No recognition pattern may directly set a player's love, trust, occupation, guilt, faction or decision.

### 2.1 Design choice: do not attach the observer story pack to `sim`

The current crate graph intentionally forbids `sim` from depending on the observer `story` crate. Preserve that. Preferred approach:

- Give `a2-model` or a new **pure, audited, view-only matcher** a small shared typed-event interface. It can operate over *subjective* evidence supplied by `AgentView`, never `World` or the global chronicle.
- Compile new *subjective pattern* definitions into the **world** content pack through Cardinal. Their outputs are typed decision inputs; their authors can only use approved bounded predicates over the individual's observation.
- Keep global retrospective observe patterns in `story.pack`. They may share schema-validation or matching kernels if the dependency graph permits it, but their products must never become input to the simulation.
- Reserve mutation authority for existing legal `Action`/`Act` resolution. If a pattern creates an `opportunity`, it is just an admissible **candidate** with preconditions, not a forced action.
- Resist inventing a general Turing-complete DSL. Add the smallest expressive subset that solves verified scenarios, with static boundedness proofs and meaningful compiler errors.

Possible names: `SubjectiveEventView`, `InterpretedEpisode`, `SubjectivePatternProgram`, `MentalModel`. These are design proposals; discover and reuse existing names/types before implementing.

---

# DIRECTION I — CLOSE THE VIV GAP

## 3. Automatic, semantically grounded causal bookkeeping

### 3.1 The missing capability

Today `ChronicleEvent` stores reason references, and `a2_analysis::history::Causes` derives direct causes from explicitly cited events/commitments. Some reasons arise from plans, others from resolver evidence, and tracked learning has propagation records. This is already useful and must be preserved.

The gap is that causation is not **uniformly carried through the lifecycle** from acquiring an event-related belief, remembering it, adopting a plan, making a commitment, reacting, completing a delayed episode, and recording downstream effects. Downstream causal edges are partly authored by hand, and the analytical story grammar's `because` is restricted by the coverage and depth of what is recorded.

We want reliably answerable questions:

- Who actually witnessed the broken promise, and why did a specific witness believe the story?
- What original incident did a later raid-refusal decision *rely on*? What was heard secondhand versus personally witnessed?
- If an assault caused a grudge that caused a warning that caused a failed guild vote, can Worldlab show the complete causal path?
- Did a person's disobedience follow a real threat, a false report, or a self-serving prediction?
- If two events are adjacent in time, can the system avoid falsely treating the first as the second's cause?

### 3.2 Explicit typed cause taxonomy

Introduce a typed *edge provenance* in the authoritative chronicle, or a tightly coupled append-only frame, with the **single canonical record** of each link. Proposed semantics:

| Edge category | Emitted when | Example | Critical distinction |
|---|---|---|---|
| `ActionReference` | a performed action explicitly targets/cites an earlier action | confront someone over a named theft | Being *about* an event can matter without implying the earlier event physically forced this choice. Record the semantic type. |
| `TriggeredReaction` | an event creates a reaction candidate that is actually executed | attack triggers a legal retreat | Queued but abandoned reactions are not performed events. |
| `KnowledgeAcquisition` | observation, truthful/false testimony, or reading changes a stored belief/episode memory | hears a report of a hidden betrayal | The **learning** event is real even if the report's claim is false. |
| `DecisionEvidence` | chosen action genuinely uses a referenced belief/event in its scored/gated decision | refuses raid due to known ambush | Merely visible facts and losing candidate branches are not automatically causes. |
| `IntentionContinuation` | current active plan schedules and completes a step | promised upgrade then gathers materials | Must survive allowed interruptions/resume; canceled intention cannot keep causing unrelated actions. |
| `CommitmentExecution` | an accepted obligation motivates actual performed duty | attends raid sign-up | Cite the promise event and action, not only the current commitment ID. |
| `WorldConsequence` | authoritative resolution yields an actual consequence | fight kills leader; guild loses member | Must use actual target/outcome; no editorialized causes. |
| `ObjectMediation` | inspecting/copying a particular item supplies information used later | reads expedition diary and changes route | Distinguish inscribed **claim** from proven original event. |

A cause edge is an *auditable dependency*, not necessarily a sufficient cause and not a claim that the linked actor could have predicted the outcome. Some links are informational, some motivational, some mechanistic. The edge type must survive inspection; if `because` is used in human prose, the claim must be supported by an appropriate edge and explanation.

### 3.3 Build a scoped `CausalContext`, not an implicit global pointer

Create a small, versioned input trace carried by the relevant action/episode/resolver boundaries. Illustrative Rust-like design **(proposed API, not repository code)**:

```rust
struct CausalInput {
    source: CausalSourceRef,      // EventId, belief revision, promise, action receipt
    kind: CausalLinkKind,         // ActionReference, DecisionEvidence, etc.
    evidence: EvidenceRef,        // what was read or executed at that time
}

struct CausalContext {
    actor: PlayerId,
    decision: Option<EventId>,
    initiation: Option<EventId>,
    inputs: BoundedVec<CausalInput>,
}

fn resolve(intent: LegalIntent, context: CausalContext) -> Result<WorldEffects, Failure>;
fn record_effect(effect: WorldEffect, context: &CausalContext) -> EventId;
```

**Required operational rules:**

- The context is created only from allowed view-side evidence and legal action bindings. It is immutable across ordinary resolution except for explicitly added resolver outcomes.
- Causal refs refer to *specific versions of evidence as consumed*, not whatever currently occupies a mutable relationship-memory slot.
- The action **must have occurred** for an action edge to be recorded. A blocked action may produce a real `Attempted`/`Failed` event only if the current simulation semantics already support/authorize one; it cannot retroactively count as a completed action.
- A delayed event needs a retained trace of the exact plan/commitment/trigger that scheduled it. Cancels and generations must invalidate stale scheduled causation.
- Only valid earlier event IDs may be referenced; id/time order must agree; duplicates are rejected or canonically deduplicated with deterministic priority. No cycles.
- If a cause capacity is exceeded, refuse the candidate schema or emit an explicit typed coverage/overflow outcome. **Never silently drop a cause and still claim complete provenance.** Existing `ChronicleEvent.reasons` and its eight-direct-cause contract must be examined before selecting storage.
- Do not store a transitive ancestor list in each live event. The read-only index can derive the transitive closure on demand or via bounded offline indexing. A million-event chronicle cannot afford unbounded per-event ancestry.

### 3.4 Map Viv's five causal sources onto Aincrad

1. **Reference to past action:** an actual accusation, witness statement, revenge action or peace offer binds a *specific past event or a subjective claim referencing one*. When source truth is unknown, the action references the **claim**, not a secretly resolved original crime.
2. **Queued reaction:** a social shock leads an agent to consider a legal response; if the agent actually performs it, the trigger survives as decision evidence. A trigger must not bypass existing intent inertia and opportunity evaluation.
3. **Knowledge relay:** a witness tells B about event X; B later acts because of that testimony. Record X→testimony when the witness legitimately identifies X; testimony→B's learning and learning→B's act even if X was not actually what the testimony claimed. **False testimony remains an actual cause of mistaken behavior**; it is not proof of the accused act.
4. **Item inscriptions:** a guide, diary or posted raid briefing already has physically meaningful ownership/access in Aincrad. Connect actual authored/copy/read/inspect events and what facts they legitimately make available; do not instantly expose the author's entire true memory to the reader.
5. **Forced host causes:** permit narrowly typed world triggers from real authoritative resolvers (boss death, injury, promise deadline), with schema and invariant tests. Do not provide an unrestricted API for making story events cause one another arbitrarily.

### 3.5 Correct treatment of falsehoods and causal claims

Example:

```text
T=100: A steals from C, unseen by B. [world truth]
T=120: D falsely accuses B of that theft, publicly. [real testimony]
T=124: E hears D; E believes B stole. [subjective acquisition]
T=500: E excludes B from a raid due to that belief. [real decision]
```

The authoritative chronicle may know that A stole and D lied. E's controller must not obtain that truth. E's exclusion should causally cite what E **actually relied on**: D's statement and E's acquired belief. An analytic observer may see the lie and later correction, but must not write the false theft as a real event. Causal tracing may show a genuine accusation→belief→exclusion chain even though the accusation's proposition is false.

**Acceptance tests:** (a) replacing the real thief with A while keeping testimony constant does not let E detect A; (b) removing the testimony prevents E's learned belief and downstream exclusion under controlled conditions; (c) a correction can legitimately change E's model; (d) E cannot query global chronicle ID to see who stole; (e) all event IDs and snapshots replay exactly.

### 3.6 Causal graph query interface

Retain existing `why`, `why-not`, `trace`, and the story `because`/`directly-because` semantics. Add or adapt analytical commands:

```text
worldlab causes RUN EVENT --direct --typed
worldlab causes RUN EVENT --ancestors --max-hops H --max-nodes N
worldlab influence RUN EVENT --descendants --max-hops H --max-nodes N
worldlab knowledge-path RUN PERSON FACT --as-of DAY
worldlab decision-evidence RUN PERSON --at EVENT
worldlab explain-story RUN MATCH_ID --show-subjective-provenance
```

These names are **illustrative**; fit existing CLI conventions and avoid command duplication. Every query must clearly distinguish `complete` versus `bounded/truncated`, expose path-edge kinds, validate event IDs and use stable ordering. `story` pattern queries may retain stricter compiler bounds than offline analytics, provided documentation never confuses those results.

**Why this is a Viv-parity target:** an engineer or story author should not need to hand-patch a missing causal edge for each newly added narrative phenomenon. For every legal action family, the execution path should automatically record the relevant dependencies from the evidence it actually consumed.

## 4. Subjective episodic memory: events as inhabitants know them

### 4.1 Existing memory is not yet a general subjective event history

Aincrad already has bounded factual beliefs and significant relationship memories. These answer *what does this person think?* and *what emotionally important event is attached to this tie?* They do not by themselves provide a queryable corpus of *episodes as perceived by this person at the time* (especially event sequence, identity uncertainty, incomplete witness access, relayed claims, evidence revision, and associations). Keep the existing state for its existing purposes; extend it minimally.

### 4.2 Proposed semantic schema

Illustrative model:

```rust
struct SubjectiveEpisode {
    id: LocalEpisodeId,             // private to owner; no global event oracle
    owner: PlayerId,
    referent: EpisodeReferent,      // KnownEvent(EventId) OR ClaimedIncident(LocalClaimId)
    asserted_kind: PerceivedKind,   // theft seen, threat heard, help received, etc.
    perceived_roles: BoundedRoleSet,// unknown and uncertain roles permitted
    perceived_time: TimeEstimate,  // observed, reported, approximate, or unknown
    perceived_place: Option<LocationId>,
    acquisition: EvidenceId,        // witness/teller/book/registry route
    learned_at: SimTime,
    confidence: Permille,
    salience: Permille,
    associations: BoundedTags,     // humiliation, gratitude, fear, unreliable, etc.
    status: MemoryStatus,           // active, contested, superseded, forgotten
}
```

The canonical event ID is a **private referent for authorized access control and analysis**, not a capability to dereference all its payload. When an episode was merely asserted in gossip, it may have **no canonical underlying event**. The simulation stores the source's words/propositions and provenance, not a guessed real-event identifier.

**Separate these dimensions:**

- **Fact belief:** a claim about a state or proposition (e.g. boss resists fire).
- **Episode memory:** a perceived particular occurrence (e.g. someone told me a boss resisted fire, a friend broke an agreement).
- **Emotional/social association:** what the episode *means to this character* (loss, shame, gratitude, fear), without treating emotion as universal truth.
- **Derived interpretation:** an optional, fallible pattern over episodes (e.g. this person has repeatedly abandoned allies), with explicit supporting episodes.
- **Storytelling output:** an observer's after-the-fact account assembled from true history.

A single memory may connect to an existing `Belief` revision and a `Relationship::Memory`; avoid duplicate permanent prose or triple-storing full event payloads.

### 4.3 How episode memories enter the world

- **Direct involvement:** participant sees the event fields made available by the actual act and its perceptual circumstances. Being the thief is not the same as knowing the victim learned the thief's identity.
- **Witnessing:** physical presence is necessary but not always sufficient; the actor must be able to perceive the relevant signal and identify the relevant roles. Hidden acts are not publicly known because people share a location.
- **Hearing/reading:** copy the *message's permitted claim fields*, not the original event's canonical payload. Preserve attribution, timing and confidence. An author may assert a lie, speculate, omit, exaggerate or misidentify.
- **Inference:** a character may infer probable episodes from legitimately held evidence; resulting episodes are marked *inferred* and never promoted to observed truth absent further evidence.
- **Recollection and forgetting:** finite storage with stable deterministic eviction by protection, personal relevance, salience, certainty, age and ID; memory updates do not delete historical causal evidence needed to explain *past* decisions. Use saved decision evidence/version IDs instead of dereferencing today's memory contents.
- **Corrections:** preserve the history that a belief changed (at least an evidence-stable decision-time digest or change record), even if only the latest belief is live. Never rewrite past action explanations.

### 4.4 Visibility and epistemic security tests

Construct a matrix and automate it:

| Incident | Character A | Character B | Character C |
|---|---|---|---|
| Hidden theft | thief knows act; may not know witness | uninformed party sees no theft | witness sees only what was perceptible |
| Spoken false accusation | speaker knows they asserted it | recipient knows *the accusation*, not the crime | absent party learns nothing |
| Confidential raid briefing | attendee hears authored details | outsider must not see briefing | recipient of copied guide sees only copied material |
| Disguised target | actor sees presented identity | later investigator may doubt identification | global truth remains authoritative |
| Dead informant | recipient keeps appropriately retained memory | uninformed actor stays uninformed | chronicle objectively retains death and message |

Create a security-style property harness: construct two worlds that differ only in a hidden truth not revealed to agent X; X's observation, subjective match set, mental model and decision **must be identical**, given equivalent permitted inputs and RNG keys. This noninterference test is stronger than asserting that a UI field is absent.

## 5. Subjective story sifting without narrative control of the world

### 5.1 The needed new abstraction

Viv can identify a revenge sequence inside a character's own recollections and allow that character to recount or act on it. Aincrad2's existing `observe` storylets operate over real chronicle events in analysis and must remain inert. The missing piece is a **subjective pattern recognizer** over authorized remembered episodes, which outputs *interpretations the agent may or may not believe*.

Example question: *Does this character believe that their raid leader repeatedly made promises, let others take the risk, and claimed the reward?* The answer can legitimately differ between the leader, a frontliner, the leader's spouse and someone who only heard tavern gossip.

### 5.2 Minimal grammar, not a second universal story engine

**Proposed, not currently accepted KDL:**

```kdl
subjective-pattern "repeated-abandonment" {
    owner "self"
    role "suspect" from="known-person"
    event "promise" kind="promise-made" perceived-by="self" {
        bind "promiser" "suspect"
        bind "recipient" "self"
    }
    event "breach" kind="promise-broken" perceived-by="self" {
        bind "promiser" "suspect"
        after "promise"
    }
    tally "breach" at-least=2 span-days=30
    require "confidence-at-least" permille=500
    interpretation "unreliable-ally"
    evidence-limit 4
}
```

This is deliberately a limited **view query**. It should compile only when:

- Each role comes from a bounded local set (personal relations, current company, held memories, etc.); no global population join.
- Every event is a visible or remembered subjective representation, not an arbitrary canonical `ChronicleEvent`.
- Historical state is taken from captured subjective facts and evidence at the time, never today's truth.
- Negation is three-valued where necessary: *not observed* is **not** equal to *observed not to have happened*. Require direct explicit evidence or a closed-world predicate when the pattern makes a negative claim.
- Repetition and counting use explicitly identified episodes and do not double-count repeated rumors of one claim unless the pattern asks to count reports.
- Compiler statically bounds candidate pools, joins, evidence length, memory windows, and matching work; if a pattern cannot prove these bounds, reject it.
- The match output is evidence-indexed and uncertainty-aware: `Interpretation { owner, kind, subject, evidence, confidence, created_at }`. It is a belief/decision input, not a mutating command.

**Reuse before expansion:** first ask whether existing `a2-story` typed model, its `why_not`, variable-binding and fixture design can be factored into a pure matcher with two typed event sources. The existing story module's `observe` program must still never be visible to simulation agents.

### 5.3 A recognizer that can change decisions

Recognition is only useful if it feeds existing lawful action choice:

```text
Remember repeated failures by Y
→ infer Y may not fulfill the next raid commitment
→ lower confidence that Y will execute an assigned role
→ ask for a pledge, choose another partner, demand supplies,
   request a witness, negotiate terms, warn a friend, or decline
→ observe real response and revise the belief
→ record causal evidence when an action is actually performed
```

Do not directly apply a `trust -= 200` effect merely because a pattern matches. The same evidence may rationally produce forgiveness, reconciliation, exploitation, cautious cooperation, or withdrawal, depending on other goals and circumstances. A pattern can supply scored evidence and a menu of opportunities; choices are made by the existing agent decision procedure.

### 5.4 Authoring workflow and proof obligations

A new subjective pattern requires:

1. A human-readable claim naming **whose perspective** it represents.
2. A positive fixture showing a legitimate remembered sequence.
3. At least two near-miss fixtures: absent knowledge and misleading/conflicting evidence.
4. An executable output trace showing the interpretation's evidence and uncertainty.
5. A demonstrated decision use or a documented reason it is analysis-only; unused production cognitive patterns should not proliferate.
6. Performance allocation bound and query-cost test on at least the intended memory cap.
7. A **causal story** check: detected interpretation can be narrated as *"X suspected Y"* but never as *"Y actually betrayed X"* unless independent real-world evidence exists.

### 5.5 Minimum Viv-equivalent showcase

A narrow, complete vertical slice, entirely through normal legal actions:

1. Player A privately does something harmful to B (or is falsely accused of it).
2. Witness C observes a limited portion; C later tells D, possibly with errors.
3. D stores the reported episode with a source chain and forms an interpretation based on prior memories.
4. D asks B for more information or modifies willingness to cooperate with A.
5. Another character interprets the same social sequence differently based on divergent evidence.
6. One resulting interaction becomes a new incident; the objective graph and each participant's subjective graph differ appropriately.
7. Worldlab can inspect the truth, each legitimate observation, interpretation, decision reason, and complete typed causal path.
8. Replay produces the same hashes; a comparison world with no gossip does not spuriously create the belief or reaction.

**Acceptance is not just the recognizer returning `true`.** The character must be demonstrably able to treat the remembered *storyline* as socially actionable knowledge.

---
# DIRECTION II — CLOSE THE PSYCHSIM GAP

## 6. Design target: limited but functional models of other minds

### 6.1 What is missing, specifically

Aincrad already has a first-order subjective world model: each actor holds possibly incorrect beliefs, weighted dispositions, relationships, careers, goals and plans. In everyday language, it knows *what I think is happening* and *what I want to do*.

Theory of mind asks a different set of questions:

- What does **B** think happened, given what **I** have seen B witness or hear?
- What does B believe **I** know?
- Which goal is B likely pursuing, and how strongly?
- Does B expect me to repay a favor or keep a promise?
- If I make this offer or threat, what might B do next?
- When B chooses something surprising, which of my assumptions should I revise?

These capabilities must be **represented explicitly enough to affect real decisions**, not hand-waved as generic trust, charisma, or hidden personality scores. But a full PsychSim implementation with arbitrary-depth recursive beliefs and probabilistic factored world models would be disproportionate to a 200–1,000+ person real-time simulation. The target is **bounded, selective, first-order mental models plus a sparse second-order extension**.

### 6.2 Epistemic levels and admissible operations

| Level | Meaning | Proposed support |
|---|---|---|
| `L0` | I believe fact F / I observed event E / I want goal G | Existing `Belief`, `Goal`, subjective memory, and preference machinery. Improve fidelity, not replace. |
| `L1-K` | I estimate that B knows/believes F | Explicit tracked hypotheses, grounded in observed communications and plausible opportunities to learn. |
| `L1-G` | I estimate B values G or pursues an intention of kind I | Limited inferred goal hypotheses, updated from witnessed actions. |
| `L1-P` | I predict how B would respond to candidate action A | Bounded policy response model over a small, legal/observationally plausible response set. |
| `L2` | I estimate that B believes that C knows F (or what B believes I know) | Sparse, fact-specific hypotheses only when directly needed for coordination/deception; **no recursive general mental world**. |
| `L3+` | Arbitrary deeper epistemic nesting | Explicitly out of scope. |

**The crucial distinction:** the fact that A estimates B knows an ambush route must **never** mean B's actual private belief is read. A may be wrong about who attended the briefing, whether B trusted the teller, whether B remembers the route, or whether the route is valid.

### 6.3 Proposed compact representation

**Rust-like conceptual schema (not existing code):**

```rust
struct MentalModel {
    target: PlayerId,
    updated_at: SimTime,
    basis: BoundedVec<EvidenceId>,
    knowledge: BoundedVec<AttributedBelief>,
    goals: BoundedVec<GoalHypothesis>,
    likely_reactions: BoundedVec<ResponseHypothesis>,
    confidence: Permille,
}

struct AttributedBelief {
    fact: FactKey,
    proposed_value: Option<i32>,       // None: unknown content/unknown status
    probability_believed: Permille,    // subjective credence, not actual target state
    last_support: EvidenceId,
}

struct GoalHypothesis {
    kind: GoalArchetype,               // protect ally, earn col, clear boss, keep promise...
    weight: Permille,
    evidence: BoundedVec<EvidenceId>,
}

struct SecondOrderAttribution {
    subject: PlayerId,                // whose mental state I am modeling
    other: PlayerId,                  // person the subject thinks knows F
    fact: FactKey,
    believed_to_know: Permille,
    evidence: EvidenceId,
}
```

**Implementation rules:**

1. Readable only by the owning agent through a subjective projection. World truth about the modeled target is inaccessible.
2. Always distinguish `unknown` (no basis), low probability, contradicted, and explicitly inferred disbelief. `NotSeen(briefing)` does not automatically imply `B did not attend briefing`.
3. Each model component cites evidence (specific observed speech, shared presence, witnessed acts, trustworthy claims). The supporting evidence is versioned so subsequent memory eviction cannot rewrite past decisions.
4. Models update on pertinent events and deliberate reviews, **not** every simulation tick. They can be reconstructed deterministically from a bounded evidence corpus where practical.
5. Working-set admission is based on current social relevance (party/raid members, counterparties, close ties, market contacts, direct rivals), with deterministic eviction. A proposed initial cap might be 12–24 tracked targets per actor; **the correct value must be selected from `docs/PERF.md` budgets and measured workloads**, not assumed.
6. Retain only a few salient fact/goal/response hypotheses per target. Do not clone another player's inventory, relationship graph, belief vector, or objective plan state.
7. High-stakes reasoning may use a richer ephemeral calculation over the current `AgentView`, but cannot store unbounded nesting or silently mutate the world.
8. The only way an actor learns about someone's inner state is through observable behavior and authorized communication (including the possibility of deceptive self-report).

### 6.4 Evidence acquisition and the temptation to cheat

A particularly dangerous implementation shortcut is to compute `ModelOfB` by reading B's `Player` struct and then add noise. **Reject it.** Noise added after reading truth is still an omniscience side channel, especially in rare or binary situations.

Correct pipeline:

```text
A saw B hear F at a meeting     ──► evidence of possible B knowledge
A heard B repeat F correctly    ──► stronger evidence B knows F
B publicly planned around F     ──► evidence B relies on F
B denies F                      ──► evidence B denies F, not proof of B ignorance
A observes B act inconsistently ──► competing hypotheses: changed mind,
                                     hidden incentive, mistake, deception
```

Use the same evidence/source primitives the current belief system already records. Do not automatically know that someone's quoted statement is sincere, or that the speaker's own memory is correct.

**Noninterference test:** in two different worlds, secretly change B's actual belief about F while leaving everything A could legitimately see unchanged. A's mental model and decision must remain bit-for-bit identical. Repeat this for hidden goals, hidden affinities, secret guild policies, undisclosed inventories, and private conversations.

### 6.5 Updating models: bounded inference, not full-blown Bayesian explosion

Evidence suggests interpreting other people's actions as approximations to rational goal pursuit (Baker et al., 2009) and the imperfect anchoring of one's predictions on one's own knowledge (Epley et al., 2004; Nickerson, 1999). The implementation should encode that general structure without claiming fine empirical calibration it does not possess.

Suggested update modes:

**Mode A — rule-based certain structural evidence.** If A watched B receive a clearly audible briefing, update A's estimate that B *has been exposed* to its contents. This still does not establish B believed it, correctly interpreted it, or retained it later.

**Mode B — weighted Bayesian-style finite hypotheses.** Maintain a small finite hypothesis set (e.g. `B wants reward`, `B wants protect friend`, `B wants avoid injury`) and update as B's actions are observed:

\[
P(H \mid O) \propto P(O \mid H) P(H)
\]

Implement in integer/fixed-point arithmetic or stable canonical lookup tables; record each likelihood-table family and weight in the content/calibration identity. Keep support on hypotheses that are plausible from **A's evidence**. Normalize deterministically with specified rounding/ties; reject overflow. The likelihoods are *game-model approximations* until empirically calibrated.

**Mode C — bounded forgetting/generalization.** An old inference loses confidence if unreinforced; contradictory experience revises it. Socially salient negative evidence can retain influence without permanently freezing a relationship.

**Mode D — predicted-response learning.** When A makes an offer to B, retain the response categories predicted, then later compare the observed response; update A's model. A refusal that A never heard of cannot update its predictor.

Use a typed `PredictionAudit` for analysis; don't make the analytics store authoritative truth for live controllers.

### 6.6 Strategic anticipation via existing considerations

Avoid replacing the `a2-agent` decision machinery. Add a small family of **subjective predictive inputs** to the current scoring/gating process. They should inform a real legal choice rather than overriding it.

Example for inviting B to an upcoming raid:

```text
Candidate actions from existing verb/opportunity machinery:
  Invite B / Invite C / Ask for briefing / Delay / Join another party

Subjective components:
  confidence(B knows required mechanic)
  predicted_acceptance(B, offered terms)
  predicted_reliability(B, assigned task)
  predicted_cost_if_B_defects_or_flees
  value_of_B_to_existing_shared_goal
  uncertainty_penalty for relying on low-confidence prediction

Decision:
  existing scored policy chooses action from legal candidates;
  actual B response arrives from B's own real policy and beliefs;
  A updates its prediction only after permitted observation.
```

**Mathematical template, not a mandated formula:**

\[
Q_A(a) = U_A^{\mathrm{direct}}(a) + \sum_{r \in R(a)} \widehat{P}_A(r \mid a, M_A(B)) \, \widehat{\Delta U}_A(r) - \mathrm{risk}_A(a)
\]

where `R(a)` is an explicitly bounded set of rough response categories such as accept, reject, counteroffer, delay, warn, cooperate, withdraw. `M_A(B)` is **A's** mental model of B. Responses are **predicted**, not read from B's hidden future or computed by secretly invoking B's true decision routine.

The simple version can use lookup tables and one-step expected values, not tree search. Deeper lookahead should only be considered if an actual decision-quality ablation shows clear benefits within performance budgets.

### 6.7 Where anticipation belongs (and where it does not)

**High-value integration points:**

- **Agreements and obligations:** Will a specific person accept a proposal, and do they have incentives to keep it? Can both parties discover acceptable terms?
- **Guild formation and leadership:** Whom will members support? Will they follow an order, defect, complain, or withdraw? Who should control a shared resource?
- **Raids:** Do others know the boss's technique, believe the briefing, have the equipment, understand the assigned role, and intend to show up?
- **Information markets:** What facts does the buyer plausibly lack? Will they trust the seller? Will announcing a fact destroy its sale value? Will the teller intentionally mislead?
- **Conflict and crime:** Is a threat credible? Does a witness know enough to identify an offender? Will a bribe buy silence? Will a rival retaliate?
- **Relationships:** What does the other person expect from a meeting, proposal, repair attempt, or apology? Have they interpreted the same promise differently?

**Avoid:** calculating other minds for every food bite, footstep, routine craft, equipment repair, or inconsequential encounter. Avoid making every model an exhaustive list of everyone encountered. Do not solve already-adequate economic behavior by introducing speculative psychology.

### 6.8 Second-order beliefs: specific role, strict limits

Second-order reasoning is valuable in sharply defined situations:

- A wants to know whether B realizes that A knows B leaked a secret.
- A decides whether to warn C, believing B has already warned C.
- An organizer wonders whether participants *think everyone else* knows the raid time.
- An informant expects that B will not accept a statement because B assumes A is biased.

Represent only the specific fact and person links needed; the actor should not recursively embed an entire copy of B's mind inside its copy of C's mind. A sparse `(owner, subject, other, fact)` tuple with bounded confidence/evidence and an explicit budget is sufficient for phase one.

If the first-order system does not show worthwhile behavioral effects at scale, **do not ship second order merely for theoretical completeness**.

### 6.9 Worked example: one false belief alters a raid

World state: an ambush hazard exists on a labyrinth approach. Scout S has discovered its location. Raider R did not receive the finding. Organizer O believes both did because the scouting report was posted while O believed R attended.

1. `World` knows the hazard and true attendance. Only the authorized perspectives of S, O and R contain their own observations.
2. O stores `model(R, knows hazard)` based on O's mistaken attendance inference.
3. O chooses a plan that assigns R the lead based on that model; its evidence records this attribution.
4. R's actual view lacks the hazard fact; R accepts, asks for clarification, hesitates, or makes a bad choice depending on their genuine policy, not O's prediction.
5. The approach has consequences through normal travel/combat mechanics, no pre-scripted disaster.
6. O later learns R did not know the hazard and revises its model. An analyst can reconstruct the **epistemic coordination failure** from O's attribution, R's actual view, and the outcome.
7. On a paired controlled run with the briefing definitely reaching R (or O making an appropriate verification call), the failure mode changes for causally explainable reasons.

**Minimum acceptance:** O's decision genuinely depends on its *model of R*, not on an injected story flag or the server's read of R's actual beliefs. The noninterference fixtures must pass.

## 7. PsychSim-inspired validation and calibration

### 7.1 Micro-world test suite

A small deterministic scenario library, independently executable before any 200-person Worldlab runs:

1. **False belief:** A knows route X is blocked, B doesn't; A predicts B incorrectly until evidence arrives.
2. **Knowledge projection:** A erroneously assumes B knows what A knows; under better communication evidence, the error reduces.
3. **Credible testimony:** B repeats a high-reliability witness; recipient updates belief more than when hearing an equally confident known liar, all else held fixed.
4. **Two honest disagreement cases:** different evidence leads two agents to different beliefs without corruption.
5. **Strategic misinformation:** Liar predicts target's interpretation, but cannot obtain target's mind; lie backfires or succeeds by normal evidence/credibility rules.
6. **Promise reliability:** a history of kept or broken *relevant* promises updates a predicted commitment response; no direct omniscient trust shortcut.
7. **Counteroffer:** two actors with partly overlapping utility can reach a mutually acceptable exchange, compared with baseline.
8. **Sunk trust test:** old grudges may change behavior, but credible repair evidence can alter beliefs; no permanently locked social state.
9. **Higher-order coordination:** A assumes that B assumes C received an order; mistaken common knowledge affects a joint plan; correction propagates through legitimate messages.
10. **Prediction error:** log expected response and observed response; learning reduces error in a controlled stationary repeated interaction, without requiring perfect prediction in stochastic interactions.
11. **Substitution:** if C is otherwise comparable but honestly briefed, an organizer can rationally choose C; test genuine utility contribution rather than hard-coded selection.
12. **Privacy:** change every unknown private attribute behind two observationally equivalent scenarios; predicted action and model must remain identical.

Each fixture specifies the subjective observations at each time; initial model hypotheses; target command; actual resolver outcome; causal trace; expected model update; and negative cases. Include tests for stale observations, delayed messages, dead participants, interrupted plans, and saved-run restoration.

### 7.2 Measurement of model quality

On synthetic, fully specified fixtures, target **100% invariant correctness**: no hidden leakage, valid probability normalization, no invalid role/entity IDs, reproducible replay, deterministic ties and bounded queries. On realistic simulations, report rather than blindly maximize:

- **Prediction coverage:** share of consequential choices for which a model was available versus `unknown`.
- **Calibration:** among predictions in a confidence bucket, how often did the *observable* predicted outcome occur? Show uncertainty intervals and sample counts.
- **Brier-style error or categorical loss:** choose a strictly specified integer-friendly score and preserve independent evaluation (floats permitted in analysis if allowed).
- **Value of information:** how many avoidable mistakes change under a lawful briefing or question, without granting secret truth?
- **Behavioral differentiation:** distribution of the same social offer across actors with different legitimately learned histories.
- **Uncertainty hygiene:** how often strong predictions are made from inadequate evidence.
- **Decision impact:** proportion of relevant actions where newly added predictive terms actually affected candidate ranking/acceptance.
- **Cost:** time, allocations, saved bytes and index churn per model update or active decision.

Do not define success as “agents correctly guess the hidden true state,” because some hidden states are structurally unidentifiable to them. Measure whether their beliefs are calibrated to *their evidence* and whether their decisions improve in scenarios where information is obtainable.

### 7.3 Controlled ablations

At minimum compare:

- Existing baseline agent with no mental modeling.
- Knowledge attribution only.
- Knowledge attribution + inferred goal hypotheses.
- Plus response prediction for high-stakes acts.
- Plus optional sparse second-order modeling.

Use identical content/initial conditions/seeds/inputs for paired experiments and report the changed choices. An additional feature level must earn its ongoing simulation cost with a specific beneficial difference. Prefer a simpler level if adding more nesting primarily produces CPU work or ungrounded confidence.

---

# DIRECTION III — CLOSE THE NEIGHBORLY / MINERVA GAP

## 8. The core problem: plausible lives can still be narratively empty

The problem is not simply missing marriages, professions, guild charters, crimes, arguments or storylets. A simulation can have all of them and still produce repetitive chronicles, because the choices are independent, interchangeable, costless, or without enduring consequences.

The correction is to improve **the structure of interaction**:

- finite but intelligible shared resources and opportunities;
- interests that only partly align;
- dependencies between specializations;
- meaningful risks, uncertainty and opportunity costs;
- credible commitments and sanctions;
- information that can be acquired or strategically withheld;
- public/private reputations grounded in acts;
- collective endeavors where success is not the sum of isolated individual victories;
- institutional responses that persist and alter later incentives.

Aincrad2 already has many such mechanics. The coding agent must first prove which connections are weak **in actual saved runs** before adding more. This is a *systems-integration and measurement campaign*, not a wish list of narrative mechanics.

### 8.1 The definition of a meaningful emergent episode

An episode has **dramatic potential** when it involves several of the following, all actually supported by events:

1. **A situated want:** someone pursued a goal with a concrete resource/person/safety stake.
2. **A constraint:** an obstacle or competing priority made an alternative costly.
3. **A decision:** an agent took one of at least two viable legal actions, with recorded reasons.
4. **Interaction:** other actors were affected, learned, responded, or withheld cooperation.
5. **Consequence:** the outcome changed survival, access, material conditions, relationships, abilities, commitments, or subsequent opportunities.
6. **Persistence:** someone carried the consequence into a later choice.
7. **Interpretation:** at least one character or observer can reconstruct the thread with appropriately bounded evidence.
8. **Specificity:** the episode is distinct from a hundred interchangeable “worked, met, fought, rested” loops.

This is an evaluation construct, not an instruction to require every episode to be tragic or morally charged. A difficult rescue, a successful guild loan, a quiet reconciliation, or an altruistic mentor may be more interesting than gratuitous betrayal.

## 9. Focus pressure on Aincrad's existing existential objective

The 100-floor death-game premise already supplies a credible macro objective. The current repo's nearer-term qualification is more modest: 200 participants and three floors, then 500/five and 1,000/ten, with later content incomplete or uncalibrated. The current boss difficulty targets prepared small companies; do **not** falsely assume the proposed mammoth coalition endgame is already implemented.

For current scope, experiment with pressures that are **causally relevant to coordinated survival**:

### 9.1 Raid coordination as a public-goods and trust problem

A floor clear benefits the surviving society, but preparation imposes asymmetric personal costs. One person scouts, another buys supplies, another repairs armor, someone takes the most dangerous role, and someone stays behind to provision.

Design questions to answer mechanically:

- Why would an adequately capable person join a risky raid rather than stay in a safe lucrative profession?
- Why would the supplier trust a group to pay or reciprocate later?
- Who has the authority to set plans, change roles, and decide when to launch?
- How do less powerful participants express dissent, withdraw, or demand fair terms?
- Can groups function when individuals disagree about what the boss can do?
- Do successful raids strengthen cooperation, or can uneven rewards destabilize alliances?
- Do failed raids produce learning, blame, grief and institutional change *only if the evidence supports them*?

**First step:** inspect `docs/GUILDS.md`, guild and raid verbs, group commitments, `docs/agents.md`, and Worldlab records to see how much of the above is already modeled. Add new state only for a demonstrated missing causal bridge, e.g. a real role assignment that affects actions, a public recorded pledge, or an accountable contribution claim. Do not invent a new “guild teamwork meter” if attendance, role execution and material support already suffice.

### 9.2 Threshold-based participation and collective action

Use Granovetter's insight *as a candidate mechanic*, not an imposed sociological law. An actor may require different evidence of committed fellow raiders before volunteering, depending on risk tolerance, trust, role and benefit. Thresholds depend on **the actor's perceived number and reliability of sign-ups**, not the omniscient roster.

Illustrative decision factor:

```text
My perceived committed frontliners: 2
My believed minimum safe frontliners: 3
Can I verify a third?       → ask / postpone / negotiate protection
Do I trust the third?        → contact them / gather evidence
How costly is delay?         → preparedness versus floor-wide urgency
```

This should lead to genuine coordination cascades and failures when conditions warrant, but not mechanically prevent lone heroism or force every party into a specific size. An actor's willingness remains a legal personal choice governed by its existing utility/intention model.

**Experimental hypothesis:** under appropriate danger and limited shared knowledge, verified commitments should yield more reliable coordinated attempts than raw unverified head counts. Test that claim. If the result does not materialize, remove or revise the primitive rather than force the floor-clear number.

### 9.3 Scarcity, specialization and exchange

The game already models professions, crafting, provision, knowledge markets, skill slots, and finite hunting opportunities. Improve their **coupling** before inventing new resources:

- A craft upgrade matters because it changes real combat readiness, not because it creates a journal entry.
- An ingredient shortage matters if it forces substitutions, procurement, negotiations or rationing, not if the NPC repeats the same crafting failure forever.
- A reconnaissance fact has real value when incorrect beliefs predict different tactical outcomes, not just when it sells for col.
- A healer's or scout's reputation should depend on observable service, competence, and reliability, not an authored “legendary healer” role.
- A specialist's absence should be costly in a bounded, substitutable way that society can respond to; avoid single-character hard locks and unavoidable progression softlocks.

Use the existing Worldlab ablation machinery: if removing the market, crafting specialization, information trade, cooking service, medical treatment or guild institution does not change any meaningful outcome, that's a concrete integration problem. Investigate evidence and game mechanics before adjusting tuning parameters.

### 9.4 Institutions as memory and incentive, not decorative memberships

A useful institution preserves some coordination knowledge beyond one person's immediate plan: a common rule for rewards, assigned responsibility, enforcement, shared reserves, or a dispute-resolution process.

Start from already implemented guild membership/authority, reputation and obligations. Test possible extensions in increasing order of complexity:

1. **Explicit public claims and acknowledgments:** who promised what, witnessed by whom, under what terms? Use existing commitments and message/receipt mechanisms.
2. **Contribution records:** who supplied goods, knowledge, risk-taking, training or rescue in a shared endeavor? Use real ledger/deeds; explicitly distinguish self-reported claims from validated contribution.
3. **Dispute/repair opportunities:** can people contest contribution, negotiate restitution, call on witnesses, forgive, withhold future cooperation, or exit using ordinary legal acts?
4. **Institutional memory:** can later members learn rules, broken precedents and past outcomes through authorized guild records rather than omniscient knowledge?
5. **Adaptation:** after a failed raid, can members genuinely choose to alter terms, recruit differently, replace leadership, retrain or improve briefing procedures?

No arbitrary “guild ethics score,” no invisible director selecting a corrupt leader, and no historical event inserted to make an institution look alive. Decisions must flow through known social/transaction mechanisms and preserve dissent and individual agency.

### 9.5 Competing interests without requiring villainy

Conflict can be morally ordinary:

- a scout needs payment for dangerous work but the guild has limited reserves;
- a healer chooses between a wounded friend and a scheduled raid;
- a leader prioritizes speed while a cautious member values survival;
- a fighter resents unequal risk even though the leader followed agreed policy;
- two groups disagree because their maps and scouting reports differ;
- a merchant resists donating supplies because it threatens their livelihood;
- people argue about whether to replace a respected but ineffective organizer.

Such conflicts often generate more believable stories than multiplying crimes. A single constraint can interact with trust, social knowledge, finance, commitments, and tactical preparedness without creating five new meters.

### 9.6 Don't import Neighborly's coarse model indiscriminately

Neighborly deliberately approximates whereabouts and social contact for multigenerational settlement runs. Aincrad2's simulation requires exactness when decisions depend on travel timing, labyrinth hazards, equipment custody, boss attempts or irreversible death. Instead of globally coarse-stepping the world:

- Preserve authoritative exact events and state wherever they determine consequential outcomes.
- Consider sampled/coarsened **candidate discovery or social encounter opportunities** only if they have a clearly measured cost and do not lie about who was actually present.
- Any coarse model must be deterministic, causally independent of camera position, and honest about aggregation. Never write an aggregate as though it were a specific witnessed act.
- Realize effects only through legal world resolvers. Coarsening must not allow a claimed encounter to move money, produce a promise or expose a secret absent the required actual interaction.

## 10. Evaluation: emergent history as an empirical property

### 10.1 Separate simulation outcomes from presentation outcomes

At least three evaluation lanes are necessary:

**Lane A — mechanical/structural:** the world runs, people pursue goals, viable social coordination occurs, costs and rewards resolve correctly, there are meaningful response alternatives, populations can potentially clear floors, and no invisible help manufactures success.

**Lane B — cognitive/social:** knowledge spreads along plausible paths; mistakes and beliefs change decisions; people respond to trust, incentives and risk; institutions have observable effects; model predictions and revisions are coherent; social groups are not all interchangeable.

**Lane C — narrative/reader:** chronicles truthfully identify interesting threads; motivations and consequences are understandable; lives feel specific; text is not repetitive; important stories aren't buried; readers can retell an actual personal trajectory. Lane C must not drive Lane A by changing simulated history.

An improvement in the observer's prose alone does not demonstrate richer society. An increase in observed conflicts alone does not demonstrate better storytelling. A higher floor-clear rate alone does not demonstrate realistic collective action.

### 10.2 Proposed Worldlab measurement schema

Add or extend a compact *analysis-only*, derived report. Fields and names below are **proposals**:

| Family | Metric | Interpretation / limitation |
|---|---|---|
| `causal` | attributable direct cause coverage by event kind, source typed, chain length, false/incomplete reasons, unknown provenance | High coverage is good only when edges are semantically justified. |
| `epistemic` | differences between character-held facts and truth; source/hop distribution; correction delay; mistaken-identity incidence; leak test failures | Some wrong beliefs are necessary; zero mismatch would suggest omniscience. |
| `story-understanding` | distinct justified subjective interpretations; evidence support; overlap/disagreement between agents; interpretations used in decisions | Avoid maximizing count through duplicative storylets. |
| `theory-of-mind` | relevant model coverage; predictive error/calibration; decision-rank impact; prediction revisions; unsupported confidence | Improve information-sensitive behavior, not mind-reading accuracy. |
| `social` | repeated ties, tie depth, reconciliations, meaningful aid, broken/kept obligations, cross-guild trade, trusted intermediaries | Counts must include denominators/exposure and diversity across people. |
| `institutions` | actual votes/orders/sign-ups/role assignments fulfilled; training/coordination adaptations; contribution disputes resolved | Avoid measuring ceremonial events with no impact. |
| `collective-action` | perceived versus actual readiness, verified commitments, coordination failures, recruit delays, casualties/recovery after raids | Don't optimize clear rate by lowering difficulty. |
| `history` | number of distinct long causal threads per person; fraction of significant events retellable in context; repetitive activity share; evidence-backed consequence rate | Beware of long chains that are merely administrative bookkeeping. |
| `agency` | legally available meaningful alternatives, refusals, no-op decisions, forced actions, irreversible cost imposed without information | More social drama at the cost of player/agent agency is not progress. |
| `performance` | saved bytes, retained evidence, memory per actor, query cost and decision cost, run/checkpoint duration | Must meet actual project budgets. |

All metrics require exact definitions, fixture tests, null/missing-coverage status, stable ordering, and reproducible report schema versions. Prefer the existing `worldlab health`, matrix, and report contracts to a disconnected new dashboard.

### 10.3 Ground-truth reconstruction and human reader tests

For every sampled historical episode, a reviewer should be able to inspect:

1. the objective events and their source IDs;
2. relevant participants' *time-local* subjective observations;
3. their explicit then-held beliefs and intentions;
4. the actual legal alternative(s) and scored reason(s) for chosen actions;
5. the participants' subsequent encounters and changes in belief;
6. the observer storylet's exact supporting event IDs;
7. what the prose asserts, versus whether the facts actually support it.

Use at least two reading modalities:

- **Blind paired story reading:** readers do not know which run uses the new system; both use the same presentation/telling pack where possible, eliminating prose polish as a confound. Ask what happened, why, whether people seemed to have private perspectives, and whether consequences mattered.
- **Free retelling:** after reading one biography/episode, ask readers to recount its causal arc without prompts; score whether their account corresponds to actual source evidence and whether they can identify distinct motivations. Record inter-rater disagreement, sample seeds, and cases judged dull or incoherent.

Pre-register a rubric and evaluate a held-out batch. Do **not** train the simulation to match the reviewers' preferred fictional plot sequence. A world with legitimate uncertainty can produce ambiguous or anticlimactic outcomes.

### 10.4 Avoid Goodharting the storyteller

Forbidden success optimizations:

- Add a hidden multiplier that randomly schedules a betrayal whenever too few betrayal storylets have fired.
- Give the protagonist private information, extra chances, or destiny-based protections.
- Write an `Interpretation` to the canon chronicle and then use it as if the suspicion were a true crime.
- Increase the perceived number of choices by listing actions that the resolver silently ignores.
- Prefer tragic outcomes because they count as “dramatic” even when out of character or mechanically irrational.
- Tune world behavior on story-recognition match counts alone or tune authored patterns to perfectly describe one seed.
- Count ten repostings of the same gossip claim as ten independent witnessed crimes.
- Replace challenge/coordination with easier bosses to pass the population qualification.

Positive interventions are allowed **only** when they alter authentic causes: clearer incentives, usable information, credible promises, real risk, accessible negotiation, better agent planning, or a physically meaningful service.

## 11. Society-level experimental hypotheses

The coding agent must implement each hypothesis as a *controlled, falsifiable experiment*. Mechanic proposals are conditional on what source inspection and baselines show.

| Hypothesis | Change to investigate | Paired evidence supporting it | Counterevidence / rollback condition |
|---|---|---|---|
| H1: Information bottlenecks matter | Explicit legitimate briefing acquisition and estimated partner knowledge | Fewer preventable surprises after verified knowledge, with no truth leak | No change in choices, or everybody becomes omniscient |
| H2: Commitments produce cooperation | Verified attendance/role obligations, reasoned refusal or negotiation | Better reliability and preparedness without suppressed freedom | Participation is mechanically coerced or roles don't change actions |
| H3: Personal history matters | Bounded remembered episodes interpreted in planning | Same offer elicits different defensible responses from different histories | Arbitrary drama labels or stale-memory hallucinations dominate |
| H4: Credible witnesses matter | Provenance and secondhand source reliability used in choices | Information brokers/scouts earn situationally justified reputation | A lie is detected by peeking truth; source reputation never changes |
| H5: Diverse threshold distributions matter | Risk/participation thresholds over perceived sign-ups | Real coordination cascades, bargaining, and rational delays | Permanent deadlock in ordinary prepared three-person fights |
| H6: Institutions learn | Observed failure can lead to voted briefing/role-policy changes | Later raids use actually different policies; causal explanation available | Instant unexplained policy jumps or hard-coded progressive success |
| H7: Care and production change survival | Supply/healing/training agreements influence actual readiness | Cross-subsystem ablation changes casualty/readiness without easing battle | Pure cosmetics, runaway inflation, resource softlocks |
| H8: Narrative recognition is faithful | Observer and subjective episodes carry explicit evidence | Better grounded retell and cause reconstruction | More patterns but worse truthfulness or significant-event recall |

Use counterfactual variants with minimal isolated mechanical differences. Track unintended consequences, particularly increased deaths, social exclusion, exploitation of weak agents, pathological punishment cycles, unbounded chatter, raid no-shows and cognitive work spent on unimportant issues.

---
# CAMPAIGN EXECUTION — AGENT WORK PACKAGES

## 12. Scope correction from the deeper source audit

**Do not treat aincrad2 as lacking generic gossip, institutional politics, or event history.** Its present documentation already describes source-aware misinformation (including withheld citations, provenance roots, corrections, misinformation reliability separate from inferred malicious intent), guild constitutions, councils and assemblies, votes, private backing pledges, legitimacy separate from affection, dependency, coercion, schisms, mergers, poaching, group treasuries, guild-owned goods, and socially weighted combat orders. The existing game is meaningfully closer to a symbolic society simulator than a generic agent platform.

In particular:

- `docs/knowledge-and-social.md` describes `EvidenceStatus` with origin/asserter, observation time, up to five delivery receipts, four supporting roots, repetition handling, and `cite_source=false`; it distinguishes receiving a claim from observing its truth. It supports confidence, independent corroboration and source-reliability change without automatically interpreting an incorrect report as intentional deceit.
- `docs/GUILDS.md` explicitly forbids a collective guild mind, mandates individual subjective agency, describes four constitutions, scoped delegated authority, backing, votes, schisms, mergers, coercion, legitimacy, dependence and separately held standing.
- `docs/PERF.md` contains concrete hard budget documentation, including sampled world-state allocation under **393,216 bytes per player**, chronicle encoding under **2,048 bytes per player-day**, and an uninstrumented release simulation gate under **5 seconds per seed** for specified batch qualification. Consult the exact command/profile context before interpreting any of these values as universal timings; CPU measurements vary with hardware.

**Consequence:** the third research direction is predominantly an **integration/verification/pressure-design** task rather than an invitation to introduce a second guild, rumor, reputation or social-scoring system. The agent should explicitly attempt a *no-new-world-state implementation* of the society-pressure experiments first. A new primitive is justified only by an observed missing causal operation that cannot be expressed with the existing mechanics.

## 13. Package zero — executable baseline and dependency inventory

**Package ID:** `EI-00` · **Depends on:** none · **Required before production semantic changes**

### 13.1 Repository inspection

Inspect all relevant actual code, not only prose docs:

```text
crates/sim/src/{world,receipt,social,evidence,observation,mind,state,storylet}.rs
crates/sim/src/{guilds,guild_admin,guild_politics,guild_works,relationships}.rs
crates/model/src/{view,state}.rs
crates/agent/src/agent.rs
crates/agent/src/agent/{actions,methods,scoring,careers,social,cohesion,guild_*}.rs
crates/analysis/src/{history,stories,motive,biography,knowledge,notability}.rs
crates/story/src/{model,build,recognize,lint}.rs
crates/content/src/{native_chronicles,registry,definitions}.rs
crates/cardinal/ and content/rules/{world,story,telling}/
crates/protocol/src/{observation,turn}.rs
crates/worldlab/ and docs/{PERF,TUNING,STORY,STORYLETS,agents,GUILDS,knowledge-and-social}.md
crates/runtime/, crates/release/, docs/{RELEASE-FORMAT,RELEASE-WORLDLAB,STRUCTURE,PORTABILITY}.md
```

Discover renamed/split modules rather than relying on this list remaining exact. Build a single machine-readable inventory:

- Chronicle kinds, which are `caused`, which declare `decided-by`, their direct writers, retained evidence, and observer readers.
- Where the existing action/episode/resolver loses a decision's initiating fact, motivation or trigger reference.
- Every belief acquisition, contest, correction, propagation, serialization and projection route; all permitted knowledge visibility gates.
- Every relationship memory writer, memory-slot eviction rule and analysis consumer; mark mutable-slot references that cannot support historical explanations.
- All intentional world→view boundaries, all protocol fields, all command-validation sites and which ones allow external controllers to submit the same act.
- Every story-pattern compiler/matcher limitation, including exact cause-depth, negation, join-boundedness, story provenance and fixture contracts.
- Where guild votes, order refusal, help, disclosure, raids, backing and trust actually affect decisions; identify unmeasured or dormant authoring.
- All active budget and schema/version contracts.

**Deliverables:** `docs/research/EI-BASELINE.md`, `experiments/ei-baseline/README.md` or equivalent in current project conventions; one feature-gap matrix with categories *already supported*, *supported but unused*, *supported but unmeasured*, *partial/incorrect*, and *missing*. Include direct source file/symbol references and current commit SHA.

### 13.2 Baseline commands and evidence retention

Use the commands supported by the current checkout; the README documents:

```sh
make help
make ci
make run SEED=1 DAYS=90
make battle-check
make exercise
# For saved-run analysis, see `worldlab --help` and docs/worldlab.md.
```

For experiment design, use `worldlab experiment freeze/run/report`, `worldlab matrix`, `worldlab health`, `worldlab sample`, `worldlab why`, `worldlab verify` where appropriate to the current version. Run at least deterministic micro-fixtures plus a three-seed pilot before proposing calibration changes; use the established screen and held-out qualification process when evidence justifies a larger run. Preserve output paths, manifest/source fingerprints and incomplete-run failures.

**Baseline acceptance:** re-run at least the relevant project gates and capture all known failures **before** code changes, including current nonpassing world qualifications and storytelling review. An existing failing gate is not reported as newly broken; a newly failing invariant is not mislabeled pre-existing. If dependencies/tooling block a check, report exactly what could not be run and continue with targeted executable tests.

## 14. Package one — causal provenance contract

**Package ID:** `EI-01` · **Depends on:** `EI-00`

### Required implementation

- Define and document the new typed causal semantics and authoritative storage strategy. Test the existing direct-cause cap and event schema before choosing whether to extend `ChronicleEvent`, store a causality sidecar, or encode canonical typed reasons. **There must be one source of truth for each edge**; no drifting mirrored causal stores.
- Thread a bounded causal context through a representative vertical slice: direct observation → learning → concrete later action → resolver consequence. Reuse existing `DecisionBeliefUse`, `ReasonRef`, `EvidenceStatus`, `Intention` receipt and `PropagationRecord` where possible.
- Automatically emit provenance for actual action references and actual decision inputs, including learned knowledge and the original claim chain; ensure effectful resolver writers do not need to hand-guess earlier reasons.
- Preserve the crucial difference between fact assertion, observation, belief acquisition, inferred motive, executed plan and physical consequence.
- Build the read-only typed-cause index and CLI inspection; ensure long causal paths can be traversed offline with explicit caps and termination status, without changing authored story query depth silently.
- Require stable, executable tests for all introduced cause kinds and for absence of false edges.

### Dependencies and acceptance

Existing `docs/STORY.md` deliberately limits `because` to a chain of at most eight links. The campaign must either preserve this for existing story patterns and add a separate explicit longer traversal, or introduce a planned, versioned grammar/semantic change with fixture and performance qualification. **Do not silently expand a bound** or claim complete closure when a query was capped.

`EI-01` passes when a five- to ten-event knowledge/commitment/action/aftermath fixture has the exact expected typed DAG; an unrelated neighboring event has no edge; false testimony does not create a false real-world incident; snapshot/restore and event ordering remain identical across repeated runs; all edge-cap overflow paths are tested.

## 15. Package two — subjective event memories

**Package ID:** `EI-02` · **Depends on:** `EI-01`

### Required implementation

- Introduce the smallest compatible typed subjective episode representation. Map it explicitly to existing `Belief`, `EvidenceStatus`, `Source`, `Relationship::Memory` and any existing event/memory projection; specify which facts remain unmodified.
- Store events/claims only when actually perceived, heard, read or inferred through allowed evidence; classify the acquisition mode.
- Preserve remembered proposition and attributed roles as **known then**, including omissions/uncertainty, rather than carrying a full canonical event object into the controller.
- Define deduplication between hearsay copies, independent witness confirmations and fresh direct observations. Do not reuse naive `noisy-OR` on repeated rumors without the existing root/repetition logic.
- Define finite retention, salience and association policies grounded in currently meaningful memory/cognition capacities, not a parallel unbounded memory stack.
- Expose optional, versioned fields via `a2-protocol` and borrowed `AgentView`, with same-authority semantics for heuristic and external controllers. Establish a method for converting to the owned observation without losing evidence, provenance or ordering.
- Ensure old decision reasons retain stable evidence even after belief eviction, a relationship disappears, or memory ring slots are reused.

### Mandatory counterexamples

Test: unseen theft; false accusation; untrusted messenger; two hearsay copies from same root; genuinely independent corroboration; secret raid briefing; partial visibility; stale map; discovered lie; corrected attribution; death of witness; save/restore across a belief revision; a message delivered at same simulation minute as its contradictory correction.

`EI-02` passes only if every subjective projection is provably composed from lawful observational inputs; no access path from a private episode reference to hidden canonical event fields exists; bounded retained memory is enforced under worst-case social churn; and the old belief/relationship behavior remains coherent.

## 16. Package three — subjective episode interpretation and authoring

**Package ID:** `EI-03` · **Depends on:** `EI-02`

### Required implementation

- Implement a pure read-only subjective matcher with bounded patterns, role binding, time windows, evidence arrays, truth-status/unknown handling, and deterministic ordering.
- Compile subjective patterns from Cardinal/world-content authoring, or a carefully justified alternative within the existing **single-source content tree**. Do not load the observer story pack as a live-decision dependency.
- Keep `a2-story` observer patterns inert; if sharing matcher primitives, extract a pure leaf dependency with explicit boundary tests so agent code cannot import the global objective chronicle.
- Add at least **three** shipped use-case patterns with real decision influence, not just syntactic support: one about broken cooperation, one about repeated aid or reliability, and one about a disputed or secondhand incident.
- Add a way for a current `AgentView` to explain `what I think happened and on which memories I rely`, without an inspector leaking truth to the controller.
- Integrate these outputs into existing scored offers/plan considerations so they can change actual action selection and carry stable decision evidence.

### Acceptance

**Fixture pair:** same real events, different first-hand/hearsay exposure → two people legitimately form different episode interpretations. **Ablation pair:** remove the personal memory or event relation → interpretation cannot match. **Read-only proof:** toggling global observer storytelling patterns and telling templates leaves authoritative simulation state and decisions unchanged. **Noninterference:** changing hidden truth not reflected in observed evidence cannot change subjective matches. A complete decision-trace test shows an interpretation changing an actual legal act, with later consequences in the chronicle.

## 17. Package four — attributed knowledge and inferred goals

**Package ID:** `EI-04` · **Depends on:** `EI-02`; benefits from `EI-03`

### Required implementation

- Create bounded `MentalModel` or equivalent structures in owned actor cognition, filled exclusively from that actor's authorized observation.
- Start with `L1-K` knowledge attribution and a small number of `L1-G` goal hypotheses. Include source-confidence, unknown, contradiction and expiry semantics.
- Use current social source reliability and witnessed actions; do not create an unrelated generic `trust` coefficient.
- Provide deterministic evidence-to-hypothesis rules and **separate** an actor's belief about a person's goal from the person's actual intention.
- Add model update on observed communications, selected social events, commitments, relevant choices and corrections; measure how frequently each one fires.
- Write a debugger that can explain `A predicts B knows F because...` without copying B's actual private state.
- Respect full turn, checkpoint and snapshot/restore semantics. Ensure the model's state is part of the appropriate authoritative save and hash if it affects future decisions, or demonstrably derives completely and deterministically from recorded state at each decision.

### Acceptance

All `§7.1` micro-world tests relevant to L1 knowledge/goal models pass. Perturbing B's true private knowledge while leaving A's observation fixed never changes A's model. Model creation/eviction is deterministic under tie/churn pressure. A per-actor cap is enforced in running worlds, not just unit fixtures.

## 18. Package five — bounded social anticipation and response learning

**Package ID:** `EI-05` · **Depends on:** `EI-04`

### Required implementation

- Implement a small, inspectable response-category estimator with explicit evidence and a fixed, audited bounded choice set.
- Start with exactly two high-impact verbs/use cases: (1) **raid invitation/role or briefing coordination** and (2) **one negotiation or trust-sensitive social agreement**. Select actions already implemented and observable before adding anything new.
- Integrate results with the existing utility considerations, gates, inertia, safety decisions, and normal proposal/response machinery. The selected candidate must continue to be a legal act; actual target response must come from that target's own separate decision.
- Preserve cases where a poor, mistaken model causes a natural error. Do not secretly bias actual target choices to match the predictor or reverse-engineer from target hidden traits.
- On observed outcome, update the predictor and retain an explainable prediction-versus-response audit artifact (live causal memory as needed; aggregate analytics derived offline).
- Try optional sparse second-order knowledge attribution **only after** measured first-order benefits; do not make it an unconditional required dependency.

### Acceptance

Controlled legitimate information changes a predicted response and may change the chosen action. A hidden-state-only perturbation cannot. No probability normalization, overflow, deterministic tie, checkpoint, or performance test fails. Paired tests prove the predictive terms are *decision-active*: candidates have distinct scores for explainable reasons, and removing those terms can switch the choice in at least one relevant fixture.

## 19. Package six — societal pressure and institutional consequence

**Package ID:** `EI-06` · **Depends on:** `EI-03`, `EI-05` for strongest trials

### Required implementation (evidence first)

1. Instrument the existing raid, guild, knowledge trade, crafting, recovery and social-commitment systems for genuine use, non-use, bottlenecks and causal depth. Classify weak links.
2. Establish scenarios where actors face differing but legitimate priorities: coordinated boss attempt, supplier compensation, untrusted scout, contested guild leadership, promise broken through incapacity, or unequal contributions. Use existing verbs/commitments/guild constitutions to the greatest extent possible.
3. Run ablations to show whether the present political and social structures actually alter outcomes. Only if a necessary causal operation is missing, add the smallest typed proposal/receipt/decision primitive to implement it.
4. Experiment with *perceived* thresholds for showing up to shared dangerous work. Avoid replacing the presently authored three-raider boss ask with a new compulsory large-group rule.
5. Keep consequences persistent across days and genuine decisions: material loss, grief, earned reliability, surviving relationships, learned knowledge, guild policy, readiness, or the ability to recruit again.
6. Ensure perverse incentives and regressions are measured: idle churn, irrevocable exclusion, unrealistic repeated gossip, needless persecution, permanent planning deadlock, exploitation of unrepresented actors, or survival regressions.

### Acceptance

At least **three completed causal stories** in distinct paired-seed fixtures, each with (a) real strategic disagreement, (b) legitimate individual choices, (c) actual consequences, (d) evidence for each relevant motivation, (e) later changed behavior and (f) an analysis-readable objective record. A four-person controlled case with no new political state counts as a stronger result than one requiring a dozen speculative meters. Worldlab ablations provide plausible causal attribution of the newly connected mechanics' usefulness.

## 20. Package seven — Worldlab methodology and reading-quality gates

**Package ID:** `EI-07` · **Depends on:** `EI-01`–`EI-06`

### Required implementation

- Extend existing `health`, `matrix`, `trace`, `why`, `sample`, `story`, and read reports rather than introduce isolated counters with incomparable data formats.
- Implement causal, epistemic, theory-of-mind, agency, institution and narrative-consequence metrics from §10.2 using actual records. Provide coverage indicators and distinguish not-applicable, unavailable, not-evaluated, and failed.
- Set up controlled overlays/ablations for *each package* and a combined candidate. Respect project requirements for seeding, independent held-out runs, measured performance and unchanged boss difficulty.
- Preserve `make exercise`, ordinary determinism, scenario and story-recognition fixtures. Follow `docs/PERF.md` stop lines rather than replacing them with relative-growth excuses.
- Introduce a human-readable sample packet for blind narrative review: specific actor, events, beliefs, intended/actual choices, supporting evidence, motives, outcomes and the stories recognized, without flooding the reader with analysis-only debug codes.
- Reread the current `docs/CAMPAIGN-IMPROVE-STORYTELLING.md` gates and do not report a partial narrative improvement as full success. In particular, its historical report cites significant-event recall, specificity, retelling and page-size deficiencies. Benchmark comparable surfaces with the same source/telling packs.

### Acceptance

- The same source identity and seed produces the same world hash and saved run, including checked causal- and cognitive-state serialization.
- No agent accesses objective story matches or a private mental state it didn't receive through legitimate evidence.
- Every new metric points to precise proof events and does not claim evidence that wasn't recorded.
- Paired baseline/candidate reports distinguish effects due to new cognitive capabilities, social-pressure changes and prose changes.
- Human-review packet shows at least a meaningful sample of boring, failed and contradictory cases, not only attractive success stories.

## 21. Package eight — release, migration, and documentation closure

**Package ID:** `EI-08` · **Depends on:** all accepted packages

### Release and persistence requirements

Aincrad2 has canonical content fingerprints, engine identities, versioned binary formats, snapshots, saved-runs and source-free release consumers. Proposed changes may affect `SAVE_FORMAT`, the world pack format, `RUN_FORMAT`, wire `Observation`/`Turn` schemas, chronicle format, story pack version, or release compatibility depending on their exact design. Inspect those exact current format/version constants; **bump only what actually changes**, and provide explicit migration/rejection behavior.

Required tests:

1. Current versions refuse unsupported future fields/formats with clear errors.
2. Any new state round-trips and hashes exactly at restored checkpoints; stale causal ID links or memory refs cannot silently point to the wrong person/event.
3. Source-free `worldlab` consumer can inspect a new release and regenerate its verified chronicle with its own compatible executable.
4. The immutable six-pack release contract remains valid; any new content family is encoded inside an appropriate existing pack unless an explicit reviewed release-format change is unavoidable.
5. A currently pinned port does not silently consume new semantic formats. Preserve or intentionally update portability contracts and the engine requirement. Do not “fix” parity by tuning the reference's world behavior or disabling stricter semantics.
6. Backward saved-run behavior is explicit: either a supported migrator that preserves intended meaning or a version error. A preserved executable is acceptable for old runs if consistent with the established release policy.
7. Observer story recognition can be rebuilt from retained canonical history; subjective inference can be resumed from its saved state/evidence without reaching into future events.
8. `make ci`, the relevant Worldlab/battle/story suites, and full defined quality gates pass, except genuinely pre-existing acknowledged failures separately documented.

### Final code/documentation deliverables

The campaign ends with:

- A concise architecture decision record: causality semantics, subjective evidence, model-of-other boundaries, and reasons for not importing a Turing-complete DSL.
- Updated `docs/agents.md`, `docs/knowledge-and-social.md`, `docs/STORY.md`, `docs/architecture.md`, `docs/STRUCTURE.md`, `docs/worldlab.md`, `docs/PERF.md`, `docs/TUNING.md` and protocol/release docs as warranted by actual changes.
- A content-authoring guide with compiled examples, positive/negative fixtures, failure diagnostics and explanation examples.
- An objective/subjective chronicle comparison guide with concrete privacy-safe `worldlab` commands.
- A before/after experimental report, including changed decisions, no-change cases, known limitations, budgets, and screenshots/HTML packets only when generated by existing reporting machinery.
- A findings register explicitly classifying **fixed**, **reproduced but deferred**, **unsupported**, **no measurable benefit**, and **regression introduced**.
- An implementation backlog for additional patterns, goals, and institutional actions **only after** the core behavior is qualified.

---

## 22. Acceptance gates — unambiguous

These gates are meant to be executable wherever possible. Mechanism thresholds from external papers are *not* disguised as gameplay balance requirements. All hard numerical performance gates must use current repository declarations.

### G0: Existing invariant preservation

- Zero newly introduced causal-state nondeterminism across duplicate runs, replay, snapshot restore, platform/port conformance fixtures and ordering tests.
- No unauthorized dependency edge from simulation/agent code to objective observer-story recognition.
- No new authoritative decision path depending on a model or source not available in that controller's legal view.
- No forced narrative event, artificial plot outcome, protagonist exceptionalism or silent weakening of old parser/format checks.

### G1: Causal correctness

- **100% exact** expected edge set on constructed fixtures for all new cause types, with negative tests for false links and invalid references.
- The causal DAG is acyclic and ordered; typed links have verifiable source decisions/evidence; stale plan actions cannot reuse old triggers.
- Queries disclose when depth/size bounds prevent complete traversal. At least one long-chain fixture demonstrates full offline trace beyond the existing story-pattern depth, without an unbounded live recursion.

### G2: Subjective correctness

- **100%** privacy/noninterference tests for equivalent observations under varied hidden worlds.
- Every interpreted episode used by an agent has a legitimate acquisition path and supporting version-stable evidence.
- Hearing a false claim, witnessing an event, repeating a rumor, reading a guide and learning of a correction produce semantically different memory/provenance states.
- Prose distinguishes *perceived*, *reported*, *suspected*, and *canonically happened* where necessary; a false claim cannot be narrated as a factual crime on the basis of a subjective match.

### G3: Behavioral impact

- At least one deterministic fixture for each shipped subjective pattern where it changes a lawful action, and a paired ablation where it does not.
- At least two consequential action families actually consume bounded mental models, with saved traces identifying the prediction inputs and alternatives.
- Contradictory social evidence updates beliefs rather than producing frozen, infallible conclusions.
- In realistic batches, use is observed and attributable; synthetic fixture pass alone does not close this gate.

### G4: Social emergence without artificial plot steering

- At least three distinct cross-subsystem trajectories meet the §8.1 criteria in controlled scenarios; the combined system produces understandable evidence-grounded personal differences in independently selected natural runs.
- No unbounded social encounter/reconsideration loops, duplicate copy-as-corroboration escalation, automatic accusations of intentional lying from incorrect facts, or compelled raid attendance.
- No consequential positive finding is based only on observer storylet count, prettier prose, or eased boss difficulty.

### G5: Performance and packaging

- The **currently declared** `docs/PERF.md` exercise/batch stop lines pass; new worst-case memory, event/chronicling, query and mental-model operations are specifically profiled at 200 and 1,000 agents where feasible.
- The source-free release and consumer replays are valid, pack and save format handling explicit, compatibility failures safe.
- A held-out report shows both measured improvement and harms, including uncertainty where the sample is too small.

### G6: Reader fidelity

- Old/current storytelling gates are not silently weakened; existing known misses are tracked.
- A blind evaluation separates real social changes from text-production changes, samples ordinary boring lives as well as salient events, and reports whether humans can accurately recount the motives and consequences of unfamiliar simulated characters.
- An external player/agent can receive the same allowed new opportunities, belief/interpretation information and legal actions as a native simulated controller. A feature usable only by the hardcoded native agent violates controller parity.

**Go/no-go:** Every G0–G2 violation is a blocker. G3–G6 require measured evidence and honest exception reporting. A partial campaign may ship separately behind explicit content versions only if it passes its own upstream gates and does not assert completion of downstream work.

## 23. Essential end-to-end scenario suite

These should be implemented as deterministic tests plus longer Worldlab cases, not as hand-written stories inserted into runtime.

### S1 — The false accusation travels

A's theft is hidden. B accuses C. D hears, believes, forwards. E acts against C. C disproves accusation. D and E may revise differently. Verify truth vs report, causal path, memory updates, response variation and noninterference.

### S2 — The missing briefing

One scout discovers the boss hazard. Two people with different inferred attendee lists coordinate a raid. Errors arise from mistaken common knowledge. A verifying speech act changes the available information; actual tactical consequences follow existing combat/dungeon rules. The scene must not automatically make the raid fail.

### S3 — The promise that couldn't be kept

A agrees to provide protective gear. Injury or supply shortage genuinely prevents fulfillment; B interprets it as betrayal; witness C understands the original difficulty; D judges A using gossip. The system distinguishes observed breach, inferred motive, sincere apology, coerced absence and fact-based correction.

### S4 — Rescue remembered and reciprocated

A saves B in a dangerous encounter, incurring real cost. B later faces a choice: help A at personal expense or prioritize an obligation. Test memory salience, competing goals and independent agency, with no forced reciprocal action.

### S5 — Guild authority contested

Existing constitution, backing pledges, standing and votes determine a leadership challenge. Different actors form conflicting models of who will support whom. Vote and post-vote outcomes follow present code; no new universal guild mind. Test alleged plot versus real plot knowledge, private conversations and outcome-driven trust revision.

### S6 — The price of information

A broker sells a legitimate scouting report; B may already know it, and A predicts B's knowledge imperfectly. A dishonest copy creates misleading claims. Price, trust, map access and boss readiness must all be mechanical and inspectable. Prevent readout of hidden knowledge in any buying decision.

### S7 — Institutional learning after defeat

A raid loses to a genuine mechanic. Survivors and observers carry incomplete evidence; some blame commanders, others question their own preparations. Through existing meetings, orders, message sharing and new legal actions only if necessary, a later raid changes a tactic. Measure whether the change improves outcomes without secretly lowering boss difficulty.

### S8 — Anti-story fixture

A town engages in ordinary work, trade and friendship without crises. The director must **not** manufacture a scandal or drama. It should tell modest real events appropriately, leave weak patterns unmatched and preserve work/life agency. This prevents a generator from learning that maximum chaos is success.

### S9 — Invisible facts and adversarial parity

Create paired worlds differing only in hidden guilt, private romantic feelings, another player's unshared map discovery, or covert guild backing. Run the same native and external-view controllers. All A-visible perspectives, A's inferences and A's decisions must match until lawful information reaches A.

### S10 — Worst-case boundedness

Many participants repeatedly exchange reports, copy guides, join and leave guilds, change plans and accumulate overlapping history. The live matcher may only access capped personal memory/evidence sets; causal recorder must remain within its per-event and storage budgets; long offline trace queries terminate with disclosed completeness. Replay and source-free saved-run inspection must work on this load.

---

## 24. Task graph and stopping rules

```text
EI-00  Source audit + baseline
  |
  v
EI-01  Typed causal provenance --------------+
  |                                         |
  v                                         |
EI-02  Subjective episodic evidence         |
  |                     |                   |
  v                     v                   |
EI-03  Subjective       EI-04 Mental models  |
       pattern            |                 |
       recognition        v                 |
          \----------- EI-05 Prediction -----+
                         |
                         v
                   EI-06 Social experiments
                         |
                         v
                   EI-07 Worldlab evaluation
                         |
                         v
                   EI-08 Port/release/docs
```

These are **reviewable changesets**, not necessarily one PR per title: split heavy infrastructure further if required. Implement **vertical behaviors**, not empty frameworks. Every change must come with regression tests and a specific source-backed behavioral contract.

**Stop/rollback conditions:**

- If an implementation path requires an agent to read other people's private state, reject the path and redesign the view boundary.
- If a new pattern language lacks statically bounded execution or its memory queries leak truth, stop the DSL expansion and return to a smaller subset.
- If performance exceeds the project stop line, profile and fix before adding more features; don't raise the limit without separately justified review.
- If a societal mechanic only improves observer match counts but not participant outcomes or reader understanding, do not expand it.
- If adding deeper theory of mind yields only marginal benefit but significant CPU/memory cost, retain first-order modeling and defer second-order features.
- If the current world already implements a mechanism (votes, pledges, rumors, loyalty, source reliability), focus on integration tests and information-sensitive choices instead of introducing new parallel state.
- If the project intentionally broke compatibility with old source-free releases, bump version and reject explicitly; never silently misinterpret preserved lives.

**Unattended execution policy:** read `AGENTS.md` and the repo's testing/decision conventions at the current revision; work sequentially through package prerequisites; run regression tests and periodic batches; keep a current findings ledger; keep versioned schemas and docs synchronized; never mark a pending seed/human read as passed; commit reviewable increments when authorized by the execution environment. Do not require the owner to answer design trivia: apply the scope-minimizing default in this document and document consequential choices.

## 25. Research and source index

**Viv, primary**

1. Viv project: <https://github.com/siftystudio/viv> — project scope, source availability/license, packages and active documentation.
2. Viv overview: <https://viv.sifty.studio/introduction/> — action selection, reaction queues, plans, individual memories, dual-domain querying and story sifting.
3. Viv runtime causal semantics: <https://viv.sifty.studio/reference/language/20-runtime-model/> — five direct cause sources, knowledge manager, memories, location assumptions and host adapter.
4. Viv query reference: <https://viv.sifty.studio/reference/language/15-queries/> — objective or personal memory domains, causal ancestry, salience and associations.
5. Viv pattern reference: <https://viv.sifty.studio/reference/language/16-sifting-patterns/> — action-sequence pattern language.
6. Viv plans: <https://viv.sifty.studio/reference/language/17-plans/> — phases, reactions and resumable orchestration.
7. Viv story tour: <https://viv.sifty.studio/introduction/tour/> — revenge, testimony, inscription and long-lived causal storyline.
8. James Ryan, *Curating Simulated Storyworlds* (2018): <https://viv.sifty.studio/background/curating-simulated-storyworlds/>.

**PsychSim and social cognition, primary**

9. D. Pynadath & S. Marsella, *PsychSim: Modeling Theory of Mind with Decision-Theoretic Agents* (IJCAI, 2005): <https://mlanthology.org/ijcai/2005/pynadath2005ijcai-psychsim/>.
10. PsychSim model documentation: <https://psychsim.readthedocs.io/en/latest/modeling.html>.
11. C. Baker, R. Saxe & J. Tenenbaum, *Action understanding as inverse planning* (Cognition, 2009): <https://doi.org/10.1016/j.cognition.2009.07.005>.
12. R. Nickerson, *How we know—and sometimes misjudge—what others know* (Psychological Bulletin, 1999): <https://doi.org/10.1037/0033-2909.125.6.737>.
13. N. Epley et al., *Perspective taking as egocentric anchoring and adjustment* (JPSP, 2004): <https://doi.org/10.1037/0022-3514.87.3.327>.

**Society and emergent history, primary**

14. Neighborly repository: <https://github.com/ShiJbey/neighborly>; Shi Johnson-Bey, Mark J. Nelson & Michael Mateas, *Neighborly: A Sandbox for Simulation-Based Emergent Narrative* (IEEE CoG, 2022): <https://doi.org/10.1109/CoG51982.2022.9893631>.
15. Minerva repository/author design rationale: <https://github.com/ShiJbey/minerva> — important caveat: unfinished, archived, author's qualitative diagnosis, not validated superiority.
16. Talk of the Town and knowledge paper: <https://github.com/james-owen-ryan/talktown>; Ryan et al., *Toward Characters Who Observe, Tell, Misremember, and Lie* (AIIDE, 2015): <https://ojs.aaai.org/index.php/AIIDE/article/view/12825>.
17. M. Granovetter, *Threshold Models of Collective Behavior* (American Journal of Sociology, 1978): <https://doi.org/10.1086/226707>.
18. T. Schelling, *Dynamic Models of Segregation* (Journal of Mathematical Sociology, 1971): <https://doi.org/10.1080/0022250X.1971.9989794>.
19. E. Ostrom, *Governing the Commons* (1990); overview: <https://doi.org/10.1093/oxfordhb/9780199646135.013.29>.

**Aincrad2 code and binding documents (private links, accessible when connected with authorized repository access)**

20. Repository: <https://github.com/joshuarli/aincrad2> (checked at the SHA at top of document).
21. `docs/VISION.md`, `docs/architecture.md`, `docs/STRUCTURE.md`, `docs/RELEASE-FORMAT.md`, `docs/PORTABILITY.md` — architecture contracts.
22. `docs/knowledge-and-social.md`, `docs/agents.md`, `docs/GUILDS.md`, `docs/RELATIONSHIPS.md` — present belief and social/institution primitives.
23. `docs/STORY.md`, `docs/STORYLETS.md`, `docs/CAMPAIGN-IMPROVE-STORYTELLING.md`, `docs/story-reading/` — objective/subjective boundary, narrative grammar and actual quality constraints.
24. `docs/worldlab.md`, `docs/TUNING.md`, `docs/PERF.md`, `docs/ROADMAP.md`, `AGENTS.md` — experiment procedure, budgets, known and future acceptance states.
25. `crates/sim/src/receipt.rs`, `crates/model/src/state.rs`, `crates/sim/src/social.rs`, `crates/sim/src/evidence.rs`, `crates/agent/src/agent.rs`, `crates/model/src/view.rs`, `crates/story/src/recognize.rs`, `crates/analysis/src/history.rs` — source-verified baseline implementation sites.

**Research standard:** These references establish design precedents and motivation, not that any proposed mechanism has yet been implemented in aincrad2 or that a particular calibration parameter is psychologically validated. Every engineering choice must subsequently be tested against the actual engine, its constraints and actual outcomes.

---


---

# FINAL EXECUTION COMMAND

Implement the campaign above as live, tested Rust/KDL/Worldlab functionality. The entire research specification in **this same prompt** defines the gaps; do not respond that you need the author to define “Viv gap,” “PsychSim gap,” or “Neighborly/Minerva gap.” Do not merely produce another design document, list generic recommendations or create empty module scaffolding. Begin by inspecting actual current source and generating a baseline. Execute independently reviewable vertical slices until the stated gates are met or a concrete blocker arises. Honor repository permissions and external boundaries. Do not assert completion of work, benchmarks, human reads or format parity that you did not perform. Your final report must separate implemented-and-tested, implemented-but-not-qualified, proposed-only, and blocked capabilities, with the specific evidence for each.
