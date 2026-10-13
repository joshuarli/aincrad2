# Relationships: marriage, intimacy and fidelity

Courtship, marriage, intimacy and fidelity, built on the directed ties of
[knowledge-and-social.md §7](knowledge-and-social.md#7-relationships). Code:
`crates/sim/src/relationships.rs` (resolvers), `crates/agent/src/agent/romance.rs` (native
choices), `crates/protocol/src/romance.rs` (wire types). Content:
`content/rules/world/{relationships,verbs-relationships,chronicle-relationships}.kdl` (numbers:
`relationships "ordinary"`), the preference and support verbs in
`zz-owner-settings.kdl`, and `content/rules/story/relationships.kdl`.

## 1. Rules

- **Adults only.** Both people must be at least 18 by sheet age, checked at every
  validation.
- **Fresh consent for each episode.** Every date, marriage and intimate encounter is an
  ordinary proposal the other must accept; consent to one grants none to another. Either
  may withdraw before or during it, and that is not a broken duty.
- **Preference is the person's own.** `RomanticPreference` (`any` by default, `men`,
  `women`, `none`) permits a modeled consensual relationship; it is not an orientation
  distribution. Only its owner changes it (`SetRomanticPreference`; native agents
  never). It is checked at acceptance, start and completion, so an incompatible recipient
  cannot accept.
- **One spouse.** At most one living, active marriage; an affair creates none.
- **The agreement is the couple's.** A marriage proposal names whether it is exclusive.
  Intimacy with someone other than the spouse breaches only an exclusive agreement, and
  only the married participant breaches their own vow.
- **Endings.** Separation or death ends a marriage; remarriage is then possible. Marriage
  grants no stat bonus.

## 2. State and identity

`a2_base::Gender` is `Man` or `Woman`; every cast file declares one and the population
block weights generated people (`gender "<g>" share=N`) on the independent `Gender` RNG
stream. Observations carry a person's own gender and preference, and the gender, age and
spouse of people present.

`Romance` holds the preference, active `MarriageId`, marriage history, courtships and
allegations (bounded by `courtship-cap`, `evidence-cap`), the reserved episode, and when
they last asked and cared. Marriages are an append-only `Vec` indexed by `MarriageId`
(spouses, exclusivity, beginning, end by `separation` or `death`); `validate_romances`
checks both sides of each active bond agree. Marriage is a standing bond, not an expiring
promise; wallets and goods keep their ordinary rules.

## 3. Episodes and consent

The shared proposals are `Date`, `Marriage { exclusive }`, `Intimacy` and
`Reconcile { incident }`; each runs as one timed `Relationship` action for every controller.

- **Eligibility** (`validate_romantic`), rechecked at acceptance, start and completion:
  both adult, preferences compatible, alive, together at a safe place, in no party, raid or
  pending party, not collapsed or wandering, doing nothing but waiting. Dates and weddings
  cost each `date-cost` / `wedding-cost`; a marriage needs both unmarried and
  `dates-before-marriage` dates together.
- **Reservation.** Acceptance reserves both: no party, raid, other commitment or work;
  their turns may hold only withdrawals.
- **Release.** Withdrawal, death, separation, or a nerve break that walks out, isolates,
  collapses or wanders, closes the episode and wakes both.
- **Effects.** Completion warms both ties (`company-affinity`, plus `company-trust`, or
  `forgive-trust` for a reconciliation) and eases both nerves by `care-eases`.

## 4. Privacy, allegations and repair

Private intimacy is known only to its participants; being named in a receipt does not make
someone a witness (`event_known`, `event_witness_allowed`;
[knowledge-and-social.md](knowledge-and-social.md#who-learns-of-an-event)). Others learn
of an affair only by:

- **Observation.** When a married person dates someone other than their spouse, the spouse
  and the spouse's friends present hold an allegation at `accusation-confidence`. A date
  proves nothing private, so the allegation can be mistaken.
- **Disclosure** (`tell-affair`). From a participant it arrives at certainty; from anyone
  else as a rumor capped by the teller's confidence and `confidence-tell`. A spouse who
  comes to hold the claim loses `betrayal-trust` and takes `grief-strain`.

An allegation is bounded evidence on the holder (`AffairBelief`), not a fact kind: accused,
lover, confidence, source, incident and progress (confronted, answered, forgiven,
disclosed). Confronted, unforgiven disputes are never evicted.

| Step | Act | Effect |
|---|---|---|
| Accuse | `accuse-affair` | needs a held claim at `accusation-confidence`; the accused holds the confronted claim |
| Answer | `answer-accusation` | a confession (rejected unless an affair truly happened) sets confidence to certainty; a denial scales it by the calibration's `affair_denial_confidence_share` |
| Reconcile | `Reconcile` episode | spouses, one answered unforgiven incident: contact and `forgive-trust`, no forgiveness |
| Forgive | `forgive-incident` | unilateral, one answered incident; grants no trust or consent |
| Separate | `separate` | ends the marriage; trust in the leaver falls by `separation-trust` |

Each step is recorded distinctly, so a true hidden affair and a believed false one make
different histories. A breach carries private judgment (karma on its chronicle kind,
`guilt-strain`) and is otherwise silent; care (`faithful-care`) and admission
(`admitted-betrayal`) are deeds with `actors` witnesses, so they spread only as ordinary
sourced deed beliefs.

## 5. After the wedding

**Care** (`care-for-spouse`) eases a spouse's nerve (`care-eases`), fatigue and wounds
(`care-recovers`) and is a `faithful-care` deed. **Widowhood:** the survivor learns at once, takes `grief-strain`, mourns for `cooldown-days`
([STRESS.md](STRESS.md) §3.4) and may remarry.

## 6. Family recipes

Spouses and those courting are family (`a2_model::reckon::family`). A home recipe (a dish
cooked to be eaten at once, not plain fare) passes between family by an ordinary free
lesson to a pupil who need not cook: they may cook it ever after without the craft
slotted, at a beginner's hand. Each hand-down is told (`recipe-handed-down`) with how many hands it has passed through,
caused by the teacher's own hand-down. At most
`MAX_HANDED_DOWN` (`crates/sim/src/life/making.rs`) are held. Code:
`crates/sim/src/life/making/family.rs`, `crates/agent/src/agent/life/making/family.rs`.

## 7. Native decisions

`candidates` in `romance.rs` reads only the person's own bond, ties and allegations;
replies use the same gates as proposals (`proposal_allowed`).

- **Answer** an accusation: confess if they took part and loyalty is at least
  `faithfulness`, else deny.
- **Disclose** after `cooldown-days`: a loyal participant tells their spouse, others a
  trusted friend.
- **Forgive** an answered incident held below `accusation-confidence` (only a denial
  leaves one) when affinity for the accused reaches `marriage-affinity`.
- **Accuse** a present spouse on a confident allegation; **separate** after an answer when
  trust is at or below `separation-trust` and loyalty is below `faithfulness`.
- **Care** for a spouse visibly showing a nerve band or wounds, if it outweighs work.
- **Propose**, at most once per `cooldown-days`: to a spouse, reconciliation over an open
  dispute, else intimacy; to anyone else, dates, then an exclusive marriage once
  `marriage-affinity` and `marriage-trust` are met, and intimacy only if one of the two
  is married and they have dated. Mourning blocks dates and marriage.

Infidelity is the person's own choice: an exclusively married person is
willing when sociability and boldness plus any shortfall of trust in their spouse, less
`faithfulness` scaled by loyalty, reach `affair-interest` (`affair_willing`).

## 8. History and stories

Chronicle kinds: `chronicle-relationships.kdl`. `experiments/exercise.kdl` (counters in
`experiments/exercise-counters.kdl`) eases ties, costs and willingness so a short run shows
relationships; consent, exclusivity and sourced knowledge stay fixed.

## 9. Open

- **The false-accusation story cannot match in a run.** `affair-accused` records the
  accuser's claim, always an affair, not whether one happened; only the pattern's fixture
  supplies a false one.
- **`reconciled` names its proposer as the forgiver**, so `reconciliation-after-confession`
  matches only if the wronged spouse proposes.
- **A widow learns of the death at once**, wherever they are, not through delivered news.
