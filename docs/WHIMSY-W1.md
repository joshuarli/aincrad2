# W1 implementation

The larder card pack authors 36 finds, 30 true fares, 12 doubles and 25 creature
tastes across the three built floors. A find has a real ingredient ID, one rule,
a forage origin, hours and optional weather or preceding weather. Moon Milk is
available at night, Thunder Plum only in the morning after a recorded storm,
and Giggle Cap after rain. Actual daily weather history is bounded to two days
and is saved; a storm is rain following rain or wind.

Foraging filters eligibility before choosing a kind. A beginner may take a real
double; foraging reach plus the person's notice can distinguish it first.
Both outcomes are chronicled. The actual item remains in the same graded pantry
through gifts, shops, stores and cooking. Each double has a cooked counterpart;
any recipe choosing it produces that harmful counterpart, including ordinary
recipes accepting a food group. Heat cannot erase a double's harm.

The one-rule effects use existing conditions, meals, fatigue, notice, rest,
light and telling. Big Apple takes two pack places per apple and feeds for two
meals; Peeled Chestnut feeds properly uncooked; Grumble Radish ends a hangover;
Sleepy Pear makes a rough night sound. Moon Milk raises an actual making by one
grade at most once, capped at superb. Lantern Berry extends the real light
expiry. A shared Giggle Cap warms its actual company; Gloom Cap leaves that
company worn down. Soft remedial fares use the same Consume act as food.

ThrowTreat spends exactly one carried serving and leaves an offering for the
next actual matching encounter at that place. A loved treat lets the party leave
without a fight, loot or practice; an uninteresting offering is wasted. A held
hated thing can drive a creature off or provoke its actual encounter; the bridge
gives enraged enemies the existing authored Berserk status. Humanoids
and bosses have no tastes. Treats do not tame or retain animals.

Counters are `whimsy.named_found`, `whimsy.timed_finds`,
`whimsy.lookalike_mistakes`, `whimsy.lookalikes_spotted`,
`whimsy.named_food_consumed`, `whimsy.treats_taken`,
`whimsy.treats_wasted`, `whimsy.creatures_driven_off` and
`whimsy.creatures_enraged`. Typed chronicle receipts retain the ingredient and,
for field offerings, the creature. Tests cover real acquisition, hours and
preceding weather, mistaken and distinguished doubles, rough sleep, capped
cooking improvement, unsafe group recipes, failed consumption, actual encounter
avoidance, snapshot retention and malformed loaded packs.

The content contract adds countryside find, item-rule, cooked-double, taste and
gift tables; per-person state adds one optional offering and bounded counters.
These require the combined change's pack, protocol and save version bumps.
The card checker validates the W1 subset against its shapes and authored KDL.
Campaign calibration and the complete simulation gate remain separate checks.
