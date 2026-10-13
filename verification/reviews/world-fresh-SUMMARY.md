# Fresh world statement review

Reviewed 2026-10-13 at `984f2d77cd07aa6ca39dddf083f56fa33d04b0c8`, under campaign X12. Scope: WLD-01 through WLD-09 and WLD-12; WLD-10/11 are excluded. The whole campaign, `contracts/world.json`, and the relevant Lean definitions/statements were read. No production Rust, adapter, corpus, generator, extraction implementation, or earlier review document was consulted. Independent witnesses and findings were established before reading the existing `ReviewRegressions`, `Witnesses`, and `Weakened` theorem sources to assess their registered statements.

The corrected location invariant and transfer frame are acceptable at their stated model scope. A nonempty world initializes, invalid start/place/address values at the location bound are rejected, and a successful two-transfer trace satisfies the complete nonbalance frame. A clock-only corruption preserves `Valid` but now fails `TransferFrame`: the correction protects an invariant that aggregate validity alone does not express.

| Obligation | Full-contract model verdict | Accepted proof scope |
|---|---|---|
| WLD-01 | unsupported | Exact, unrepaired `Spec.build`; initialization implies the seven modeled predicates, including locations |
| WLD-02 | pass for the declared unique-item model | Container uniqueness, valid owner/equipment references, preservation for every owner variant |
| WLD-03 | unsupported | Accounting and one counter increment per successful mint/sink invocation; conservation for transfers |
| WLD-04 | unsupported | Fresh unique-item creation, relocation, irreversible destruction |
| WLD-05 | unsupported | Pure primitive refusal and sequential non-atomic turns for the declared algebra/act subset |
| WLD-06 | unsupported | Dead/busy starts refused; death and finite algebra traces cannot revive an actor |
| WLD-07 | unsupported | Existing positions/addresses and same-place living participants for equal episode IDs |
| WLD-08 | fail | Scalar terminal absorption/receipt bound; actual table helpers still violate phase/history requirements |
| WLD-09 | unsupported | Capacity, eligibility and coherent membership; a purse-payment leader guard |
| WLD-12 | unsupported | Modeled-invariant induction for every `Effect`; complete nonbalance frames for transfer-only traces |

The two WLD-08 counterexamples start in `Valid` worlds: `settleObligation` closes a proposed commitment directly, outside `Phase.step`; `endProposal` changes an already-met duty to void. They disprove the unrestricted model-level contract, while leaving implementation reachability unresolved. Do not change gameplay or strengthen hypotheses to hide them.

Two limits require precise wording. Ordinary transfers have no retry/request identity and can debit twice when repeated. `mint_counts_once`/`sink_counts_once` count once per invocation, not once per causal event. `TransferFrame` covers every nonbalance field but omits all four balance fields; it alone does not frame unrelated holders. A three-player corruption changes an unrelated wallet while satisfying both `ValidB` and `TransferFrame`. This is not a counterexample to the actual transfer implementation, whose record updates constrain writes; it shows that conservation plus the advertised nonbalance frame is insufficient to certify an arbitrary replacement transfer.

Verification: narrow `lake build Aincrad.World.Contracts` and `lake env leanchecker --fresh Aincrad.World.Contracts` passed. The independent [witness source](world-fresh-Witnesses.lean), outside the accepted model imports/registry, passed Lean elaboration and kernel checking for all 34 controls/counterexamples; every witness prints its axioms, all within `propext`, `Classical.choice`, `Quot.sound`, with no `sorryAx` or `Lean.ofReduceBool`. Fresh kernel replay of the independent witnesses also passed as `WorldFresh`, compiled from a byte-identical working copy under `.work/tmp` and resolved with that directory in `LEAN_PATH`. The checker did not resolve the original hyphenated module filename. The commands below reproduce the source check from `verification/lean`:

```sh
lake build Aincrad.World.Contracts
lake env lean --root=../reviews ../reviews/world-fresh-Witnesses.lean
```

No broad proof suite, implementation conformance, mutation harness, finite-domain exploration, Rust tests, determinism run or performance gate was executed. Existing conformance/mutation statuses were neither confirmed nor promoted. Trust boundaries: the supplied mathematical rules and unbounded counts, dense-range total functions, Lean/core library/kernel, and the stated abstraction omissions. Production extraction, content acceptance, transition inventory completeness, runtime widths, chronology and implementation refinement remain external assumptions or separate evidence obligations.

The integrator must attach these review references and approve changed semantic-closure fingerprints explicitly. This review does not regenerate or approve register/audit bindings.
