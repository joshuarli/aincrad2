# 41 While you were away: the screen the client opens on after an absence

**Decides.** Whether to answer what is waiting. The digest is read first, the decision sits above it: a friend's meeting request that lapsed twice already. Protocol: `commitments` and `inbox` (the request), `reply`; `self.policy` and the standing plan for what acted; `relationships` for the dead.

**Pattern.** The history page's grammar for the person's own days: dated rows (a muted day column, then one sentence), names as player refs, the dead told by the name alone (muted, hollow dot, dagger, no word "dead"). Four figures under the lede, the one rust block (answer by midnight), what was done for you in five rows and "every day, in your journal", the people you knew who are gone, and the standing policy that acted, in four rows.

**Colors that carry meaning.** Purse col, word broken in the bad red, place and player kinds, the daggers; rust only on the request.

**Cut.** Sales, meals, party invitations, gossip learned (the chronicle has hundreds a day, which is why there are five rows and a link); the other deaths (only people the person knew appear: a death is known by sight or by reading it at the Monument, and only of someone known).

**Data.** Real 30-day run of this cast (seed 1): `worldlab chronicle .work/vis/runs/30d-fixed --actor 58` (days 16 to 19; `runs/ref/30d` is the same run but `bio` and `chronicle` fail on it with "kept fight does not resolve to its recorded end"). Counts: 13 fights won (4 + 6 + 2 + 1), seven traps unseen at Burrow Depths of which three left Mio hurt, tempering failed once then held at +3, her word to Koharu Tanaka lapsed on days 16 and 17. State at day 20 from `worldlab player .work/vis/runs/30d-fixed 58 --at d20`: level 3, health 1,120, stress 2, purse 2,921 col (1,130 on day 16), policy potion 343 / retreat 270, shares secretive, bunk, avoids stronger; relations 42 (Akari Yamamoto) and 51 (Kaito Hashimoto) flagged dead. Tier dots are all 0 because the sheet's rank was not drawn from this run.

**Bet.** An absence is told as a short life in the history page's voice, not as a list of notifications: the person is shown what was done in their name, including the harm (an oath broken twice), before being asked the one question.

**Questions.** (1) The sim agent's own choices stand in for "the policy acted": a real external person's plan (`StandingPlan`: expiry, permitted categories, mode) decides what is done in their absence, and no Observation field carries the plan back to the client. (2) `relationships[].dead` has no day or cause, so the people row shows where they were last seen, not how they fell. (3) The request's deadline reads "midnight" as in 01 (a commitment "by day N" ends at 00:00 of day N).
