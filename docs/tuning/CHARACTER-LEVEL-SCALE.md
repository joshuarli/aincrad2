# Character progression scale, 2026-10-07

Character level grows logarithmically in lifetime XP: the first advance costs 1,000 XP; each later cost multiplies the preceding integer cost by 1,150 permille and rounds down. Costs and cumulative totals share one implementation. XP stored on a body remains the unspent remainder. Lifetime totals use wider accounting; wire XP fields remain checked 32-bit amounts. No floor cap or level teleport is introduced.

Encounter XP uses an independent authored base of 200, danger and party shares, then personal XP modifiers. Enemies weaker than the party give no character XP. Each location discovery gives 80 XP once per person. Floor and field boss rewards are 500–1,150 XP across the ten floors. Quests reward items and knowledge; they have no additional character XP award. Proficiency and equipment ranks retain their own meanings.

All 129 ordinary monster mirrors and all 19 boss mirrors use the player mapping `experience = 1 + 4 × (level − 1)`. A floor lord uses its raid admission level, one above its floor. Player health is `160 + 320 × level`, retaining starting health 480. The third skill slot opens at level 2. Subjective danger allowances use the compressed character scale.

The world pack schema replaces `xp-per-level` with `xp-first-level`, `xp-growth`, and `encounter-xp`. This requires a pack format bump during integration; the controller wire schema is unchanged. Replays remain restricted to their content fingerprint.

## Observed levels

Three native worlds, seeds 1, 2 and 42, used 1,000 players, the ten-floor pack and a 60-day cap. This branch includes the boss recovery timer repair and predates the subsequent native muster review repair and the other campaign integrations. The program used the optimized iteration profile, with the compiler wrapper disabled; timing is not acceptance evidence. Existing saved checkpoints supply days 7 and 30, with replay to the requested boundary where necessary.

| Seed | Day | Unlocked floors | Living mean | Median | P90 | Maximum | Living people |
|---|---|---|---|---|---|---|---|
| 1 | 7 | 2 | 1.511 | 1 | 3 | 4 | 999 |
| 1 | 30 | 2 | 2.179 | 2 | 4 | 6 | 982 |
| 1 | 60 | 3 | 2.509 | 2 | 5 | 7 | 973 |
| 2 | 7 | 2 | 1.529 | 1 | 3 | 4 | 1000 |
| 2 | 30 | 2 | 2.183 | 2 | 4 | 6 | 982 |
| 2 | 60 | 3 | 2.520 | 2 | 4 | 6 | 973 |
| 42 | 7 | 2 | 1.573 | 1 | 3 | 5 | 1000 |
| 42 | 30 | 2 | 2.276 | 2 | 4 | 5 | 989 |
| 42 | 60 | 3 | 2.582 | 2 | 4 | 6 | 986 |

At day 60, third-floor residents have means 3.707, 3.537 and 3.972; medians 5, 4 and 5; and P90 level 6 in all three worlds. Their populations are 82, 54 and 37. Whole-population averages include people who settled on lower floors. The day-60 means are within half a level of the three unlocked floors; front residents have a modest lead, with a few level 6–7 outliers.

| Seed | Illfang | Bullbous | Asterius | Nephila | First uncleared boss at day 60 |
|---|---|---|---|---|---|
| 1 | 6 | 23 | 51 | 54 | Nerius |
| 2 | 7 | 13 | 42 | 47 | Nerius |
| 42 | 6 | 21 | 58 | uncleared | Nephila |

Floor 1 meets the week target. Floor 2 remains late. These runs do not establish the intended later clear windows or the ninth-floor clear target; integrated planning and campaign changes require a new batch. No old-schema saved pack was decoded with the new progression types, and no paired baseline claim is made.

## Focused checks

With the compiler wrapper disabled and local package artifacts rebuilt: eight content progression checks, one compiler schema/round-trip check, four resolver progression checks, one metrics cohort check, one compiled ten-floor world/battle scale check, and the existing personal XP/proficiency modifier check pass. A second existing analysis progression test also passes. Checks cover exact boundaries, a maximum 32-bit award with a pre-existing remainder, preserved wounds on level gain, receipt and passive-trace XP conservation, observation parity at changing costs, and identical traced/untraced hashes.

Forty-six authored battle scenarios were swept over seeds 1–20 without command errors or timeouts. All floor and field boss reference cells won 20/20, including the authored solo cells. This is an intentionally easy combat candidate, not evidence for a difficult encounter target.

The batch reports invariant, replay and duplicate-world hash checks passing in all three worlds. Its chronicle budget fails at up to 3,139 bytes per player-day against 2,048. The sampled owned-state bound passes at 226,484 bytes per player; release speed, external-input replay and the complete project gate remain unverified. No wide build, formatter, release build or push was run.

Raw worlds, sweeps, checkpoint rows, health and chronology stay under `.work/level-scale/`.
