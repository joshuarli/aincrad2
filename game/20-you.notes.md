# 20 You: the self view

**Decides.** Whether to rest now, and what to do with the skill slots. Protocol: `self` (read), the `set-skill-slot` act, and `rest` as the action behind the accent button. Exact figures are shown because this is the person's own sheet.

**Pattern.** The history page's player sheet turned into a self view: facts row (level, experience, purse, background), the accent for the one thing that needs the person (weary: fatigue 588 of 1,000), then the three gauges as ladders (the gauge with the pack's own rungs under it, the current rung in bold), the body, conditions, three skill slots, and traits as dealt grouped by kind with hover cards (the pack's own sentences). Nerve is the stress ladder: stress 0 of 100 and its rungs (uneasy 20, strained 40, shaken 60, worn down 80).

**Cut.** Temperament (Mind), relationships (People), money history and the life chart (history page only), the heir, nerve marks and losses (nothing to show yet), the second sentence of each trait.

**Colors with meaning.** Gauge hues, trait green for gifts and aptitudes, red for the flaw, a `.tag` for treated or not. Ink primary: the rest answer.

**Data.** Player 58 seed 1: `printf 'travel 1\nhunt 1\nhunt 1\nhunt 1\ntravel 0\nstatus\nquit\n' | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (add `--json` for `self`: hp 776/800, fatigue 588, xp 280/1150, skills `[{slot 0, skill combat, proficiency 18}]`, injuries). Rungs are the `fatigue`, `health-between-fights` and nerve scales in `content/rules/world/scales.kdl`; trait sentences from the `trait` cards; third slot opens at level 2 (`rules-materials.kdl`).

**Protocol questions.** (1) Injuries: the Observation carries two wound-less entries (torso, left hand, severity 1, treated, mends day 2) next to two bruises on the left hand. The reader prints wound-less as "gone", which cannot be right for a light, treated, mending hurt; I drew the torso as "Hurt, light, treated" and folded the left-hand entry into the two bruises. (2) Skill proficiency is a permille; "Novice" is the pack's word for combat I, not a field.

**Bet.** The body and the gauges are one strip: a person reads how bad it is by the word under the bar, and the figure is there when they want it.
