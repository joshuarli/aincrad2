# Relationships: marriage, intimacy and fidelity

Status: **mechanisms implemented**, with focused proof on 2026-10-07.
The integrated three-seed 180-day acceptance exercise remains pending;
[implementation evidence](relationships/IMPLEMENTATION-2026-10-07.md) distinguishes
resolver checks from autonomous run evidence.
The owner prioritizes speed and accepts integration work when branches merge.
This campaign extends existing relationships, commitments, households, beliefs
and memories. It gives private choices consequences in an ordinary life.

## 1. Rules

- Courtship, marriage, intimacy and reconciliation use each adult’s private preference (`Any`, `Men`, `Women`, or `None`) and episode consent. Gender equality is not a rejection rule. Each person has at most one living,
  active spouse. Forming a second marriage is invalid; an affair does not create
  another marriage.
- Courtship, marriage and sexual intimacy require both people to be at least 18.
  Use the existing character-sheet age. Do not infer adulthood or gender from a
  name, portrait or friendship, and do not age up an authored character implicitly.
- Each proposal requires the other person's explicit acceptance. Consent to a
  date, marriage or an earlier intimate encounter grants no consent to another
  encounter. Either participant can withdraw before or during a shared episode.
- Intimacy is a private, non-graphic shared episode, presented with a fade to black
  and a brief account of its emotional aftermath.
- A marriage proposal names whether its agreement is exclusive. Consensual intimacy with someone other
  than an active spouse breaches an exclusive agreement. A married participant breaches their own vow;
  an unmarried partner does not acquire a spouse through the affair.
- Separation can end a marriage. Death ends the active bond and leaves widowhood
  and its history. Remarriage becomes possible after the old bond has ended.

Gender changes neither fighting ability nor eligibility for work, command,
ownership or ordinary friendship. Fidelity, care and trust are valuable through
their consequences; marriage grants no blanket stat bonus.

## 2. State and shared controller contract

Add a typed `Gender` with `Man` and `Woman`. Named cast members have authored
gender; generated people use authored population weights and a separate keyed
random stream. Cardinal rejects missing cast identity and invalid weights rather
than guessing. Each cast declaration requires `gender "man"` or `gender "woman"`.
Population declarations use `gender "man" share=1` and `gender "woman" share=1`;
shares are positive unsigned 16-bit integers, each gender may appear at most once,
and at least one weighted gender is required. The canonical population gives both
an equal share. Generated identity draws use the person ID and the independent
`Gender` stream; changing these weights preserves their sheet, temperament and name.
Existing ages remain authoritative. Own observations carry gender alongside the
existing sheet age; present people carry their gender and sheet age in both native
and external projections.

Keep an append-only `Vec` of records indexed by a typed `MarriageId`. A record
names both spouses, its beginning, its end when present, and the reason it ended.
Each person's optional active marriage reference resolves to exactly one record;
both references and the record agree. Retain ended records and deceased players
so the chronicle can still name them. A spouse reference survives ordinary
relationship-memory eviction.

Marriage is a standing bond alongside band membership and household membership.
It does not occupy or expire like one of the ordinary short work promises.
Ending a run closes pending invitations, not a living marriage. Wedding expenses,
gifts, tenancy, goods and wallets use their existing ownership and transfer rules;
there is no implicit merger of inventories or cancellation of outside obligations.

Use ordinary proposals and replies for a date, marriage and intimate encounter.
Their timed actions use one resolver each for every controller. Acceptance
revalidates age, compatibility, life, location, availability and the exclusive
marriage references atomically. Two acceptances at one minute cannot produce
two spouses. Shared episodes own both participants' consent and availability;
death, withdrawal and interruption release both without orphaned decisions.

Native code reads its own bond and subjective knowledge of other people through
`AgentView`. External controllers receive the same information in `Observation`.
Gender, new proposals/actions, marriage projections and persistence need the
appropriate version changes: controller protocol 27, world pack 52 and snapshot 47.
Older clients, packs and snapshots are rejected by their version and fingerprint checks.
Document measured state sizes in the architecture memory budget at that time.

## 3. Courtship and native decisions

Interest comes from existing affinity, trust, familiarity, remembered help,
compatible intentions and opportunities to spend time together. Content supplies
thresholds, costs, durations, refusal rules and effects. Names and controller kinds
have no special rules. Native decisions can seek company, invite a date, propose,
accept, decline, care for a spouse, remain faithful, pursue an affair or separate.

A wedding records the couple’s accepted agreement; native proposals currently request exclusivity. The couple can choose
an ordinary home and meals, help each other's work, nurse an injury, make gifts
and revise travel plans through existing verbs. Such costs and benefits make a
relationship matter to the raid, a craft and a household.

Infidelity is a possible choice despite the promise, driven by the person's
preferences, history and situation. It is neither an automatic random betrayal
timer nor restricted to characters born evil. A spouse can refuse an accusation,
seek an explanation, reconcile about a specified incident, forgive that incident privately, or leave. A reconciliation episode grants contact and a modest trust gain; it does not forgive accusations. `ForgiveIncident` is a separate unilateral act, applies only to its answered accusation receipt, and grants neither trust nor renewed consent. Forgiveness does not
erase what happened or reset trust to its former value.

## 4. Privacy, knowledge and consequences

Marriage declarations can be witnessed and learned from public records.
Private intimacy is initially known only to its actual participants. Merely
being named as the wronged spouse in an omniscient receipt does not make someone
a witness or teach them what happened.

Other people learn through a real observation, a participant's disclosure or a
sourced rumor. Claims about affairs use bounded beliefs with confidence and
provenance, and may be mistaken or deliberately false. Record accusation,
discovery, denial, confession and reconciliation distinctly. A true hidden affair
and a believed false accusation must produce different histories.

Relationship changes in a spouse or bystander require what that person knows;
they cannot react to hidden world truth. The participants can remember their
own actions immediately. Authored Nerve consequences can express companionship,
guilt, betrayal and bereavement; Renown can carry known deeds and judgment.
Guild politics can respond to loyalties, perceived favoritism and a discovered
betrayal. These couplings use existing event consequences and subjective beliefs.

Every event has typed roles and fields, significance and a text template.
Witness selection explicitly distinguishes participants, mentioned people and
actual observers. Story patterns recognize courtship, a wedding, faithful care,
an affair, a false accusation, reconciliation and widowhood from those events;
each ships its positive fixture and near miss.

## 5. Wave-three milestones

| Milestone | Work | Observable checks |
|---|---|---|
| **L0: Identity and consent** | Authored/generated gender, existing-age eligibility, subjective profiles, proposal/reply and interruption rules | Both genders appear deterministically; underage, incompatible and unaccepted interactions are rejected; withdrawal leaves both people schedulable |
| **L1: Courtship and marriage** | Dates, accepted proposals, ceremonies, exclusive standing bonds and public records | Courtship and weddings occur; concurrent proposals cannot create a second spouse; both sides and saved history agree |
| **L2: Intimacy and infidelity** | Private shared intimacy, fidelity breach, sourced discovery and accusations | Adult consensual intimacy occurs; an affair can remain unknown; a discovered affair and a false accusation have distinct belief-driven consequences |
| **L3: A life together and after** | Care, household decisions, forgiveness, separation, bereavement, remarriage and social couplings | Care changes an existing choice; separation releases both references; a surviving spouse remembers loss and can remarry; histories explain consequences |

The three-seed, 180-day wave exercise prints marriages, intimate episodes,
fidelity breaches, discoveries, accusations, reconciliations, separations,
widowhood and remarriages. Ordinary milestone mechanisms occur in at least two
seeds; an affair, false accusation or remarriage may be marked rare and require
one. Exercise content may ease opportunities and willingness, while age, consent,
exclusive marriage and subjective knowledge remain hard invariants.

Focused tests cover consent withdrawal, same-minute proposal races, interrupted
episodes, unknown and false accusations, one or both spouses dying, save/load,
money/item conservation and identical native/external rules. Test that an
unaware spouse's observation contains no private affair. Verify determinism in
separate processes and account for the memory and performance cost.

Full CI remains deferred until canonical balance and waves two and three are
complete, as ordered for the larger campaign. The owner then reads a history
whose relationship consequences can be followed from choices and evidence.

### Seen, not gated

Marriage and separation rates; time spent courting; faithful care versus neglect;
undiscovered affairs; unfounded accusations; household costs; interrupted raid
plans; bereavement recovery; and whether relationships change a life through
existing systems. No target number of weddings or affairs is authored into a run.
