# Relationships: marriage, intimacy and fidelity

Courtship, marriage, intimacy and fidelity extend the existing relationships,
commitments, households, beliefs and memories. They give private choices consequences
in an ordinary life. The directed ties they build on (familiarity, integrity trust,
affinity, respect, reliability) are in
[knowledge-and-social.md §7](knowledge-and-social.md#7-relationships).

Code: `crates/sim/src/relationships.rs`, native choices in
`crates/agent/src/agent/romance.rs`, types in `crates/protocol/src/romance.rs`.
Content: `content/rules/world/{relationships,verbs-relationships,chronicle-relationships}.kdl`,
the preference and support verbs in `zz-owner-settings.kdl`, and story patterns in
`content/rules/story/relationships.kdl`.

## 1. Rules

- **Adults only.** Courtship, marriage and intimacy require both people to be at least
  18 by the existing character-sheet age, checked at every validation. Adulthood and
  gender are never inferred from a name, portrait or friendship, and no authored
  character is aged up.
- **Fresh consent for each episode.** Every date, marriage and intimate encounter is an
  ordinary proposal that the other person must accept. Consent to one grants no
  consent to another. Either participant can withdraw before or during the episode,
  and a refusal or withdrawal is not a broken duty.
- **Preference is the person's own.** Each person holds a `RomanticPreference`: `any`
  (the default), `men`, `women` or `none`. It is permission for a modeled consensual
  relationship, not a measured orientation distribution, and a person may change their
  own (`SetRomanticPreference`; native agents never do). It is checked when a proposal
  is accepted, started and completed, not when it is made, so an incompatible
  recipient simply cannot accept. No rule compares the two people's genders.
- **One spouse.** Each person has at most one living, active spouse. Forming a second
  marriage is invalid; an affair does not create another marriage.
- **The agreement is the couple's.** A marriage proposal names whether it is exclusive.
  Intimacy with someone other than an active spouse breaches only an exclusive
  agreement, and only the married participant breaches their own vow; an unmarried
  partner acquires no spouse through it.
- **Private and non-graphic.** Intimacy is a shared episode presented with a fade to
  black and a brief account of its emotional aftermath.
- **Endings.** Separation ends a marriage. Death ends the active bond and leaves
  widowhood and its history. Remarriage is possible once the old bond has ended.

Gender changes neither fighting ability nor eligibility for work, command, ownership
or ordinary friendship. Marriage grants no stat bonus: fidelity, care and trust matter
through their consequences.

## 2. Identity

`Gender` is `Man` or `Woman`. Each cast declaration requires `gender "man"` or
`gender "woman"`. Population declarations weight generated people with
`gender "man" share=1` and `gender "woman" share=1`: shares are positive 16-bit
integers, each gender at most once, at least one required; the canonical population
gives both an equal share. Generated gender draws use the person ID on the independent
`Gender` stream (RNG tag 31), so changing the weights preserves sheets, temperaments and
names. Cardinal rejects missing cast identity and invalid weights. A person's own
observation carries their gender and preference; present people carry their gender,
sheet age and spouse, in native and external projections alike.

## 3. State

Each person's `Romance` holds their optional active `MarriageId`, their ended
marriages, up to `courtship-cap` (8) courtships, up to `evidence-cap` (8) affair
allegations, the reserved episode, and the days they last asked and last cared.

Marriages are an append-only `Vec` of records indexed by `MarriageId`: both spouses,
whether exclusive, the beginning, and the end with its reason (`separation` or
`death`). Each active reference resolves to exactly one record and both sides agree.
Ended records and deceased players are kept so the chronicle can name them, and a
spouse reference survives ordinary relationship-memory eviction.

Marriage is a standing bond beside band and household membership; it does not occupy
or expire like an ordinary work promise. Ending a run closes pending invitations, not a
living marriage. Wedding expenses, gifts, tenancy, goods and wallets keep their
existing ownership and transfer rules: there is no implicit merger of inventories and
no cancellation of outside obligations. Sizes are in the memory budget of
[architecture.md](architecture.md).

## 4. Episodes and consent

The shared proposals are `Date`, `Marriage { exclusive }`, `Intimacy` and
`Reconcile { incident }`; each runs as one timed `Relationship` action resolved the
same way for every controller.

- **Eligibility**, rechecked atomically at acceptance, start and completion: both adult,
  compatible preferences, alive, at the same safe place, not in a party, raid or
  pending party, not collapsed or wandering, and doing nothing but waiting. A date
  costs each 10 col and a wedding 50. A marriage needs both unmarried and at least
  `dates-before-marriage` (2) dates kept together. Two acceptances in one minute
  cannot produce two spouses.
- **Reservation.** Acceptance reserves both people's availability. A reserved pair
  cannot be invited to or join a party, settle other commitments, form a raid, keep a
  ritual or start other work; a turn during the episode may contain only withdrawals.
- **Release.** Withdrawal, death, a nerve break that walks out, isolates, collapses or
  wanders, and the end of the run each close the episode for both, clear its unread
  invitations and wake both people. No decision is orphaned.
- **Effects.** A completed episode warms both people's ties to each other
  (`company-affinity`, and `company-trust` or, for a reconciliation, `forgive-trust`)
  and eases their nerve; a wedding also records the agreement.

## 5. Privacy, allegations and repair

Private intimacy is known only to its actual participants. Being named as the wronged
spouse in an omniscient receipt does not make someone a witness or teach them what
happened: event visibility follows the shared contract in
[knowledge-and-social.md](knowledge-and-social.md#who-learns-of-an-event). Marriage
declarations can be witnessed and learned from public records.

Other people learn of an affair only through:

- **Observation.** When a married person keeps a date with someone other than their
  spouse, the spouse and the spouse's friends present (and not passing through) hold
  an allegation at `accusation-confidence` (650), sourced to that observation. A public
  date never establishes that anything private happened, so the allegation can be
  mistaken.
- **Disclosure** (`tell-affair`): someone holding an allegation tells another, asserting
  it or denying it. From a participant it arrives as a disclosure at certainty; from
  anyone else as a rumor no surer than the teller's hold and `confidence-tell`. A spouse
  who comes to hold the claim loses trust (`betrayal-trust`) and takes betrayal strain.

An allegation is not a fact kind: it is bounded evidence on the holder's romance state,
with its accused, lover, confidence, source and incident, and whether it was
confronted, answered and forgiven. Answered disputes not yet forgiven are never
evicted.

| Step | Act | Effect |
|---|---|---|
| **Accuse** | `accuse-affair` | needs a held allegation at `accusation-confidence` (650) or more; the accused now holds the confronted claim |
| **Answer** | `answer-accusation` | a confession (rejected unless an affair truly happened) sets the accuser's confidence to certainty; a denial scales it down |
| **Reconcile** | the `Reconcile` episode | about one answered, unforgiven incident: contact and a modest trust gain (`forgive-trust`); it does not forgive |
| **Forgive** | `forgive-incident` | unilateral and scoped to one answered incident; grants no trust, no renewed consent and no renewed marriage |
| **Separate** | `separate` | ends the active marriage for both |

Accusation, discovery, denial, confession and reconciliation are recorded distinctly,
so a true hidden affair and a believed false accusation produce different histories.
Forgiveness does not erase what happened or restore trust to its former value.

Relationship changes in a spouse or bystander require what that person knows; nobody
reacts to hidden truth. Participants remember their own acts at once. A fidelity breach
carries private judgment (karma, guilt strain) and is otherwise silent. Care
(`faithful-care`) and an admission (`admitted-betrayal`) are deeds with `actors`
witnesses, so they travel through ordinary sourced deed beliefs and never tell an
unaware spouse anything. Guild politics, Nerve and Renown respond through their
existing event consequences and subjective beliefs.

## 6. A life together, and after

A couple chooses an ordinary home and meals, helps each other's work, makes gifts and
revises travel plans through existing verbs; those costs and benefits make a
relationship matter to the raid, a craft and a household. **Care** (`care-for-spouse`)
eases a spouse's nerve and fatigue and mends a little, warms their tie and is a
`faithful-care` deed.

**Family recipes.** Spouses, and those courting, are family (`a2_model::reckon::family`).
A home recipe (a dish cooked to be eaten at once, not plain fare, of common tier, at a
kitchen or campfire) passes between them by an ordinary lesson, free, to a pupil who
need not cook: the pupil may cook it ever after without the craft slotted, at a
beginner's hand, and learns no craft from it. Each hand-down is told
(`recipe-handed-down`) with how many hands the recipe has passed through, caused by the
teacher's own hand-down of it, so the chronicle keeps the line ("her mother's stew"). A
cook offers family standing with them a home recipe, the dish of their own home first;
a pupil cooks a dish handed down to them first when the one who taught it is at the
table. A person holds at most eight recipes handed down.

When a spouse dies the survivor is **widowed**: the bond ends with reason `death`, the
loss is recorded with its grief and mourning ([STRESS.md](STRESS.md) §3.4), and the
survivor can later remarry.

## 7. Native decisions

Native choices read the person's own bond, ties and subjective allegations from the
`AgentView`; external controllers receive the same in their `Observation` and use the
same acts. In each turn a native person may:

- **Answer** an accusation: confess if they took part and their loyalty is at least
  `faithfulness`, otherwise deny.
- **Disclose**, after a cooldown: a loyal participant tells their spouse; others may
  tell a trusted friend who is present.
- **Forgive** an answered incident still held below accusation confidence (which only
  a denial leaves) when they hold enough affinity for the accused.
- **Accuse** a present spouse on a confident allegation, and **separate** after an
  answer when trust has fallen to `separation-trust` and loyalty is below
  `faithfulness`.
- **Care** for a spouse who visibly shows a nerve band or wounds, after a cooldown,
  when it outweighs current work.
- **Propose** at most once a turn: to a spouse, reconciliation over an open dispute or
  intimacy; to someone else, a date, a marriage (after two dates, with
  `marriage-affinity` and `marriage-trust`, always exclusive) or intimacy. Mourning
  blocks dates and marriage proposals.

Infidelity is the person's own choice, not a random betrayal timer and not reserved for
the evil: an exclusively married person is willing when sociability, boldness and any
shortfall of trust in their spouse, less `faithfulness` scaled by loyalty, reach
`affair-interest`. Replies use the same eligibility gates as proposals.

## 8. History and stories

Chronicle kinds, each with typed roles, significance and a sentence: `date-kept`,
`wedding`, `intimacy-shared`, `fidelity-breached`, `affair-discovered`,
`affair-accused`, `affair-denied`, `affair-confessed`, `reconciled`, `spouse-cared`,
`separated`, `widowed`, `relationship-interrupted`, `forgave-incident`, and
`romantic-preference-changed`. Story patterns, each with its fixture and near miss:
`courtship-kept`, `marriage-declared`, `faithful-care`, `affair-learned`,
`false-affair-accusation`, `reconciliation-after-confession`, `spouse-bereaved`.

The exercise overlay (`experiments/exercise.kdl`) eases affinity, familiarity, costs
and willingness so a short run shows relationships; adult identity, fresh acceptance,
exclusivity and sourced knowledge stay fixed. Its counters are in
`experiments/exercise-counters.kdl`. No target number of weddings or affairs is
authored.

## 9. Open

- **The false-accusation story cannot match in a run.** `affair-accused` records the
  accuser's own claim, which is always an affair, rather than whether one happened; only
  the pattern's fixture supplies a false one.
- **`reconciled` names its proposer as the forgiver**, so
  `reconciliation-after-confession` matches only when the wronged spouse proposes it.
- **A widowed spouse learns of the death at once**, wherever they are, rather than
  through delivered news.
