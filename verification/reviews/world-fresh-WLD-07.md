# WLD-07 fresh review

Verdict: corrected location/episode slice accepted; full obligation unsupported. See [scope and verification](world-fresh-SUMMARY.md).

`LocationsOk` universally bounds every in-range player's position and every in-range band's address. It now belongs to both `EpisodesOk` and its decidable mirror; `valid_locations` projects it from `Valid`. `violation_none_iff` links named validator success to the whole modeled conjunction.

`beginEpisode_ok` preserves alive participants and fresh episode IDs and prevents a newly allocated episode colliding with an existing one. `shared_episode_shares_place` establishes only equal places for equal episode identities, not a complete shared-work ownership relation. The invariant does not require matching episode deadlines.

Independent controls reject out-of-range player place and band address even when no episode is active, reject initialization at the location bound, and successfully start a living actor's episode. This closes the omitted-location weakness without introducing an impossible premise. Locations themselves are supplied counts; content reference acceptance is external.

No encounter owner, shared party/raid work relation, travel, deadline agreement, leader interruption or overlap policy is represented. Single-person episode starts and a same-ID place condition are insufficient to certify the full mutual-consistency obligation. Keep its full model-proof status unsupported.
