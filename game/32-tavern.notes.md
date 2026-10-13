# 32 Hang out at The Silver Shoal

**Decides.** Which session to sit, how freely to talk, and whether to say anything yourself. Protocol: `action` `hang-out {slot}` (the town's tavern sessions: 12:00 to 13:00, 19:00 to 21:00, 21:00 to 23:00), act `set-policy` (`tavern_talk` 1 to 4, `share` open, guarded, secretive), act `tell` (with an optional `value`).

**Pattern.** The verb rows come first, one ink button on the next session. Then two columns: what you let slip (the share mode with what it would let pass tonight, counted from what the person holds: open 7 things, guarded 5 without the two ways, secretive none) and what you say yourself: the honest default (the fact as held, citing its source) beside the deliberate lie, which needs an empty field the person must fill. The room, not the person, picks who they talk with (those known best first); the screen says so instead of offering a partner list.

**Cut.** The result of a session (that is the journal and 33), drinks (Relax), the tavern keeper's counters, songs. Talks wanted is shown at 1 of 4; changing it is the same `set-policy`.

**Colors.** None beyond names; the ink button is primary.

**Data.** Day 0 18:00, the reference screen: `Policy: tavern talk 1 · shares: open`, beliefs (5 held) and the two routes from the Town, `Vendor` prices Small Beer 4 and Barley Ale 12, tavern-standing III (Adept). Counting rule from `content/rules/world/facts.kdl` (secrecy 300 for routes) and `docs/protocol.md` section 7. Lie-allowed kinds: location-exists, route, zone-danger, zone-material, quest-available, vendor-price, market-price, player-skill, reputation, deed, luck.

**Protocol question.** Who is at the table is not in the Observation before the session; `tell` needs someone nearby, so the example uses a friend standing in the town (Sho Abe).

**Bet.** The honest tell is a button and the lie is a blank: nothing is ever filled in for the person who chooses to deceive.
