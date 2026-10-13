# 31 Messages: what is asked of you, what you hold, what you may offer

**Decides.** Whether to accept or refuse the proposal that closes first. Protocol: `inbox` (`InboxMessage`: from, time, content, `appeal`), `commitments` (state, window, obligations), `opportunities` (offers with cast and the `Act` each would submit), acts `reply`, `tell`.

**Pattern.** The nearest-closing proposal is the one `.now` card (rust rule): who asks, what, where, the deadline, then four facts the person can weigh from their own side only: how they stand with the asker (relationship words), what happened to this person's earlier asks (two lapsed commitments), how far the place is (route minutes), their own state (fatigue). Nothing of the asker's hidden state. The second proposal is a plain row with quiet buttons. Below: commitments held (active, lapsed, with windows) and the offers, which are only suggestions: Tell, edit which ways, or ignore.

**Cut.** The proposer's persuasion (`appeal`, +1) is a tooltip, not a fact. No expected-answer figure. Offer storylet ids, `via`, message ids. A fourth lapsed row and older commitments ("and N more" would follow).

**Colors.** Rust rule on the one card; tier dots (all 0 at level 1-2); place green; `.tag.good` only on the active commitment.

**Data.** Mio Nakamura (player 58, seed 1) at Day 1 21:10, West Field, level 2, 766/800 health, fatigue 1,000, 1,006 col. Messages 668 (Yuto Ito, party-invite, window 1516 to 1876) and 714 (Koharu Tanaka, meet at West Field, window 1561 to 3001); commitments 31 (membership of group 22, West Wind), 188 and 561 (party-invite, expired); three `tell` openings (storylet 1, route facts kind 13, Town to West Field and to East Hills). Minutes count from Day 0 18:00. Reproduce: `worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` with `reply 31 accept`, `travel 1`, then seven rounds of `hunt 1` x3, `travel 0`, `hang-out 1`, `rest 10`, `travel 1`; then `messages`, `commitments`. (This timeline also leaves the torso and limbs "gone" in `self.injuries` while health reads 766/800: noticed, not drawn.)

**Bet.** An ask is weighed in four facts of the person's own, never the other's; the offers sit beside it as optional, so the screen never mistakes a suggestion for a duty.
