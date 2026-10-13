# WLD-09 fresh review

Verdict: membership consistency/capacity/eligibility slice accepted; consent/authority contract unsupported. See [scope and verification](world-fresh-SUMMARY.md).

`joinBand_valid` preserves sorted bounded rosters, living members, backreferences and a pending membership duty in an open commitment. Dead, already-member and full-band refusal theorems express concrete guard consequences. `leave_status` distinguishes voluntary withdrawal from forced voiding; leave/dissolve maintain modeled invariants and choose the first remaining ascending member as successor when replacing a departing leader.

Independent controls show a real join under an existing open commitment, a full-band refusal and a valid funded band in which its leader may pay but an ordinary member is refused. The purse act therefore has an actual authority guard at this narrow operation.

`joinBand p g c` and `Effect.join` have no proposer, accepting actor, authority token, consent event or grant generation. The successful join control cannot supply any agreement because the operation has no parameter or independent predicate for it. The comment assigning agreement to the caller is an assumption, not a connecting theorem. A forced leave uses a Boolean whose cause/authority is likewise not authenticated by the model.

No propose/reply lifecycle, offices, higher guild levels or probation/schism exists. Coherent membership and an open commitment do not prove explicit agreement or authorized admission. Keep full WLD-09 unsupported; do not relabel every successful join as consent.
