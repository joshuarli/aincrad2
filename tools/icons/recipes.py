"""One recipe per thing of floors 1 to 3, written from its description in the codex pack.
`python3 recipes.py` checks every item and creature has one and rewrites the `icon` lines in the codex files."""
import re, sys, pathlib
REPO = pathlib.Path(__file__).resolve().parents[2]

def R(shape, a, b=None, c=None): return (shape, a, b, c)
S, FS = 'fish-slim', 'fish-deep'
r = {}; SRC = {}; _cur = ['recipes.py']
def add(shape, rows):
    for name, *mats in rows:
        assert name not in r or SRC[name] == _cur[0], ('recipe given twice', name, SRC[name], _cur[0])
        r[name] = R(shape, *mats); SRC[name] = _cur[0]

# ---- fish -----------------------------------------------------------------------------------------------------------------
add('fish-slim', [
    ('Mud Minnow', 'cowhide', 'horn', 'oak'), ('Silver Sardine', 'silver', 'horn', 'silver'), ('River Dace', 'silver', 'steel', 'silver'), ('Rainbow Trout', 'leaf', 'red-scale', 'silver'),
    ('Speckled Char', 'boar-brown', 'horn', 'wolf-grey'), ('Moonscale Salmon', 'silver', 'steel', 'steel'),
    ('Tarn Minnow', 'silver', 'horn', 'silver'), ('Stone Dace', 'stone', 'horn', 'silver'), ('Saddle Char', 'wolf-grey', 'horn', 'horn'), ('Blue Tarn Trout', 'lapis', 'silver', 'silver'),
    ('Leaf Minnow', 'cowhide', 'boar-brown', 'oak'), ('Dessel Dace', 'silver', 'horn', 'silver'), ('Rain Trout', 'fern', 'horn', 'boar-brown'), ('Black Pool Char', 'boar-brown', 'horn', 'bone'),
    ('Needle Rain', 'silver', 'steel', 'silver')])
add('fish-deep', [
    ('Brown Perch', 'oak', 'amber', 'red-scale'), ('Pond Carp', 'bronze', 'horn', 'oak'), ('Golden Koi', 'amber', 'horn', 'bronze'), ('The Old King of the Mere', 'wolf-grey', 'bronze', 'bronze'),
    ('Redfin Rudd', 'bronze', 'horn', 'red-scale'), ('Pasture Carp', 'oak', 'horn', 'bronze'), ('Spring Chub', 'wolf-grey', 'horn', 'silver'), ('Redstone Perch', 'red-scale', 'boar-brown', 'red-scale'), ('Broadback', 'wolf-grey', 'bronze', 'bronze'),
    ('Mist Roach', 'silver', 'horn', 'silver'), ('Woodland Chub', 'wolf-grey', 'horn', 'oak'), ('Russet Perch', 'red-scale', 'horn', 'red-scale'), ('Beech Bream', 'bronze', 'horn', 'oak')])
add('fish-long', [('Glass Pike', 'glass', 'silk', 'glass'), ('The Millrace Widow', 'boar-brown', 'wolf-grey', 'boar-brown'), ('Hookjaw Lake Trout', 'wolf-grey', 'horn', 'wolf-grey'), ('Long Barbel', 'cowhide', 'horn', 'oak'), ('Rootfather', 'ironbark', 'wolf-grey', 'oak')])
add('fish-bottom', [('Pond Loach', 'oak', 'horn', 'cowhide'), ('Whiskered Catfish', 'wolf-grey', 'horn', 'wolf-grey'), ('Gully Loach', 'cowhide', 'horn', 'oak'), ('Slate Burbot', 'stone', 'wolf-grey', 'stone'), ('Copper Bell', 'bronze', 'horn', 'bronze'), ('Root Gudgeon', 'oak', 'horn', 'oak')])
add('eel', [('River Eel', 'oak', 'horn', 'boar-brown'), ('Moss Eel', 'fern', 'leaf', 'fern')])
add('crayfish', [('Crayfish', 'leaf', 'oak', 'leaf')])

# ---- materials and keys -----------------------------------------------------------------------------------------------------
add('hide', [('Boar Hide', 'boar-brown'), ('Burrower Hide', 'cowhide'), ('Highland Hide', 'horn')])
add('pelt', [('Wolf Pelt', 'wolf-grey'), ('Mist Wolf Pelt', 'silk')])
add('fang', [('Wolf Fang', 'bone', 'horn'), ('Alpha Fang', 'bone', 'horn'), ("Burrower's Claw", 'horn', 'cowhide'), ('Greyback Fang', 'amber', 'horn')])
add('lump', [('Kobold Iron', 'bog-iron', 'stone'), ('Redstone Core', 'red-scale', 'stone'), ('Curd Bait', 'horn', 'horn'), ('Ironbark Knot', 'ironbark', 'stone'), ('Chestnut Paste Bait', 'oak', 'oak')])
add('armour-plate', [('Wasp Chitin', 'oak', 'cowhide'), ("Sentinel's Plate", 'bog-iron', 'cowhide'), ('Frontier Shear Plate', 'steel', 'linen')])
add('stalk', [('Nepent Stalk', 'cowhide', 'horn'), ('Broadback Gill Bar', 'bone', 'horn'), ('Nerius Black Heartwood', 'ironbark', 'boar-brown')])
add('hank', [('Nepent Vine', 'ash', 'oak'), ('Glassweb Silk', 'silk', 'linen'), ('Blue bow thread', 'lapis', 'linen')])
add('boards', [('Sawn Timber', 'ash', 'oak')]); add('bolt', [('Bolt of Cloth', 'linen', 'cowhide')])
add('flask', [('Lamp Oil', 'amber', 'oak', 'glass')])
add('bead', [('Hollow Amber', 'amber')]); add('bulb', [('Nepent Ovule', 'horn', 'leaf')])
add('spike', [("Queen's Sting", 'boar-brown', 'horn'), ("Lord's Tail Spine", 'bone', 'horn'), ('Storm Hornet Wing Rib', 'amber', 'horn'), ('Needle Rain Fin Ray', 'silver', 'horn')])
add('scale', [("The Old King's Scale", 'bronze', 'amber')])
add('horn', [('Ox Horn', 'horn', 'oak'), ('Bullbous Horn', 'horn', 'bone'), ('Asterius King Horn', 'horn', 'bog-iron'), ('Uncracked Ox Horn', 'amber', 'horn')])
add('wing', [('Windwasp Wing', 'glass', 'horn')]); add('pouch', [('Hornet Venom Sac', 'cowhide', 'linen'), ('Spider Venom Sac', 'boar-brown', 'linen'), ('Regina Silk Heart', 'silk', 'horn'), ('Dessel Acorn Meal', 'linen', 'cowhide')])
add('ring', [('Taurus Iron Ring', 'bog-iron')])
add('pebble', [('Copper Bell Otolith', 'bone', 'red-scale'), ('Moss-green stone', 'stone', 'fern'), ('Whistling stone', 'stone', 'wolf-grey'), ('Lapis pebble', 'lapis', 'silver'), ('Redstone water-smoothed chip', 'red-scale', 'stone')])
add('pin', [('Redstone Cooper Pin', 'red-scale', 'red-scale'), ('Elf-Tempered Rivet', 'steel', 'steel'), ('Elf Sleeve Rivet', 'steel', 'bog-iron')])
add('seal', [('Lapis Rivet Die', 'lapis', 'bog-iron'), ('Herd Ledger Seal', 'horn', 'oak'), ('Cracked Taurus Seal', 'clay', 'clay')])
add('branch', [('Ironbark Root Crook', 'ironbark', 'oak'), ('Rootfather Jaw Fork', 'bone', 'horn')])
add('spool', [('Moonroot Spool', 'silk', 'oak')]); add('weaver-comb', [("Dessel Weaver's Comb", 'oak')])
add('sheet', [('Blank Page', 'linen', 'horn'), ('Split Banner Token', 'fern', 'boar-brown'), ('Archway sketch', 'linen', 'horn'), ('Track rubbing', 'linen', 'wolf-grey'), ('Beacon charcoal rubbing', 'linen', 'stone'), ('Song on a scrap', 'linen', 'horn'),
    ('Herd silhouette sketch', 'linen', 'cowhide'), ('Empty horn sketch', 'linen', 'horn'), ('Beetle-wing sketch', 'linen', 'oak'), ('Orange-scented paper', 'linen', 'amber'), ('Green-light sketch', 'linen', 'leaf'), ('Web bead sketch', 'linen', 'silk'),
    ('Fern rubbing', 'linen', 'fern'), ('Pale trunk charcoal', 'linen', 'stone')])
add('scroll', [("The Lord's Armory", 'cowhide', 'boar-brown'), ('Pasture panorama', 'linen', 'oak')])
add('charm', [('Hollow Charm', 'amber', 'ash')])

# ---- larder -----------------------------------------------------------------------------------------------------------------
add('slab', [('Boar Loin', 'flesh', 'horn'), ('Mesa Goat Flank', 'flesh', 'horn'), ('Redstone Belly Strip', 'flesh', 'amber'), ('Fog Bat Breast', 'flesh', 'horn'), ('Brood Spider Leg Meat', 'horn', 'horn')])
add('joint', [('Wolf Haunch', 'flesh', 'bone', 'horn'), ('Mutton', 'flesh', 'bone', 'horn'), ('Ox Shin', 'flesh', 'bone', 'horn')])
add('ribs', [('Mist Wolf Rib', 'flesh', 'bone')]); add('hare', [('Field Hare', 'cowhide', 'horn')])
add('sprig', [('Nepent Shoots', 'fern', 'horn'), ('Hill Thyme', 'fern', 'oak'), ('Watercress', 'leaf', 'fern'), ('Rock Cress', 'leaf', 'oak'), ('White Clover Tips', 'leaf', 'horn'), ('Fern Crozier', 'fern', 'leaf'), ('Wild thyme sprig', 'fern', 'oak'), ('Fennel umbels', 'fern', 'oak')])
add('leaf', [('Rain Nettle', 'leaf', 'fern'), ('Beech leaf', 'leaf', 'oak'), ('Sorrel leaf', 'leaf', 'oak'), ('Moonroot leaf', 'leaf', 'silk'), ('Wood sorrel leaf', 'leaf', 'oak'), ('Berry-stained leaf', 'fern', 'red-scale'), ('Silver-backed leaf', 'silver', 'fern')])
add('leek', [('Highland Leek', 'leaf', 'bloom')])
add('mushroom', [('Brown Cap Mushroom', 'cowhide', 'horn'), ('Velvet Mushroom', 'boar-brown', 'horn')])
add('berries', [('Mesa Juniper Berry', 'lapis', 'fern'), ('Puffball Buttons', 'horn', 'fern'), ('Rowan Fruit', 'red-scale', 'leaf')])
add('apple', [('Crab Apples', 'amber', 'oak')]); add('nut', [('Forest Chestnut', 'oak', 'leaf'), ('Beech Nut', 'cowhide', 'horn')])
add('grain', [('Wild Rye Heads', 'amber', 'ash')]); add('honeycomb', [('Wild Honey', 'amber', 'cowhide')])
add('grub', [('Wasp Grubs', 'horn', 'oak'), ('Red Worms', 'red-scale', 'fern'), ('Wind Grub', 'horn', 'oak'), ('Silk Nest Grub', 'silk', 'red-scale')])
add('flower', [('Pressed gentian', 'lapis', 'amber', 'leaf'), ('Pressed violet', 'lapis', 'amber', 'leaf'), ('Chamomile head', 'horn', 'amber', 'leaf'), ('Pressed foxglove', 'bloom', 'amber', 'leaf')])

# ---- dishes and drink -------------------------------------------------------------------------------------------------------
add('bowl', [("Hunter's Stew", 'oak', 'stew', 'flesh'), ('Eel over Rice', 'oak', 'horn', 'boar-brown'), ("Fisherman's Chowder", 'oak', 'horn', 'red-scale'), ('Mushroom Soup', 'oak', 'stew', 'horn'),
    ("Herder's Milk Stew", 'oak', 'horn', 'flesh'), ('Gully Fish Dumplings', 'oak', 'horn', 'horn'), ('Tarn and Spring Chowder', 'oak', 'horn', 'lapis'), ('Clover and Puffball Broth', 'oak', 'ash', 'horn'),
    ('Mesa Beef Bowl', 'oak', 'horn', 'flesh'), ('Tremble Cream', 'oak', 'horn', 'horn'), ('Forest Three-Fish Pot', 'clay', 'boar-brown', 'silver'), ('Nettle Root Broth', 'oak', 'fern', 'horn'),
    ('Dessel Mushroom Noodles', 'oak', 'boar-brown', 'horn'), ('Zumfut Chestnut Supper', 'oak', 'oak', 'horn')])
add('plate', [('Grilled Rainbow Trout with Herb Butter', 'horn', 'leaf', 'amber'), ('Salt-Baked Koi', 'horn', 'horn', 'amber'), ('Salt Salmon and Rice', 'horn', 'silver', 'horn'), ('Poached Glass Pike with Cress', 'horn', 'glass', 'leaf'),
    ('The Old King, Served Whole', 'oak', 'bronze', 'amber'), ('Cress-Rubbed Goat', 'stone', 'flesh', 'leaf'), ('Red Belly and Rye', 'clay', 'amber', 'flesh'), ('Tarn Fish Griddle', 'bog-iron', 'bronze', 'amber'),
    ('Hookjaw and Slate Roast', 'clay', 'wolf-grey', 'amber'), ("The Herdsmen's Long Table", 'oak', 'amber', 'horn'), ('Salted Curd and Grubs', 'bog-iron', 'horn', 'amber'),
    ('Wolf Ribs with Chestnuts', 'clay', 'flesh', 'oak'), ('Bat Breast with Rowan', 'clay', 'flesh', 'red-scale'), ('Spider Leg Cream Pan', 'bog-iron', 'horn', 'leaf'), ('Root Run Fry', 'clay', 'silver', 'fern'),
    ('Char and Barbel under Leaves', 'leaf', 'silver', 'cowhide'), ('The Beech Feast', 'oak', 'oak', 'silver')])
add('skewer', [('Boar Skewers', 'ash', 'flesh', 'cowhide'), ('Forest Dumpling Skewers', 'ash', 'horn', 'cowhide')])
add('pie', [('Mutton Pie', 'amber', 'stew', 'clay'), ('Taran Leek Pie', 'amber', 'leaf', 'clay'), ('Rowan Nut Tart', 'ash', 'red-scale', 'clay')])
add('cake', [('Honey Cakes', 'ash', 'amber', 'amber'), ('Tremble Shortcake', 'ash', 'horn', 'red-scale'), ('Windcut Rye Cakes', 'bronze', 'amber', 'amber'), ('Dessel Rowan Milk Cakes', 'horn', 'red-scale', 'red-scale')])
add('toast', [('Sardines on Toast', 'cowhide', 'silver', 'amber'), ('Black Bread with Cream', 'boar-brown', 'horn', 'horn'), ('Beech Reach Fish Loaf', 'horn', 'silver', 'leaf')])
add('mug', [('Tolbana Black Ale', 'oak', 'horn', 'bronze'), ('Honey Milk', 'oak', 'horn', 'amber'), ('Hill Tea', 'bog-iron', 'amber', 'bog-iron'), ('Urbus Cream Tea', 'horn', 'horn', 'oak'), ('Taran Clover Milk', 'oak', 'horn', 'leaf'),
    ('Juniper Small Beer', 'oak', 'horn', 'bronze'), ('Zumfut Nut Ale', 'oak', 'horn', 'bog-iron'), ('Dessel Rowan Cup', 'clay', 'red-scale', 'bronze'), ('Beech Milk Tea', 'oak', 'horn', 'cowhide'), ('Warm Chestnut Milk', 'oak', 'horn', 'cowhide')])
add('jug', [('Horunka Cider', 'clay', 'ash', 'oak'), ('Forest Mead', 'clay', 'oak', 'amber'), ('Pasture Mead', 'clay', 'oak', 'amber'), ('Rye Water', 'clay', 'oak', 'oak')])
add('bottle', [('Old Mill Clear', 'glass', 'oak', 'glass'), ('Highland Draught', 'leaf', 'ash', 'glass'), ('Cress Draught', 'fern', 'ash', 'glass'), ('Strong Cress Draught', 'leaf', 'oak', 'glass'), ('Mesa Slow Draught', 'horn', 'oak', 'glass'),
    ('Rowan Cellar Wine', 'amber', 'oak', 'glass'), ('Mist Draught', 'fern', 'ash', 'glass'), ('Rain Nettle Draught', 'leaf', 'oak', 'glass'), ('Strong Rain Nettle Draught', 'fern', 'oak', 'glass'), ('Mistwood Draught', 'amber', 'oak', 'glass')])
add('flask', [('Wind Tonic', 'amber', 'oak', 'glass'), ('Clear-Sight Tonic', 'fern', 'oak', 'glass')])
add('jar', [('Sting Salve', 'clay', 'linen', 'cowhide'), ('Antivenom Paste', 'clay', 'linen', 'cowhide')])
add('pot', [('Hornet Smoke', 'clay', 'wolf-grey'), ('Fog Veil Pot', 'clay', 'silk')])
add('bandage', [('Rye Field Bind', 'ash', 'linen'), ('Spiderweb Dressing', 'silk', 'linen')])
add('net', [('Windwasp Snare', 'linen', 'bog-iron'), ('Mist Snare Net', 'linen', 'bog-iron')])
add('torch', [('Field Torch', 'oak', 'amber', 'boar-brown')]); add('lantern', [('Field Lantern', 'bog-iron', 'horn', 'amber')]); add('cresset', [('Kobold Cresset', 'bog-iron', 'amber')])

# ---- gear -------------------------------------------------------------------------------------------------------------------
add('sword', [("Recruit's Practice Blade", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Sword', 'bog-iron', 'cowhide', 'bog-iron'), ('Anneal Blade', 'steel', 'cowhide', 'bog-iron'), ('Kobold-Iron Sword', 'bog-iron', 'oak', 'bog-iron'),
    ('Mesa Plain Sword', 'bog-iron', 'horn', 'bog-iron'), ('Fogbound Sword', 'steel', 'ash', 'bog-iron'), ('Sleeve Rivet Sword', 'steel', 'ash', 'steel')])
add('sabre', [("Recruit's Practice Sabre", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Sabre', 'bog-iron', 'cowhide', 'bog-iron'), ('Kobold-Iron Scimitar', 'bog-iron', 'oak', 'bog-iron'), ('Fang-Edged Falchion', 'bog-iron', 'ash', 'horn'),
    ('Mesa Plain Curved Sword', 'bog-iron', 'oak', 'bog-iron'), ('Root Crescent', 'steel', 'oak', 'bog-iron')])
add('rapier', [("Recruit's Practice Rapier", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Rapier', 'bog-iron', 'cowhide', 'bog-iron'), ('Kobold-Iron Rapier', 'bog-iron', 'oak', 'bog-iron'), ('Amber-Set Rapier', 'steel', 'ash', 'amber'),
    ('Mesa Fleuret', 'bog-iron', 'cowhide', 'horn'), ('Wing Rib Fleuret', 'bog-iron', 'cowhide', 'amber'), ('Fog Needle', 'steel', 'silk', 'steel'), ('Regina Thread Rapier', 'steel', 'silk', 'steel')])
add('spear', [("Recruit's Practice Spear", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Spear', 'bog-iron', 'ash', 'bog-iron'), ('Kobold-Iron Spear', 'bog-iron', 'cowhide', 'bog-iron'), ('Redstone Spear', 'red-scale', 'oak', 'bog-iron'),
    ('Horn Ferrule Spear', 'bog-iron', 'oak', 'horn'), ('Elf Pike', 'steel', 'ash', 'steel')])
add('mace', [("Recruit's Practice Mace", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Mace', 'bog-iron', 'bog-iron', 'bog-iron'), ('Kobold-Iron Mace', 'bog-iron', 'bog-iron', 'bog-iron'), ('Herdsman Mace', 'red-scale', 'oak', 'bog-iron'), ('Root Knob Mace', 'oak', 'oak', 'bog-iron')])
add('knife', [("Recruit's Practice Knife", 'bog-iron', 'horn', 'bog-iron'), ('Tolbana Iron Knife', 'bog-iron', 'cowhide', 'bog-iron'), ('Mesa Plain Knife', 'bog-iron', 'ash', 'bog-iron'), ('Mist Thorn Knife', 'steel', 'ash', 'steel'), ('Regina Fang Blade', 'boar-brown', 'silk', 'steel')])
add('hatchet', [("Recruit's Practice Hatchet", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Hatchet', 'bog-iron', 'ash', 'bog-iron'), ('Wind Hook', 'bog-iron', 'oak', 'bog-iron'), ('Bullbous Hook Axe', 'bog-iron', 'oak', 'horn'), ('Silk Cutter', 'steel', 'oak', 'steel')])
add('greatsword', [("Recruit's Practice Greatsword", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Greatsword', 'bog-iron', 'cowhide', 'bog-iron'), ('The Lord\'s Edge', 'bog-iron', 'boar-brown', 'amber'), ('Ur Broadblade', 'bog-iron', 'cowhide', 'bog-iron'),
    ('Mistfall Greatsword', 'steel', 'cowhide', 'steel'), ('Sentinel Greatsword', 'steel', 'cowhide', 'steel'), ('Grove Silk Greatsword', 'steel', 'silk', 'steel')])
add('greataxe', [("Recruit's Practice Greataxe", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Greataxe', 'bog-iron', 'ash', 'bog-iron'), ('Mesa Plain Greataxe', 'bog-iron', 'oak', 'red-scale'), ('Kingbreaker Axe', 'bog-iron', 'horn', 'bone'),
    ('Herd King Greataxe', 'bog-iron', 'horn', 'bronze'), ('Fogsplit Greataxe', 'steel', 'ironbark', 'bog-iron'), ('Nerius Cleaver', 'ironbark', 'ironbark', 'bone'), ('Rootfather Splitter', 'bone', 'oak', 'steel')])
add('staff', [("Recruit's Practice Staff", 'ash', 'ash'), ('Tolbana Ironshod Staff', 'ash', 'bog-iron'), ('Sap-Cured Wading Staff', 'ash', 'amber'), ('Mesa Plain Staff', 'oak', 'bog-iron'), ('Gale Staff', 'oak', 'horn'), ('Seal Head Staff', 'oak', 'horn'),
    ('Mistwood Staff', 'ash', 'oak'), ("Weaver's Beech Staff", 'ash', 'oak')])
add('halberd', [("Recruit's Practice Halberd", 'bog-iron', 'ash', 'bog-iron'), ('Tolbana Iron Halberd', 'bog-iron', 'ash', 'bog-iron'), ('Mesa Plain Halberd', 'bog-iron', 'oak', 'bog-iron'), ('Mist Glade Halberd', 'steel', 'ash', 'bog-iron')])
add('hammer', [('Mesa Plain Hammer', 'bog-iron', 'cowhide', 'bog-iron'), ('Bullbous Horn Maul', 'horn', 'oak', 'bog-iron'), ('Blackbark Maul', 'ironbark', 'oak', 'bog-iron'), ('Root Crook Hammer', 'bog-iron', 'ironbark', 'ironbark')])
add('pick', [('Stinger', 'boar-brown', 'ash', 'bog-iron'), ('Taurus Pick', 'bog-iron', 'oak', 'bog-iron'), ('Broadback War Pick', 'bog-iron', 'horn', 'bone'), ('Grove Thorn War Pick', 'steel', 'oak', 'steel')])
add('rod', [('Trout Rod', 'ash', 'linen', 'bog-iron'), ('Pike Rod', 'ash', 'cowhide', 'bronze'), ('Pasture Switch Rod', 'ash', 'cowhide', 'bog-iron'), ('Copper Ring Rod', 'ash', 'cowhide', 'bronze'), ('Beech Run Rod', 'ash', 'cowhide', 'bog-iron'), ('Needle Rain Rod', 'ash', 'silk', 'steel')])
add('cloak', [("Novice's Traveling Cloak", 'wolf-grey', 'linen', 'bog-iron'), ('Barkward Cloak', 'ironbark', 'cowhide', 'bone')])
add('coat', [('Coat of Midnight', 'ironbark', 'ironbark'), ('Sentinel Coat', 'cowhide', 'bog-iron'), ('Wolfhide Coat', 'silk', 'wolf-grey')])
add('vest', [('Kobold Hide Vest', 'boar-brown', 'linen'), ('Kingscale Mail', 'bog-iron', 'bronze'), ('Highland Jerkin', 'horn', 'amber'), ('Mesa Guard', 'bog-iron', 'red-scale'), ('Square Rivet Jerkin', 'horn', 'cowhide')])
add('gauntlet', [('Burrower Gauntlets', 'cowhide', 'horn')])
add('hook-hand', [('Iron Hand', 'boar-brown', 'bog-iron')]); add('arm-brace', [('Braced Arm', 'bog-iron', 'cowhide')]); add('peg-leg', [('Peg Leg', 'ash', 'wolf-grey', 'bog-iron')])
add('cap', [('Windward Cap', 'cowhide', 'bog-iron'), ("Cooper's Cap", 'cowhide', 'red-scale')])
add('bracers', [('Taurus Mail Sleeves', 'bog-iron', 'boar-brown'), ('Mesa Hide Bracers', 'cowhide', 'horn'), ('Glassweb Bracers', 'silk', 'cowhide'), ('Fog Cured Bracers', 'wolf-grey', 'cowhide'), ('Shear Plate Bracers', 'wolf-grey', 'steel')])
add('greaves', [('Redstone Greaves', 'red-scale', 'cowhide')])
add('leggings', [('Mesa Plain Leggings', 'cowhide', 'cowhide'), ('Elf Mail Chausses', 'steel', 'cowhide'), ('Root Hide Leggings', 'cowhide', 'oak')])
add('hood', [('Mist Hood', 'silk', 'linen'), ('Moonroot Silk Hood', 'silk', 'silk')])
add('curtain', [('Boar-Hide Door Curtain', 'cowhide', 'bog-iron'), ('Zumfut Silk Curtain', 'silk', 'oak')])
add('chair', [('Hide Sling Chairs', 'cowhide', 'ash')]); add('shelf', [('Urbus Cream Cupboard', 'oak', 'horn'), ('Rootway Drip Shelf', 'oak', 'clay')])
add('rug', [('Taran Hide Rug', 'horn', 'cowhide')]); add('bench', [('Mesa Window Bench', 'ash', 'oak')]); add('bed', [('Dessel Chestnut Bed', 'oak', 'fern', 'linen')])

# ---- books ------------------------------------------------------------------------------------------------------------------
add('book', [('Guide', 'linen', 'horn', 'cowhide'), ("The Apprentice's Hammer", 'cowhide', 'horn', 'bog-iron'), ('Needle and Awl', 'linen', 'horn', 'cowhide'), ("A Forester's Table", 'fern', 'horn', 'oak'),
    ('On the Curing of Hides', 'oak', 'horn', 'cowhide'), ('Kobold Ironwork', 'linen', 'horn', 'bog-iron'), ('The Hollow Notebook', 'ash', 'horn', 'amber'), ('Lake and Pan', 'fern', 'horn', 'oak'),
    ("The Cellarman's Hand", 'boar-brown', 'horn', 'bronze'), ("The Angler's Almanac", 'lapis', 'horn', 'silver'), ('The Stillroom Book', 'leaf', 'horn', 'oak'),
    ("The Herdsman's Workshop", 'cowhide', 'horn', 'bog-iron'), ('Milk, Grain and the High Table', 'horn', 'linen', 'amber'), ('Casks Above the Grass', 'oak', 'horn', 'bronze'), ('Still Water on the Tables', 'lapis', 'horn', 'silver'),
    ('A Staff for the Shelf Road', 'ash', 'horn', 'oak'), ('Horn at the Socket', 'wolf-grey', 'horn', 'horn'), ('Four Corners in Leather', 'cowhide', 'horn', 'bronze'), ('The Balanced Butt', 'oak', 'horn', 'bronze'),
    ('At the Taurus Throne', 'red-scale', 'horn', 'bog-iron'), ('Bark, Rivet and Seam', 'oak', 'horn', 'steel'), ("A Mistwood Forester's Table", 'fern', 'horn', 'oak'), ('Under a Low Cellar Roof', 'clay', 'horn', 'bronze'),
    ('Where the Beech Falls', 'leaf', 'horn', 'silver'), ('The Frontier Blade', 'silk', 'horn', 'steel'), ('Iron around Living Wood', 'ironbark', 'horn', 'oak'), ('The Dry Thread', 'silk', 'horn', 'linen'),
    ('Grain beneath the Hand', 'oak', 'horn', 'cowhide'), ('Nerius Cut Open', 'horn', 'horn', 'ironbark')])

# ---- creatures --------------------------------------------------------------------------------------------------------------
add('boar', [('Frenzy Boar', 'boar-brown', 'cowhide', 'bone')])
add('wolf', [('Dire Wolf', 'wolf-grey', 'horn', 'amber'), ('Hill Wolf', 'stone', 'horn', 'amber'), ('Mist Wolf', 'steel', 'horn', 'amber'), ('Greyback Wolf', 'wolf-grey', 'horn', 'amber')])
add('nepent', [('Little Nepent', 'cowhide', 'red-scale', 'leaf')]); add('nepent-bloom', [('Flowering Nepent', 'cowhide', 'bloom', 'leaf')])
add('wasp', [('Thornback Wasp', 'boar-brown', 'horn', 'glass'), ('Windwasp', 'stone', 'horn', 'glass'), ('Storm Hornet', 'boar-brown', 'amber', 'glass')])
add('burrower', [('Warren Burrower', 'cowhide', 'horn', 'horn'), ('Redstone Burrower', 'red-scale', 'cowhide', 'horn')])
add('kobold-spear', [('Ruin Kobold Sentry', 'cowhide', 'boar-brown', 'bog-iron')]); add('kobold-axe', [('Ruin Kobold Guard', 'cowhide', 'boar-brown', 'bog-iron')])
add('kobold-mace', [('Ruin Kobold Trooper', 'cowhide', 'boar-brown', 'bog-iron')]); add('kobold-blade', [('Ruin Kobold Vanguard', 'cowhide', 'boar-brown', 'bog-iron'), ('Ruin Kobold Sentinel', 'cowhide', 'bog-iron', 'bog-iron')])
add('cow', [('Rocky Cow', 'cowhide', 'horn', 'horn'), ('Trembling Ox', 'boar-brown', 'cowhide', 'horn')]); add('bull', [('Crag Bull', 'boar-brown', 'wolf-grey', 'horn')])
add('goat', [('Mesa Goat', 'wolf-grey', 'horn', 'horn')]); add('worm', [('Jagged Worm', 'stone', 'wolf-grey')]); add('serpent', [('Lapis Winder', 'lapis', 'silver', 'horn')])
add('taurus-hammer', [('Lesser Taurus Striker', 'cowhide', 'linen', 'bog-iron'), ('Taurus Ironguard', 'boar-brown', 'bog-iron', 'bog-iron'), ('Vein Tender', 'wolf-grey', 'linen', 'stone')])
add('taurus-rings', [('Taurus Ringhurler', 'boar-brown', 'cowhide', 'bog-iron')])
add('bat', [('Fog Bat', 'boar-brown', 'wolf-grey')]); add('moth', [('Mist Moth', 'horn', 'silk', 'wolf-grey')])
add('spider', [('Glassweb Spider', 'silk', 'wolf-grey', 'lapis'), ('Brood Spider', 'wolf-grey', 'boar-brown', 'red-scale')])
add('sapling', [('Walking Sapling', 'oak', 'leaf')]); add('treant', [('Ironbark Treant', 'ironbark', 'fern', 'amber')]); add('warden', [('Hollow Warden', 'ironbark', 'boar-brown')])
add('elf-cloaked', [('Forest Elf Scout', 'horn', 'fern', 'bog-iron'), ('Dark Elf Skirmisher', 'wolf-grey', 'lapis', 'bog-iron')])
add('elf-lancer', [('Forest Elf Lancer', 'horn', 'fern', 'steel')]); add('elf-sentinel', [('Dark Elf Sentinel', 'wolf-grey', 'lapis', 'steel')])

# ---- shared codex files: apothecary, larder, furnishings, library ------------------------------------------------------------
add('bottle', [('Herbal Draught', 'leaf', 'cowhide', 'glass'), ('Steeped Draught', 'amber', 'cowhide', 'glass'), ('Strong Draught', 'fern', 'cowhide', 'glass'),
               ('Antidote', 'oak', 'cowhide', 'glass'), ('Quickening Tonic', 'boar-brown', 'cowhide', 'glass'), ('Nerve Draught', 'amber', 'cowhide', 'glass'),
               ('Sleeping Draught', 'lapis', 'cowhide', 'glass'), ('Venom Phial', 'leaf', 'bone', 'glass'), ("Queen's Venom", 'amber', 'bone', 'glass'), ('Vinegar', 'amber', 'cowhide', 'glass')])
add('flask', [('Amber Cordial', 'amber', 'cowhide', 'glass'), ('Ovule Cordial', 'bloom', 'cowhide', 'glass'), ('Fire Flask', 'red-scale', 'oak', 'glass'), ('Cooking Oil', 'amber', 'oak', 'glass')])
add('jar', [('Healing Salve', 'clay', 'linen', 'cowhide')])
add('bandage', [('Linen Bandage', 'linen', 'horn'), ('Bone-Knit Poultice', 'linen', 'fern')])
add('pouch', [('The Field Kit', 'cowhide', 'oak'), ('Field Medkit', 'linen', 'cowhide'), ('Flour', 'linen', 'cowhide'), ('Salt', 'silk', 'cowhide'), ('Sugar', 'linen', 'cowhide'),
              ('Rice', 'linen', 'oak'), ('Dried Red Beans', 'cowhide', 'oak'), ('Coffee Beans', 'boar-brown', 'oak'), ('Tea Leaf', 'fern', 'oak'), ('Leaven', 'linen', 'cowhide'), ('Black Pepper', 'ironbark', 'cowhide')])
add('pot', [('Smoke Pot', 'clay', 'wolf-grey')]); add('net', [('Weighted Net', 'linen', 'stone')])
add('loaf', [('Black Bread', 'ironbark', 'boar-brown')]); add('bowl', [('Barley Porridge', 'clay', 'horn', 'ash'), ('Plain Stew', 'clay', 'stew', 'cowhide'), ('Tea over Rice', 'clay', 'leaf', 'silk'),
              ('Rice Cake Soup', 'clay', 'horn', 'silk'), ('Red Bean Rice', 'clay', 'red-scale', 'horn'), ('Egg Fried Rice', 'clay', 'amber', 'ash')])
add('egg', [('Boiled Eggs', 'horn'), ('Eggs', 'ash')]); add('skewer', [('Fish on a Stick', 'oak', 'silver', 'cowhide'), ('Three-Colour Dumplings', 'ash', 'silk', 'bloom')])
add('toast', [('Butter and Sugar Toast', 'ash', 'amber', 'silk')]); add('riceball', [('Rice Balls', 'silk', 'ironbark')]); add('bun', [('Sweet Bean Buns', 'ash', 'red-scale')])
add('cake', [('Midwinter Cream Cake', 'ash', 'silk', 'silk')])
add('mug', [('Warm Milk', 'horn', 'silk', 'bog-iron'), ('Green Tea', 'horn', 'leaf', 'bog-iron'), ('Strong Black Tea', 'horn', 'stew', 'bog-iron'), ('Coffee', 'horn', 'ironbark', 'bog-iron'),
             ('Milk Coffee', 'horn', 'oak', 'bog-iron'), ('Chilled Barley Tea', 'horn', 'boar-brown', 'bog-iron'), ('Small Beer', 'oak', 'amber', 'bog-iron'), ('Barley Ale', 'oak', 'amber', 'bog-iron'),
             ('Table Wine', 'oak', 'red-scale', 'bog-iron')])
add('jug', [('Pressed Fruit Juice', 'clay', 'oak', 'cowhide'), ('Rough Cider', 'clay', 'oak', 'cowhide'), ('Milk', 'clay', 'oak', 'cowhide'), ('Cream', 'clay', 'oak', 'cowhide')])
add('slab', [('Butter', 'amber', None, 'horn')]); add('grain', [('Barley', 'amber', 'ash')]); add('sprig', [('Hops', 'leaf', 'fern')])
add('bed', [('Plank Bed', 'oak', 'linen', 'horn'), ('Box Bed', 'ash', 'fern', 'linen'), ('Quilt and Bolster', 'ash', 'lapis', 'linen')])
add('mattress', [('Straw Tick', 'linen', 'ash')]); add('table', [('Trestle Table', 'ash', 'oak'), ('Joined Table', 'oak', 'ironbark')])
add('stool', [('Three-Legged Stools', 'ash', 'oak')]); add('chair-back', [('Ladder-Back Chairs', 'oak', 'ash')])
add('lamp', [('Tallow Lamp', 'bog-iron', 'amber')]); add('lantern', [('Horn Lantern', 'bog-iron', 'horn', 'amber')])
add('rug', [('Rag Rug', 'linen', 'red-scale'), ('Hide Rug', 'cowhide', 'boar-brown')])
add('wall-shelf', [('Wall Shelf', 'ash', 'oak'), ('Mantel Shelf', 'oak', 'bronze')]); add('shelf', [('Standing Bookcase', 'oak', 'cowhide')])
add('brazier', [('Iron Brazier', 'bog-iron', 'red-scale')]); add('stove', [('Box Stove', 'bog-iron', 'amber')])
add('tub', [('Washtub', 'ash', 'glass', 'bog-iron'), ('Soaking Tub', 'oak', 'glass', 'bronze')])
add('curtain', [('Sacking Curtains', 'linen', 'oak')]); add('chest', [('Plank Chest', 'ash', 'bog-iron'), ('Iron-Bound Chest', 'oak', 'bog-iron')])
add('book', [('Hoops and Hinges', 'bog-iron', 'linen', 'stone'), ('Straight Seams', 'lapis', 'linen', 'bronze'), ("The Joiner's Rule", 'oak', 'linen', 'bronze'),
             ('The Common Pot', 'clay', 'linen', 'bronze'), ('Small Beer and Better', 'amber', 'linen', 'bronze'), ('On Keeping House', 'fern', 'linen', 'bronze')])

# Floors 4 to 10 and the whimsy things: one module per workstream, recipes_*.py, each calling add(...) and sharing r.
import os
for _f in sorted(f for f in os.listdir(os.path.dirname(os.path.abspath(__file__))) if f.startswith('recipes_') and f.endswith('.py')):
    _cur[0] = _f
    exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), _f)).read())

ORPHANS = {}  # the codex now describes the two things that used to be orphans
ORPHAN_NOTE = '// Things the codex does not describe yet; these are drawn from the world pack recipe.'
SLOTS = {}  # shape -> number of slots, read from the shape file's comment
def slots_of(shape):
    t = (REPO / 'content' / 'icons' / 'shapes' / f'{shape}.svg').read_text()
    return sorted(set(re.findall(r'class="l?([abc])[ "-]', t)))

def line(name, rec):
    shape, *mats = rec; sl = slots_of(shape); mats = [m for m in mats if m]
    if len(mats) == len(sl): chosen = dict(zip(sl, mats))
    else:
        by_letter = dict(zip('abc', mats)); chosen = {k: by_letter[k] for k in sl if k in by_letter}
        assert len(chosen) == len(sl), (name, shape, 'slots', sl, 'materials', mats)
    return f'icon "{name}" shape="{shape}" ' + ' '.join(f'{k}="{chosen[k]}"' for k in sl)

FILES = [(f'floors/{f}/codex.kdl', ORPHANS.get(f, [])) for f in range(1, 11)] + [(f'floors/{f}/whimsy-codex.kdl', []) for f in range(1, 11)] + [
    ('apothecary/codex.kdl', []), ('larder/codex.kdl', []), ('garden/codex.kdl', []), ('rules/codex/furnishings.kdl', []), ('rules/codex/library.kdl', [])]

def main(write):
    missing = []; used = set(); out = {}
    for rel, orphans in FILES:
        p = REPO / 'content' / rel; text = p.read_text(); new = []
        lines = [l for l in text.split('\n') if not l.startswith('icon "') and l != ORPHAN_NOTE]
        while lines and lines[-1] == '': lines.pop()
        lines.append(''); i = 0
        while i < len(lines):
            ln = lines[i]; new.append(ln)
            m = re.match(r'^(item|creature) "([^"]+)"', ln)
            if m and not ln.startswith('icon'):
                name = m.group(2)
                if name not in r: missing.append((rel, name))
                else:
                    used.add(name)
                    if m.group(1) == 'creature':   # block: copy through the closing brace
                        i += 1
                        while not lines[i].startswith('}'): new.append(lines[i]); i += 1
                        new.append(lines[i])
                    new.append(line(name, r[name]))
            i += 1
        orphans = [n for n in orphans if n in r]
        if orphans:
            new += ['', ORPHAN_NOTE] + [line(n, r[n]) for n in orphans]; used.update(orphans)
        out[rel] = '\n'.join(new).rstrip('\n') + '\n'
    unknown = sorted(set(r) - used)
    print('missing:', len(missing)); print('unused:', unknown)
    if '--missing' in sys.argv: print('\n'.join(n for _, n in missing))
    if write and (not missing or '--partial' in sys.argv):
        for rel, t in out.items(): (REPO / 'content' / rel).write_text(t)
def export(path, module=None):
    """Recipes grouped by the codex file they are written in, for sheet.py --recipes."""
    import json
    groups = {}
    for rel, orphans in FILES:
        text = (REPO / 'content' / rel).read_text()
        names = re.findall(r'^(?:item|creature) "([^"]+)"', text, re.M)
        rows = []
        for n in names + orphans:
            if n not in r or (module and SRC[n] != module): continue
            shape, *mats = r[n]; sl = slots_of(shape); mats = [m for m in mats if m]
            ch = dict(zip(sl, mats)) if len(mats) == len(sl) else {k: v for k, v in zip('abc', mats) if k in sl}
            rows.append([n, shape, ch])
        groups[rel] = rows
    json.dump(groups, open(path, 'w'))

def check():
    """Every recipe names a shape that exists, a material that exists for each of its slots, and no more."""
    pal = set(re.findall(r'^material "([^"]+)"', (REPO / 'content/icons/palette.kdl').read_text(), re.M)); bad = 0
    for name, (shape, *mats) in r.items():
        f = REPO / 'content/icons/shapes' / f'{shape}.svg'
        if not f.exists(): print('NO SHAPE', name, shape); bad += 1; continue
        try: line(name, r[name])
        except AssertionError as e: print('SLOTS', e); bad += 1; continue
        for m in mats:
            if m and m not in pal: print('NO MATERIAL', name, m); bad += 1
    print('checked', len(r), 'recipes,', bad, 'bad')

if __name__ == '__main__':
    if '--check' in sys.argv: check(); sys.exit()
    if '--json' in sys.argv: export(sys.argv[sys.argv.index('--json') + 1], sys.argv[sys.argv.index('--module') + 1] if '--module' in sys.argv else None)
    else: main('--write' in sys.argv)
