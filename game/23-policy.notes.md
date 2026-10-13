# 23 Policy: when no answer comes

**Decides.** How much of the person's life is left to habit. Protocol: act `set-policy` (`potion_below`, `retreat_below`, `tavern_talk`, `share`, `fights`, `encounters`, `lodging`), instant, takes effect at once.

**Pattern.** The accent is fights: habit or by hand, the one setting that changes whether the realm ever waits on the person. Under it the two thresholds are one figure: a health bar with two marks (leave a fight at 30% = under 240 of 800, drink at 40% = under 320), then four plain-word reflexes with their choices as segmented controls (the chosen one is heavy, not ink-filled), and the tavern's conversations as one to four pips. Each reflex says what it does in a sentence and what the numbers come to for this person.

**Cut.** A "save" button (every control is an instant act), the history of what the policy did (Journal), per-place overrides (not in the protocol).

**Colors with meaning.** The health bar's green; nothing else is colored. No ink primary: choosing is the answer.

**Data.** `self.policy`: `{"encounters":"avoid-stronger","fights":"habit","lodging":"bunk","potion_below":400,"retreat_below":300,"share":"open","tavern_talk":1}` (permille of health; hp_max 800). Wording of share modes from `docs/protocol.md` section 7; bed words and prices from `here.life.housing.beds`.

**Protocol question.** Policy acts only inside episodes, but the realm paces by wall clock; the screen promises "this policy acts for you" until you answer. If the server's no-answer behavior is a different set of defaults, this screen must say which.

**Bet.** Thresholds are drawn on the body they apply to, not typed as numbers: "30%" means little until it is a mark on your own 800.
