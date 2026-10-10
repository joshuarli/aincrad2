# Recorded anatomy and source examples

These excerpts use actual `Recorder::Log` records from the frozen merged main96 source candidate,
seed 1, cell 0. They do not require a full trace or the final battle state.
[The acceptance ledger](narration-acceptance.json) retains the selected records,
immutable audience registry, digests, source hashes and focused check evidence.
The final CLI produced these records; the complete CI gate is not claimed.

The production battle fingerprint is
`5df9e87f5bfc02a565079c7660efe7d8e03a07a8f2b6e34e16067abb2e5612ad`;
the test-layer battle fingerprint is
`607b9d883a200c141114b71cdb1f7ab5adb486528eee211f73258d6865a6a8f7`.

## A head stops supplying its bite

`audit-two-headed-drake-heads` gives six hunters a head-targeting order and gives
the drake endurance 40, so local head integrity can fail while it remains alive.
It does not invent a severed head: two heads remain attached.

| Viewpoint | Actual sentence | Evidence |
| --- | --- | --- |
| Omniscient | The two headed drake's left head could not finish its bite. | #705 |
| Hunter 5, ActorId 4 | The two headed drake's bite never landed. | #705 |
| Omniscient | The two headed drake had two heads and two eyes left; one head and two eyes still worked. | #702 |

At tick 110, #702 records one working head and two working eyes with sight still
true. Interruption #705 names startup #622, instance 0, generation 0, clock 1,
part 2, with reason `SourceLost`. The participant has no exact source descriptor
for that startup, so its sentence does not identify the left head.

The second head has a distinct startup #630, instance 1, clock 2, part 4.
Independent body control #713 cancels it in #714 with `Control(Body)`. The fixture
checks those separate causes; it does not promise a restart during that body
control. The near miss uses the same roster and seed with the targeting order
cleared and lacks the living one-head function change.

Cue evidence must identify the same startup as the interruption. An observation
of #630 cannot prove a reading of #622, even when both use the same bite technique.
Participant prose also omits another actor's private cue interpretation.

## Finite eyes and actual sight

`audit-two-headed-drake-eyes` gives three hunters an eye-targeting order.
Actual eye damage has positive structural damage and zero vitality loss; those
hits are harmful and are no longer described as doing no harm.

| Viewpoint | Actual sentence | Evidence |
| --- | --- | --- |
| Hunter 1, ActorId 0 | The two headed drake had two heads and one eye still attached. | #123 |
| Hunter 1, ActorId 0 | The two headed drake had two heads and no eyes still attached. | #313 |
| Omniscient | The two headed drake could not see. | #312 |

At tick 30, #121 destroys part 5. Authoritative #122 records one remaining
working eye and sight true. Public #123 records one remaining eye, with working
counts and sight unknown. Audience 0 contains actors `[0, 1, 2, 3]`.

At tick 70, #311 destroys part 6. Authoritative #312 records zero eyes, zero
working eyes and sight false. Public #313 records zero eyes with working counts
and sight unknown; audience 1 contains actors `[0, 1, 2]`. The participant can
tell the observed inventory loss. The omniscient blindness sentence uses the
recorded sight value rather than inferring it from an eye wound.

## A recorded defeat report

The native ordinary-offer fixture emits an actual report, rather than constructing
report rows for the narrator. It uses a minimal pack and explicit dossier role
names; it is not a production balance example.

| Viewpoint | Actual sentence | Evidence |
| --- | --- | --- |
| Omniscient | Witness reported the fall of Boss. | #15, #26 |
| Sender, ActorId 0 | Witness reported the fall of Boss. | #15, #26 |
| Listener, ActorId 3 | Witness reported the fall of Boss. | #15, #26 |
| Excluded guard, ActorId 2 | No report sentence. | None |

Receipt #15 is `Died { actor: 1, by: None }`. Report #26 names that receipt,
sender 0 and defeated actor 1, with confidence 255 and audience set 2: `[0, 3]`.
Both occur at tick 0 in this zero-startup native fixture. The narrator uses only
the log and its immutable audiences. Listener fact #27 and exact morale change
#28 are private consequences and do not enter the public report sentence's proof.
The objective defeat is not repeated as another death or tide award.

## Reproduce the tellings

```sh
battlelab narrate audit-two-headed-drake-heads --seed 1 --viewpoint hunter-5 --explain
battlelab narrate audit-two-headed-drake-heads --seed 1 --viewpoint omniscient --explain
battlelab narrate audit-two-headed-drake-eyes --seed 1 --viewpoint hunter-1 --explain
battlelab narrate audit-two-headed-drake-eyes --seed 1 --viewpoint omniscient --explain
```

The focused presentation fixtures also cover a retained dead body with positive
blood, carried body control, and a concealed old eye injury. Admission records one
correct baseline; it does not manufacture an initial living interval or a new
blindness episode. Foreign carried injury names are omitted until individual
injury-observation evidence exists; exact own injuries remain available.
