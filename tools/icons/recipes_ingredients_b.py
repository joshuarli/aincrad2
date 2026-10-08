"""Floors 7 to 10 ingredients (coast, swamp, basalt highland, bamboo and lacquer country): fish, shellfish, meats, herbs, roots, fruit, nuts, grains."""
# ---- fish: back, belly (or lateral band), fins ----
add('fish-slim', [
    ('Coast Mullet', 'silver', 'shell', 'wolf-grey'), ('Pale Whiting', 'sand', 'shell', 'sand'), ('Sand Anchovy', 'silver', 'shell', 'silver'),
    ('Striped Shore Grunt', 'sand', 'resin', 'amber'), ('Log Pool Rasbora', 'bark', 'amber', 'bark'), ('Root Glassfish', 'glass', 'black-water', 'glass'),
    ('Ash Fin', 'wolf-grey', 'wet-wool', 'silk'), ('Black Step Char', 'basalt', 'wet-wool', 'silk'), ('Highland Whitefish', 'silver', 'silk', 'wet-wool'),
    ('Moor Brown Trout', 'bark', 'wet-wool', 'mud'), ('Moor Minnow', 'cinder', 'wet-wool', 'basalt'), ('Ridge Dace', 'silver', 'shell', 'silver'),
    ('Silver Crown Trout', 'silver', 'steel', 'wet-wool'), ('Hill Ayu', 'sand', 'shell', 'gilt'), ('Sazanka Spring Trout', 'wolf-grey', 'coral', 'silver'),
    ('Silver Hill Dace', 'silver', 'shell', 'silver'), ('Spotted Bamboo Char', 'mud', 'cord', 'lacquer'), ('Terrace Minnow', 'bronze', 'cord', 'bronze')])
add('fish-deep', [
    ('Black Cove Drum', 'black-water', 'mud', 'black-water'), ('Deep Cove Grouper', 'mud', 'sand', 'bark'), ('Mangrove Jack', 'rust', 'coral', 'red-rock'),
    ('Red Wake', 'red-rock', 'rust', 'rust'), ('River Mouth Bream', 'bark', 'sand', 'deep-water'), ('Bowlback', 'bark', 'resin', 'black-water'),
    ('Branch Perch', 'bark', 'shell', 'resin'), ('Bronze Back Bream', 'bronze', 'wolf-grey', 'bark'), ('Flood Carp', 'black-water', 'bark', 'bark'),
    ('Nutwater Pacu', 'bark', 'resin', 'black-water'), ('Red Tail Bream', 'bark', 'bone', 'petal'), ('Root Gourami', 'resin', 'bone', 'bark'),
    ('Black Moor Roach', 'basalt', 'wet-wool', 'rust'), ('Coldwater Perch', 'cinder', 'wet-wool', 'basalt'), ('Road Pool Grayling', 'wolf-grey', 'wet-wool', 'heather'),
    ('Redfin Crucian', 'bronze', 'cord', 'lacquer'), ('Ricefield Carp', 'bronze', 'cord', 'bark')])
add('fish-long', [
    ('Estuary Tarpon', 'steel', 'silver', 'silver'), ('Old Harbour', 'steel', 'silver', 'deep-water'), ('Silver Snook', 'silver', 'shell', 'sand'),
    ('Flooded Grove Snakehead', 'bark', 'resin', 'black-water'), ('The Fallen Bough', 'bark', 'black-water', 'bark'), ('Long Moor Burbot', 'mud', 'wet-wool', 'bark'),
    ('Red Gate Salmon', 'rust', 'coral', 'wolf-grey'), ('Red Sleeve', 'wolf-grey', 'cord', 'lacquer')])
add('fish-bottom', [
    ('Glass Estuary Goby', 'glass', 'silk', 'glass'), ('Trunk Catfish', 'black-water', 'bone', 'bark'), ('Basalt Loach', 'wolf-grey', 'basalt', 'wet-wool'),
    ('Black Bell', 'basalt', 'wet-wool', 'basalt'), ('Bamboo Loach', 'mud', 'cord', 'bark'), ('Old White Whisker', 'wolf-grey', 'cord', 'silk'),
    ('Stone Spined Goby', 'stone', 'cord', 'stone')])
add('eel', [('Long Root Eel', 'moss', 'bark', 'moss'), ('Long River Eel', 'bark', 'cord', 'mud')])
# ---- meat ----
add('slab', [
    ('River Crocodile Cut', 'bone', 'horn'), ('Surf Turtle Meat', 'coral', 'shell'), ('Tide Crab Flesh', 'shell', 'coral'), ('Hornbill Breast', 'bloom', 'horn'),
    ('Root Turtle Cut', 'flesh', 'horn'), ('Ridge Vulture Breast', 'rust', 'wet-wool'), ('Bamboo Serpent Cut', 'cord', 'shell'), ('Hill Boar Loin', 'rust', 'chalk')])
add('joint', [('Branch Ape Shoulder', 'flesh', 'bone', 'horn'), ('Basalt Ram Neck', 'flesh', 'bone', 'horn'), ('Black Hound Shoulder', 'rust', 'bone', 'horn'),
              ('Castle Salted Fowl', 'bloom', 'bone', 'chalk')])
add('grub', [('Resin Beetle Larva', 'resin', 'bark')])
# ---- herbs, leaves, greens ----
add('leek', [('Lemongrass', 'palm', 'reed'), ('Rank Grass', 'palm', 'sand'), ('Tree Lemongrass', 'moss', 'bone')])
add('sprig', [('Marsh Sage', 'canal', 'sand'), ('Salt Glasswort', 'palm', 'moss'), ('Black Heather Tips', 'vine', 'heather'), ('Bog Myrtle Tips', 'moss', 'bark'),
              ('Heath Thyme', 'moss', 'heather'), ('Marsh Rosemary', 'moss', 'rust'), ('Road Mugwort', 'fern', 'silk')])
add('leaf', [('Black Water Cress', 'moss', 'vine'), ('Mountain Sorrel', 'leaf', 'bark'), ('Ridge Kale', 'moss', 'wet-wool'), ('Sundew Leaf', 'petal', 'rust'),
             ('Winter Petal', 'petal', 'petal'), ('Camellia Petal', 'lacquer', 'lacquer'), ('Hedge Leaf', 'vine', 'bark'), ('Hill Tea Leaf', 'bamboo', 'bark'),
             ('Red Leaf', 'lacquer', 'bark'), ('Red Nettle', 'lacquer', 'vine')])
add('fiddlehead', [('Fern Fiddle', 'moss', 'vine'), ('Flood Fern Tips', 'fern', 'moss'), ('Bracken Tip', 'vine', 'bark')])
add('tuft', [('Sea Sparkle', 'tide', 'glass'), ('Bridge Lichen', 'fern', 'bark'), ('Dead Bark Lichen', 'wolf-grey', 'bark'), ('Ember Moss', 'rust', 'basalt'),
             ('Iceland Moss', 'wet-wool', 'basalt'), ('Slate Lichen', 'wolf-grey', 'basalt')])
add('bracket', [('Foxfire Shelf', 'fern', 'bark'), ('Sleep Shelf', 'bone', 'bark'), ('Wake Shelf', 'limestone', 'bark'), ('Trunk Oyster Mushroom', 'wolf-grey', 'bone'),
                ('Hill Maitake', 'mud', 'cord'), ('Shrine Foxfire', 'fern', 'ironbark')])
add('shoot', [('Young Bamboo Shoots', 'mud', 'cord')])
# ---- flowers ----
add('flower', [('Dawn Hibiscus', 'petal', 'amber', 'palm'), ('Day Jasmine', 'shell', 'resin', 'palm'), ('Night Jasmine', 'chalk', 'limestone', 'vine'),
               ('Rope Orchid', 'heather', 'resin', 'vine'), ('Bitter Meadow', 'limestone', 'sand', 'moss'), ('Meadowsweet', 'chalk', 'amber', 'moss'),
               ('Frost Flower', 'silk', 'glass', 'wet-wool'), ('Steam Flower', 'chalk', 'amber', 'moss')])
add('raceme', [('Kudzu Flower', 'heather', 'vine'), ('Wisteria Bloom', 'wet-wool', 'vine')])
add('bulb', [('Rose Gall', 'bark', 'bloom'), ('Rose-Tree Bud', 'bloom', 'vine'), ('Fire Lily Bulb', 'shell', 'lacquer'), ('Ginger Bud', 'cord', 'coral'), ('Torch Bud', 'cord', 'bamboo')])
# ---- fruit, berries, pods, nuts ----
add('apple', [('Coast Lime', 'palm', 'moss'), ('Rose Apple', 'bloom', 'vine'), ('Red Gate Persimmon', 'red-rock', 'vine')])
add('plum', [('Hill Plum', 'bamboo', 'vine')])
add('fig', [('Bridge Fig', 'heather', 'flesh')])
add('melon', [('River Cucumber', 'palm', 'vine'), ('River Papaya', 'coral', 'palm'), ('Green Breadfruit', 'moss', 'bark')])
add('berries', [('Crab Roe Bait', 'coral', 'coral'), ('Dune Bittersweet', 'petal', 'vine'), ('Sea Grape', 'heather', 'palm'), ('Tree Pepper', 'black-water', 'vine'),
                ('Cowberry', 'petal', 'moss'), ('Crowberry', 'basalt', 'moss'), ('Highland Bilberry', 'deep-water', 'moss'), ('Yellow Cloudberry', 'amber', 'moss')])
add('pod', [('Dune Chili', 'petal', 'palm'), ('Levee Tamarind', 'bark', 'sand'), ('Mountain Adzuki', 'lacquer', 'bamboo'), ('Numbing Pepper', 'vine', 'bark')])
add('coconut', [('Shore Coconut', 'bark', 'shell')])
add('nut', [('Canopy Walnut', 'bark', 'vine'), ('Milk Walnut', 'moss', 'vine'), ('Boar Chestnut', 'bark', 'bamboo'), ('Fan Nut', 'ash', 'bamboo')])
# ---- roots ----
add('root', [('Bitter Cassava', 'bark', 'sand'), ('Spring Horseradish', 'cord', 'bamboo')])
add('rhizome', [('Shore Ginger', 'sand', 'resin')])
# ---- grain, meal, paste, sweetness ----
add('grain', [('Moor Oats', 'dust', 'reed'), ('Sweet Gale Catkin', 'resin', 'bark'), ('Wall Rye', 'mud', 'bone'), ('Terrace Buckwheat', 'dust', 'bamboo')])
add('pouch', [('Sluve Smoked Nut Meal', 'bark', 'cord'), ('Veld Stoneground Oatmeal', 'shell', 'wet-wool')])
add('lump', [('Coconut Bait Paste', 'shell', 'sand'), ('Volupta Brown Sugar', 'bark', 'sand'), ('Amber Chew', 'resin', 'amber'), ('Rose Fruit Bait', 'bloom', 'sand'),
             ('Oat Bait Paste', 'dust', 'wet-wool'), ('Ram Fat Bait', 'chalk', 'wet-wool'), ('Boar Fat Bait', 'chalk', 'cord'), ('Millet Rice Bait', 'cord', 'ash')])
add('jug', [('Palm Sap', 'red-sand', 'palm', 'palm'), ('Sour Sap', 'red-sand', 'moss', 'bark')])
add('jar', [('Sazanka White Miso', 'limestone', 'linen', 'cord')])
add('honeycomb', [('Mangrove Honey', 'sand', 'bark'), ('Trunk Honey', 'resin', 'bark')])
add('stalk', [('Cane Joint', 'reed', 'shell')])
