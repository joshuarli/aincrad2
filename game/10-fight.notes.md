# 10 Fight: one move, in focus mode

**Decides.** The one move to make now. Protocol: `battle` (a `BattleRequest`) answered by `battle-move { option, instance, target, aim }`.

**Pattern.** The accent box says the one thing the person can read (the wolf's jaws are open, at them; not when they land). Left: the log so far (last two rounds, "and 3 earlier rounds"), then the options. Right: one card per enemy and the person's own card. Focus mode: while a fight waits every other action is refused, so the rail folds to a strip (health, "open the rail"). The clock says how the fight runs (a tick a second) and what the habit does if no answer comes.

**Cut.** Blood, shock, poise, rage, stress and momentum gauges (the card shows four: vitality, stamina, morale, focus). The calculation of any move. Allies (none: alone). The 17 raw options.

**Why more than five rows.** The 17 options are shown as five groups (Strike, Defend, Hold, Help, Leave) because the person must choose among them and an option is "a complete group of an ability with its target group"; grouping is the client's, the protocol sends them flat. Aims (14 names) appear only under Aimed cut, the wounded ones in red.

**Colors.** Monster name creature-crimson, person by tier dot, wounds and the person's damage in `--bad`, gauges in RPG colors, rust only on the accent box and the last log number.

**Data.** `worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9`, `set-policy {"potion_below":400,"retreat_below":300,"tavern_talk":1,"share":"open","fights":"by-hand","encounters":"always-fight","lodging":"rough"}`, `travel 5`, `hunt 1h`, then `battle-move 0 0 1` (slash) once per request. This screen is the request at tick 177 (the sixth): vitality 114/122, hill wolf at 1 of 4 bands, head and both hind legs wounded, shows jaws-open at you, 17 options. Ability words ("sidestep", "pause", "flight", "retreat", "careful withdrawal") are `content/rules/text/terms.kdl`. Aimed cut is offered at focus 50 and gone at focus 14 (the options really shrink).

**Protocol questions.** (1) The Observation carries no log: the lines are composed from what changed between requests (wound words, vitality lost); the history page's own narration of the kept fight would have to travel with `battle`. (2) No deadline: how long a fight waits before habit takes the move is not in the observation, so the clock bar is a shape, not a time.

**Bet.** A fight is a small room: the rail leaves, the log reads like the history page's, and the options are a few honest groups rather than seventeen buttons.
