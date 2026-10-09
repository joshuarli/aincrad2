# Giant carried weapons, 2026-10-09

The ordinary Floor 5 screen found no Catacomb Guardian attacks in 120 fights.
The first failed transition is present at entry: the giant body has two arms
with positive grip capacity but neither a main-hand nor an off-hand slot.
The engine mounts equipment on the first matching body slot and requires a
carried weapon to be mounted on a gripping part. The guardian's hammer was
therefore unusable before any damage, interruption or wound.

The shipped-content regression found the same mismatch in Asterius's axe,
the Estuary Stone Ape's staff and the Red Stair Stoneguard's staff. It checks
actual carried weapons, the first matching mount, positive canonical grip
capacity and sufficient uninjured hands. Natural weapons are excluded.
The test failed with all four named mismatches before the content correction.

The giant's existing left and right arms now provide off-hand and main-hand
mounts. Grip, anatomy, integrity and wound rules are unchanged. Carried weapons
remain vulnerable to injuries and loss. No controller-specific handling or
battle-engine exception is added. No authored IDs or wire formats change;
the changed battle pack fingerprint still prevents mixing saved runs and packs.

## Early-floor difficulty control

Restoring Asterius's authored power-15 axe significantly increases casualties.
The owner asks to retain roughly the difficulty of Floors 1–3 while increasing
later-floor pressure. An isolated Floor 2 screen compared the original
unmounted axe, its restored power 15, and restored powers 5, 7 and 10.
Each cell has twenty seeds, one commander, otherwise identical local-level
followers, local plain swords and torso armor, two local draughts and sword
proficiency 600. Known, stale and absent briefings are compared separately.

| Prepared crew, known briefing | Original wins / deaths | Restored power 15 | Restored power 10 |
| --- | --- | --- | --- |
| Three | 20 / 0 | 19 / 14 | 20 / 2 |
| Six | 20 / 0 | 20 / 3 | 20 / 1 |

The shipped correction uses axe power 10; its horns, phases, endurance,
rewards, level and entry ask are unchanged. This is an early-floor balance
control for a previously unusable weapon, selected separately from campaign
qualification. It is not an upper-floor easing overlay. Prepared-party results
still need autonomous early-floor checks. Lasting injury and loss distributions
change because the restored axe is usable; identical survival is not claimed.

The Catacomb Guardian's restored original power 3 remains beatable in all
prepared cells. Against two guardians it now lands 78 hits across twenty solo
fights, causing 900 total vitality loss, versus no hits or loss before the
mount correction. A solitary guardian still lands no hits in that screen;
usable equipment does not guarantee a hit before interruption or disarming.

## Verification and provenance

The carried-weapon regression and shipped battle pack compile, round-trip,
committed-lock and scenario-compile test pass. The existing assertion-enabled
Cardinal test binary was reused after the content-only correction.
All seven later-floor boss screens retain exactly the earlier selected curve's
metrics across 2,940 fights. No formatter or workspace-wide test run was used.

The isolated field and early-boss artifacts live under
`.work/floor4-10-curve-20261008/field-screen/`; content and scenario manifests,
failed and passing test logs, and untouched alternatives are retained.
The battlelab executable SHA-256 is
`6fde9da82322e137a1db46566df98458696d5b46a7c9cafaa8a37268e06ae943`.
These are calibration fixtures, not fresh native campaign qualification.
