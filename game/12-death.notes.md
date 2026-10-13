# 12 Death: the end screen for the dead

**Decides.** Nothing: it tells. Protocol: `self.alive = false` (after which `here` is empty and no turn is asked); the story is the history page's death sheet, a public record, not the Observation.

**Pattern.** No rail, nothing to operate: one narrow column. The name alone says it (muted, hollow tier dot, dagger). One sentence in the page's grammar, four quiet facts (mourned by, wakes kept, left to whom), how it ended (the fatal battle and outing as tags, why they were there, what was still on them), who mourned, and a link to the whole life. Rust is not used: nothing needs the person.

**Cut.** The half-day strip, stress line, "the choice" paragraphs (they live on the history page), the word "dead" and "died" (the name says it).

**Data.** Real death in `runs/ref/30d` (seed 1): Agil (player 0), medic to scout, fell to a windwasp in Windcut Shelf at 11:10 on day 26, alone against two; nine mourned by day 29 (Shun Inoue, Keiko Mori, Keiko Watanabe), three wakes; left Shun Inoue his place in The Lamplighters' Hall; Rye Field Bind II and Sting Salve II still on the belt. Reproduce: `scripts/visual/vis shots --run 30d --extra agil=d0` (the death sheet), `target/iteration/worldlab bio runs/ref/30d 0`. Mio (58) is alive at day 30, so the reference character is not used.

**Protocol question.** The Observation after death says only `alive: false`. Everything here comes from the chronicle; the client needs a read of the person's own death record (who mourns, what was left).

**Bet.** The dead are told in the grammar they were told in all along, and then left alone.
