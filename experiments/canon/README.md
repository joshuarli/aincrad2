# Canon as data

`observations.tsv` is what the books record, one observation a line; `bands.tsv` is what a natural world is aimed at. [CANON.md](../../docs/CANON.md) tells both and says how far
to trust them.

- `quantity`, `subject`, `value`: days are elapsed days from 2022-11-06, `dead` and `alive` count people of 10,000, the rest count people or levels.
- `kind`: `exact`, `approximate` or `lower-bound` as the book has it. In the bands, `canon` stands around an observation, `counterfactual` continues past the books' end and
  `proposed` is ours and not the owner's.
- `read_in`: where it was read. None of it is from the books directly.

`cargo run --locked --profile iteration -p a2-worldlab --example canon -- RUN LAST_DAY DAY...` prints a saved run beside them. It judges nothing: a band is for the median of
fresh worlds of 10,000 people, and one run has no median.
