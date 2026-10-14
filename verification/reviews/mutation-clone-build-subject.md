# Mutation clone build subject

The mutation builder intentionally narrows the cloned Cargo workspace to the crates linked by the
adapter. For the V3 `dead-actor-new-action` run, the source root manifest names
`members = ["crates/*", "xtask"]`; the staged clone names the sorted 14 linked crates instead
(`agent`, `allocation-audit`, `base`, `battle`, `battle-text`, `cardinal`, `content`, `model`,
`protocol`, `release`, `runtime`, `server`, `sim`, `story`). The remaining manifest bytes match.

That change affects `tools/engine_identity.rs`: its documented semantics source ID hashes the exact
root `Cargo.toml`. The clone-built clean adapter therefore reported semantics ID
`1495dca72dd1fc3ad1049cf200630e72d68b2c3b2bc225f9a9171927b34d74f3`, while the normal Native
engine/release descriptor in the V3 evidence reports
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`. These are different build
subjects; the clone ID must not be relabeled as the normal Native ID.

The retained `dead-actor-new-action` certificate records the clone clean executable digest
`dfa620cdce41665d01e469d16f482ee8e2c20fcef5f63bd2ba9c894bc348bd68`, clone engine ID above,
source-input digest `016bbaff6493ed37806ac84b7ec7fcdb888e158b7f5ca0f7712398fe6a84e431`, adapter-source
digest `a6e9911b7a12a5cf2418a49df273ff340ca7d04d166152be2daf839daf2e17c7`, and launcher digest
`aabd5179ce57284adff17076aa1b4c73add986123d9141159e6eb396cc2bba45`. Its log reports the named
`divergence:result` mutation detected: one expected case failed under the mutant and the clean run
had zero mismatches.

This is evidence for that registered mutation under its separately pinned clone-built subject, not
current-Native qualification and not proof that the cloned build is semantically equivalent to the
normal Native build. The release-corpus reader path inspected here calls `inspect_directory` and
`a2_release::inspect`; it does not execute the release through `into_execution`, so the identity
difference alone does not establish a release-compatibility rejection. No such failed consumer was
observed. The reduced manifest is deterministically derived by the builder and its implementation is
bound by the adapter-source pin; the subject also pins the exact clean executable and its reported
engine identity. It does not assert identity equality with the source-root build.

Evidence read: `.work/evidence/closing-v3-new-action.log`,
`.work/evidence/closing-v3-new-action-certificate.json`, the staged clone's `Cargo.toml`, and the
normal release descriptor under `.work/evidence/a39-current/release/a39-control/release.json`. No
mutation gate or Native qualification gate was run for this diagnostic.
