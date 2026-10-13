# Retained shipped content instances

This is an old retained release used only to bind two closed Lean instances to payload
bytes. It is not the nominated closing release and its engine identity is not the current
build.

The subject is release `0e0167ad70ef5fb5e8fecff976e63f885492defd8297060e6ac0873517880d7b`,
whose manifest bytes have BLAKE3 `d6e94c6e7fa05baa90f003f75391b67c6eab8c58c2f04b5ffe7d53649b6e604b`.
Its engine semantics identity is
`eae9632c81c45bfb9699e9f7d7cae34def8bb1dc5c7f978a4b50ff15c6319648`. The battle payload
has length `187146` and BLAKE3
`9fc11a50d24f0b5e4162199ad11aa34c408e19cebc72edd154cdf6b4b2e0be18`.

Replay the exact-input check with:

```sh
cd verification/lean
lake env lean --run Aincrad/Content/ShowcaseEvidence.lean <release-directory>
```

The committed runner checks the manifest identity and bytes, the manifest's battle entry,
the payload length and BLAKE3, and the output of the independent `Battle.read` decoder.
It requires decoded body-plan ID 18 to equal `showcasePlanInstance`, and Illfang's decoded
bridge record to be unique, equal `illfangBridgeInstance`, and point to species `illfang`.
The Lean kernel separately checks
`showcase_plan_instance_valid` and `illfang_bridge_instance_valid` in the source module.
The run observed 302 tags, 9 capacities, 184 species, 71 doctrines, 166 statuses and 675
equipment definitions.

The showcase theorem proves only the structural `planOk` predicate. The Illfang theorem
proves the decoded bridge record's species/sentinel/phase/status/draw/equipment/tag bounds
and phase ordering. Neither theorem proves world-side boss, pattern or drop correspondence,
the drawn weapon's presence in Illfang's loadout, or the full bridge validation contract.
The byte-to-term comparison is a Lean checker run, not a kernel theorem about file I/O;
BLAKE3 is used as the exact-input link under the documented hash assumption.
