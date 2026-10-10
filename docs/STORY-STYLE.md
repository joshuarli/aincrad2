# House style for the history's words

A reading standard for authors of telling-pack sentences, storylets and tellers, and for reviewers of the pages. It
binds nothing in code; the gates in `worldlab prose` catch the mechanical part of it ([worldlab.md](worldlab.md)),
and the rules of telling in [STORY.md](STORY.md#63-rules-of-telling) are the structural side of the same standard.
Examples are real lines from the pages of a run (seed 1, 100 people, 30 days), quoted as they were.

## 1. Rules

1. **Name the thing.** A reader should never have to ask "which one?". Not "took another person's goods" but "took
   20 col from Asuna"; not "received an item after Yuki died" but "took up Yuki's halberd"; not "left Lind what was
   theirs ... and the first call on the bed" but "left Lind their bunk in the Lamplighters' Hall".
2. **Lead with the turn, then the course.** An entry opens with the thing that made it worth telling (a death, a
   wedding, a floor falling, a vow broken) and only then says how it came about. Chronology is for inside an episode,
   not a reason to start with "Day 25, in the small hours: stepped through the door".
3. **One fact, one telling.** Yuki Watanabe's death was told three times in one chapter ("died in the boss's room",
   "was lost to Illfang", "did not live to see it"). Say it once, with the most specific wording, and let the other
   surfaces count it.
4. **Fold the small things the way a person would say them.** Three loot lines ("Honoka took up the halberd", "Mio took
   up the cloak", "Honoka took up the gentian") are one: "Honoka took Yuki's halberd and gentian, Mio the cloak."
5. **A figure only where the figure is the point.** "came to an end after 0 lessons" is a bookkeeping value, not a
   story. "Hundreds of col went on it", "many times", "several times" are fog: either say the number that matters or
   say nothing.
6. **A repetition marker belongs to a sentence about repetition.** "The apprenticeship ... came to an end after 0
   lessons. It happened twice." is nonsense: what happened twice? Say "Coper took Argo on twice, on day 22 and again
   on day 26; the first term ended before a single lesson."
7. **Agency, not administration.** "accepting a shared marriage agreement", "made X a better place to come back to",
   "was the first to stand on floor 2 ... and the gate there opened for everyone" read like a form. Prefer what a
   person did and what it meant: "Dynamm and Klein married in the Town of Beginnings on day 27, the day after Dynamm
   learned of the affair" (only if that is recorded).
8. **Feelings only from the record, and then say them plainly.** A felt clause is allowed when a nerve, grief,
   heartening or relief event backs it; then it should be a short, specific sentence, not a label ("Broke under friend
   died"). Silence is better than an invented mood.
9. **Contrast and callback are the delight.** The thief with the largest purse; the friend they had counted on; "Nobody
   died for fourteen days. Then Diavel did." Prefer one such juxtaposition per surface to five neutral lines, and only
   when both halves are recorded.
10. **A heading and its first line do not say the same thing.** A by-line does not begin with the name it is under.
    ("Honoka Yamaguchi: Honoka Yamaguchi came away from ..."). Closing lines earn their place: "The last of it came on
    day 27" over events that all fell on day 25 is noise and, worse, false.
11. **No hedging machinery in prose.** "(probably after ...; inferred, not recorded)" is the tool talking. If a cause is
    inferred, say it as a reader would ("after the three of them fought in the boss room") or leave it out; mark
    provenance in a chip or tooltip, not in the sentence. A cause that merely restates the setting adds nothing.
12. **Jargon has no place on the page.** "first call on the bed", "works", "a shared marriage agreement", "kept fight
    without a sheet in this tab", "Raid battle · Victory" repeated three times as unlabelled chips. A chip names its
    own thing ("Illfang, day 25") or is omitted.
13. **Importance decides placement.** The fall of a floor's first boss is the event of a run and gets the lead and a
    sentence of its own; the inheritance of a dormitory bunk is not front-page news. Rank by consequence, not by the
    order the kinds appear in.
14. **Varied does not mean random.** Several genuinely different wordings per kind, chosen by features of the thing
    (who, how many, first or last, near or far, tie strength), never by `id % n` and never a synonym rotation of one
    skeleton. A sentence variant exists because the situation differs.
15. **Battle logs are told like a witness, not like a ledger.** One sentence per exchange; the result, not the
    preparation, as the verb; groups spoken as groups. A blow's damage is quoted in its sentence ("for 55 slash
    damage"); the ledger beside the sentence may repeat the figure, it does not replace it. The rest of the gauge
    arithmetic (breath, pain, nerve) stays in the ledger and the calculation sheets, and prose never recites it.
16. **Nothing is hidden to look short.** The report has no dropdowns, collapsed sections or click-to-expand controls
    (`report/tests/no_dropdowns.rs` fails on `<details>`, `<summary>` and the old toggle hooks). If a page is too
    long, summarise it: fold repeated rows into a count in one sentence, merge near-identical lines, drop rows that
    add nothing; do not fold it away.

## 2. A short before and after, from the reviewed pages

- Before: "Day 25, in the small hours: Honoka Yamaguchi came away from Illfang's Chamber with tendon damage in the right
  arm (probably after Honoka Yamaguchi, Yuki Watanabe, and Mio Tanaka fought at Illfang's Chamber; inferred, not
  recorded)."
  After: "Honoka Yamaguchi came out of the boss's room with a torn tendon in her right arm." (name the injury; drop the
  restated cause; use "they" if the sheet does not record pronouns.)
- Before: "Day 26: The apprenticeship of Argo in smithing under Coper came to an end after 0 lessons. It happened twice."
  After: "Coper took Argo on as a smithing apprentice twice, on day 22 and day 26; the first term ended with no lessons
  given."
- Before: "Koharu Abe accused Takumi Yamamoto at the Registry in Town of Beginnings, saying what Takumi Yamamoto did: took
  another person's goods."
  After: "Koharu Abe named Takumi Yamamoto at the Registry as the one who had lifted Kirito's purse." (the victim and the
  thing are recorded on the accused event's cause.)
- Before (a life): "slept at home several times, slept in a bunk many times, paid hundreds of col in rent and paid
  hundreds of col to innkeepers."
  After: nothing, or one clause ("lived in the Lamplighters' Hall all thirty days") if housing is the only thing the
  life holds.
