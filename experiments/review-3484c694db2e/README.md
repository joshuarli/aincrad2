# Current diagnostic biography review

The owner delegated this reading to the assistant on 2026-10-23. Four AI readers
read the complete packet and graded 25 lives each using `instructions.txt`.
The coordinator compared shared calibration lives and checked disputed judgments
against the text. Biography 076 has persistence 0 because its entry shows no
multi-day pursuit. Repeated betrayals and rumors alone do not establish one.

This is a delegated AI assessment. It does not establish human review.
`assess_review.py` validates the source records and arithmetic, not the reader's identity.

All 100 lives have all six grades. The median is 6/12, below the required 8/12.
Five lives score 4 or below, satisfying the separate requirement of fewer than 10%.
The review fails. The recurring weakness is a sequence of betrayals, money losses
and mourning with little connection to a continuing pursuit or changed knowledge.
The blade, fishing, smithing and belief-led pursuit entries provide stronger evidence.

The packet uses ten matching release runs, seeds 1 through 10, with 100 people,
five floors, 90 days and `experiments/exercise.kdl`. Each seed contributes five
survivors and five dead players. Code identity is
`3484c694db2e049be9bc270a8746588d19d6df18e89cae7d21183c95df5b98a1`.
Content fingerprint is
`bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`.
The biography text is byte-identical to the earlier `review-65b69f9031e0` packet.
The current source records bind this reading to the current runs.
The earlier packet is preserved at
`.work/preserved-closeout/review-packets/review-65b69f9031e0/`.

The saved worlds and frozen executable remain under
`.work/tmp/frozen-review-bindable/` because source validation still reads them.
The assessment records the paths used during validation. The private answer key
uses repository-relative paths. Regeneration requires matching source worlds.
This is a 90-day diagnostic, not the full release or progression qualification.

Validate the completed scores against the retained runs:

```sh
python3 experiments/assess_review.py --review experiments/review-3484c694db2e \
  --reference-run .work/tmp/frozen-review-bindable/batch/s1
```
