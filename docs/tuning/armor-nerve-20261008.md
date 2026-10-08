# Armor slots and strain gain — 2026-10-08

The owner requested roughly half general strain gain and better injury protection.
The adopted candidate uses five independently equipped armor slots and authored
`gain-share 500`. Protocol version 26 and pack/save format 46 carry the loadout;
older formats are rejected. The native decisions, external controller contract,
shared equipment resolver, ownership accounting, battle bridge and reports use
those slots together.

## Classification and difficulty

- **Mechanical / equipment contract:** helmets, torso armor, sleeves, leggings and
  shields no longer replace one another. Selection and purchases compare within
  each slot, preserve care and committed spending, and use observed stock.
- **Pacing and difficulty adjustment, explicitly requested:** positive world and
  battle strain gains are halved after personal modifiers. Relief, daily fade,
  thresholds and medical rules are unchanged. Discrete gains round down;
  continuous dungeon gain retains fractions across visits.
- **Mechanical budget fixes:** optional purchases defer when a held episode has
  no observable fee and reserve newly accepted date/wedding expenses. These fixes
  retain normal consent, payment and resolver validation.

The changes do not alter authored armor coverage/protection, boss combat profiles,
raid minimum levels or roster sizes, XP, drops or prices. Slower strain can affect
battle outcomes through nerve breaks; unchanged battle pack definitions alone do
not establish an unchanged world battle difficulty band. Final qualification and
reference-party evidence remain required.

## Actual protection and native acquisition

The retained simulation regression compares 128 matched first incoming blows per
body part, through the actual bridge and battle hit pipeline. It stops at the
first blow so longer survival cannot increase armored exposure. The authored
Floor 2 loadout reduces head wounds 100→56, each hand 95→50, and each leg 101→52;
serious wounds also decrease in each cohort. This proves protection in that
controlled encounter, not a population-wide prevention percentage.

The frozen full-length-dungeon smoke candidate used commit `779c263b`, executable
`4e250da65ad0aa0d383d448d3c50f4b3136c0c1b49a2f7a937a90f3f1eb8ab42`,
shipped content without overlays, 200 players, three floors, 90 days, seeds
1/2/42. All three native outputs validated; a separate process replayed seed 1
and verified final hash
`693bffcc1a3484a9292db873503236598a510ac826ec3120eef3457186142417`.

The 586 survivors owned 1,039 armor pieces and equipped 948, with 91 unequipped.
Only three survivors lacked any armor. Torso and arm/hand coverage existed for
583/586; leg coverage for 468/586; head coverage for 116/586. No worn piece was
broken, and aggregate remaining durability was 98.8%. Coverage counts mean a
positive authored chance, not protection from every hit.

Across 143,296 NPC participant encounters, 1,394 wounds and 115 severity-at-least-2
wounds were recorded: 9.73 and 0.80 per thousand encounters. The earlier baseline
recorded 11.27 and 1.04 respectively. Code, content, progression and exposure
changed together, so that comparison is descriptive; it does not assign the
improvement to armor alone. Serious hand injuries remain dominant (94/115).

## Progression remains unaccepted

Floor 1 cleared on day 5 in every smoke seed. Floor 2 did not clear in seed 1 and
cleared on days 69/60 in seeds 2/42. No seed cleared Floor 3. All ten actual boss
fights were solo, even though ordinary registered-guild fights applied standards.
The candidate therefore does not pass the cooperative progression goal.

The subsequent half-length-dungeon experiment is recorded separately. Its full
and short layouts use one corrected executable on paired seeds, including the
accepted-romance budget fix and the floor-cap boundary regression.

Detailed frozen evidence remains in `.work/armor-half-nerve-native/`,
`.work/armor-half-nerve-audit/`, `.work/armor-half-nerve-cooperative-fights/`,
`.work/armor-romance-budget/`, and `.work/fresh-guild-transition/`; manifests record
pack/executable identities and checked raw inputs. Focused tests and a three-seed
smoke are not full CI or final qualification.
