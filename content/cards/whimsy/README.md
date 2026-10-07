# Whimsy larder cards

`w1.json` contains the W1 portion of the Whimsy request: each of the three floors
has twelve finds, ten fares and the seven or nine animal tastes named in the
request. Each floor has four look-alikes, five common/five uncommon/two rare
finds, and five dishes/three soft drinks/two remedies. Across the pack every
small rule and look-alike harm appears. W0's moments and W2/W3's bouts and
rituals are separate authored content; this is not the complete 322-card request.

Run `python3 content/cards/whimsy/check.py` from the repository root. The checker
uses only the Python standard library. It rejects unknown or absent fields,
invalid numbers and closed-list words, duplicate identities, missing references,
incorrect counts, mismatched floor ingredients and mismatched KDL rule amounts.
It also checks the authored source declarations beside the cards.

The runtime world declarations live in `content/floors/<n>/whimsy-larder.kdl`,
so excluding a floor excludes all its ingredients, recipes and creature tastes.
Their words live in the corresponding codex files. Shared conditions are in
`content/whimsy/conditions.kdl`.

The twelve cooked look-alike counterparts are implementation declarations
beside their ingredients. Any recipe that actually selects a double makes that
counterpart, including recipes accepting an entire food group. It retains the
harm through storage and trade instead of becoming safe because it was cooked.
