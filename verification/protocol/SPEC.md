# Verification wire, version 1

The verification wire carries one request per line from the harness to an implementation of the
semantics (the Rust adapter over production code, or the Lean oracle) and one response per line
back. It is verification-only: it is not `a2-protocol`, not a player API, and nothing in the
simulation reads it.

Two independent readers implement these rules (`adapter/src/wire.rs`, `lean/Aincrad/Oracle/Wire.lean`).
The literal fixtures in `fixtures/` are written by hand and both readers must answer them byte for
byte; `make verification-negative` and `make verification-smoke` run them.

## Records

- A stream is UTF-8 text of records separated by `LF`. A final `LF` ends the last record and does not
  start another. A record is one JSON object on one line.
- Records are processed in order; the response stream has one line per request line, in the same order.
- Grammar subset: objects, arrays, strings, integers, `true`, `false`, `null`. Insignificant whitespace is
  space and tab only. Strings hold printable ASCII (0x20 to 0x7e) except `"` and `\`: there are no
  escapes. A JSON number is `-?(0|[1-9][0-9]*)`: no fraction, no exponent, no leading zero.
- Limits: a record is at most 4096 bytes; containers nest at most 8 deep (the record object is depth 1).
- Every integer wider than 32 bits is a decimal string. Wire integers (`v`, line numbers) are JSON numbers.
- Keys are written in the fixed order given below. Readers require exactly that order.
- Variants are externally named: a one-key object whose key is the kebab-case variant name. Fields are
  snake_case, variant names kebab-case.

## Request

```json
{"v":1,"id":"case-1","profile":"reference-v1","op":{"mul-div":{"a":"-1","b":"1","c":"1000"}}}
```

| key | value |
|---|---|
| `v` | the number `1` |
| `id` | case identity, 1 to 64 characters of `A-Za-z0-9._-` |
| `profile` | a known semantic profile; today `reference-v1` |
| `op` | one-key object: `mul-div`, `mul-div-wide` or `try-mul-div-wide`, each with keys `a`, `b`, `c` |

`a`, `b`, `c` are exact decimal strings of an `i64`: `0` or `-?[1-9][0-9]*`, within
`-9223372036854775808..=9223372036854775807`; `+1`, `01`, `-0`, `1e3`, `""`, and anything with a space
are malformed.

## Response

```json
{"v":1,"id":"case-1","profile":"reference-v1","impl":"lean-oracle","result":{"applied":{"value":"-1"}}}
```

`impl` names the producer (`lean-oracle`, `rust-adapter`) and is ignored when results are compared.
`result` is one of

| result | meaning |
|---|---|
| `{"applied":{"value":"<i64>"}}` | the step applied and produced a value |
| `{"refused":{"class":"<class>"}}` | an ordinary, defined rejection |
| `{"yielded":{}}`, `{"ended":{}}` | for domains that wait or end; no arithmetic helper produces them |
| `{"integrity-failure":{"class":"<class>"}}` | the implementation's own contract was violated (a panic or assertion); never a refusal |

Classes: `divisor-not-positive`, `product-overflow`, `quotient-overflow`. The adapter alone may also say
`unclassified` (a panic whose message names none of the production contracts); the oracle never does,
so it can never agree.

A record the reader refuses is answered by `{"v":1,"error":{"code":"<code>","line":<n>}}` with the
1-based record number, the stream continues, and the process exits 2 at the end of the stream (0 if
every record was accepted). A protocol error is a failure of the check, never an agreeing refusal.

## Reasons a record is refused, in the order they are tested

1. `oversized`: more than 4096 bytes.
2. `empty-record`: only spaces and tabs.
3. Scanning left to right, the first fault: `malformed-json`; `malformed-number` (a JSON number with a
   fraction, exponent, leading zero or no digit); `too-deep` (a ninth nested container). After the
   value, a second `{` is `extra-record` and anything else is `malformed-json`.
4. `duplicate-key`: any object, at any depth, repeats a key.
5. `wrong-type`: the record is not an object.
6. `v`: missing is `missing-key`, not a number is `wrong-type`, a number other than `1` is
   `unknown-version`. This is tested before any other key, because a later version may differ in shape.
7. Top-level keys must be exactly `v, id, profile, op`: an unknown key is `unknown-key`, then a missing
   key is `missing-key`, then another order is `key-order`.
8. `id` not a string is `wrong-type`; a string outside the id rule is `bad-id`.
9. `profile` not a string is `wrong-type`; not a listed profile is `unknown-profile`.
10. `op` not an object with exactly one key is `wrong-type`; an unlisted name is `unknown-op`; its body
    not an object is `wrong-type`; its keys follow rule 7 for `a, b, c`.
11. `a`, `b`, `c` in that order: not a string is `wrong-type`; a malformed decimal is `malformed-number`;
    outside `i64` is `out-of-range`.

## Fixtures

- `fixtures/valid/<set>.request.jsonl` with `<set>.response.jsonl`: the exact expected response lines,
  with `"impl":"IMPL"` standing for the implementation's own name.
- `fixtures/invalid/<code>--<slug>.jsonl`: exactly one record that must be refused with `<code>` at line 1.
  The reader and the oracle must produce `{"v":1,"error":{"code":"<code>","line":1}}`, and the oracle must
  exit 2.

Adding a rule here means adding an invalid fixture for it in the same change.

## Evidence record

`a2-verification smoke` writes `.work/evidence/slice/evidence.json` (schema
`a2-verification-evidence/1`): profile, wire version, BLAKE3 of the adapter, the oracle and the mutated
adapter, BLAKE3 of the case corpus, every case with both results and its detector, the fixture sets
checked, and the mutation outcome (patch digest, detector, expected and actual failing cases).

## Adding an operation (domain-author contract)

An operation is registered on both sides and answered through a table; no shared reader code changes.

- Rust: `adapter/src/ops/<domain>.rs` implements `ops::Op` (`NAME`, `decode`, `call`, `panic_class`,
  `encode_args`) and is listed once in `ops::PURE`. `decode` reports faults with the wire's codes in
  the order `unknown-key`, `missing-key`, `key-order`, `wrong-type`, `malformed-number`, `out-of-range`;
  `call` calls production and names the outcome; a panic is caught by the framework and becomes an
  `integrity-failure` whose class `panic_class` derives from the violated contract (`unclassified`
  otherwise, which the oracle never answers).
- Lean: `lean/Aincrad/Oracle/Ops/<Domain>.lean` defines `OpEntry` values (`name`, `run`) over the
  model in `Aincrad/Semantics`, listed once in `Aincrad/Oracle/Ops.lean`. The oracle never calls
  production, and the adapter never states an expected answer.
- Arguments are one JSON object with fixed key order. A wide integer (beyond 32 bits) is an exact
  decimal string; a malformed argument is a protocol error, never a result.
- Every new op ships literal fixtures: a valid request with its two response lines and one invalid
  record per new refusal path, written by hand.
