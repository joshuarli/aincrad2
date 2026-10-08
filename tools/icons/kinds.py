"""What each slot of each shape is made of. The engraving pass cuts strokes to suit: see autoeng.py.
Shapes missing here, or marked manual, carry their own engraving (wolf_head.py)."""
M, W_, L_, C_, F_ = 'metal', 'wood', 'leather', 'cloth', 'fur'
KINDS = {
    # weapons
    'sword': {'a': M, 'b': L_, 'c': M}, 'greatsword': {'a': M, 'b': L_, 'c': M}, 'sabre': {'a': M, 'b': L_, 'c': M}, 'rapier': {'a': M, 'b': L_, 'c': M},
    'knife': {'a': M, 'b': L_, 'c': M}, 'spear': {'a': M, 'b': W_, 'c': M}, 'mace': {'a': M, 'b': W_, 'c': M}, 'hammer': {'a': M, 'b': W_, 'c': M},
    'hatchet': {'a': M, 'b': W_, 'c': M}, 'greataxe': {'a': M, 'b': W_, 'c': M}, 'halberd': {'a': M, 'b': W_, 'c': M}, 'pick': {'a': M, 'b': W_, 'c': M},
    'staff': {'a': W_, 'b': M}, 'rod': {'a': W_, 'b': L_, 'c': M},
    # worn
    'vest': {'a': L_, 'b': L_}, 'cloak': {'a': C_, 'b': L_, 'c': M}, 'coat': {'a': C_, 'b': C_}, 'cap': {'a': L_, 'b': M}, 'hood': {'a': C_, 'b': C_},
    'bracers': {'a': L_, 'b': L_}, 'gauntlet': {'a': L_, 'b': M}, 'greaves': {'a': M, 'b': L_}, 'leggings': {'a': C_, 'b': L_},
    'hook-hand': {'a': L_, 'b': M}, 'arm-brace': {'a': M, 'b': M}, 'peg-leg': {'a': W_, 'b': F_, 'c': M},
    # waters
    'fish-slim': {'a': 'scale', 'b': 'smooth', 'c': 'smooth'}, 'fish-deep': {'a': 'scale', 'b': 'smooth', 'c': 'smooth'}, 'fish-long': {'a': 'scale', 'b': 'smooth', 'c': 'smooth'},
    'eel': {'a': 'scale', 'b': 'smooth', 'c': 'smooth'}, 'fish-bottom': {'a': 'smooth', 'b': 'smooth', 'c': 'smooth'}, 'crayfish': {'a': M, 'b': M, 'c': M},
    # larder
    'joint': {'a': 'food', 'b': 'bone', 'c': 'smooth'}, 'slab': {'a': 'food', 'c': 'smooth'}, 'ribs': {'a': 'food', 'b': 'bone'},
    'hare': {'a': (F_, {'flow': 'head'}), 'b': F_}, 'sprig': {'a': 'plant', 'b': W_}, 'leaf': {'a': 'plant', 'b': W_}, 'leek': {'a': 'plant', 'b': 'plant'},
    'mushroom': {'a': 'food', 'b': 'food'}, 'berries': {'a': 'plant', 'b': 'plant'}, 'apple': {'a': 'plant', 'b': W_}, 'nut': {'a': 'smooth', 'b': 'plant'},
    'grain': {'a': 'plant', 'b': 'plant'}, 'flower': {'a': 'plant', 'b': 'plant', 'c': 'plant'}, 'honeycomb': {'a': 'food', 'b': 'food'}, 'grub': {'a': 'food', 'b': 'smooth'},
    # table
    'plate': {'a': 'smooth', 'b': 'food', 'c': 'plant'}, 'skewer': {'a': W_, 'b': 'food', 'c': 'food'}, 'pie': {'a': 'food', 'b': 'food', 'c': M}, 'cake': {'a': 'food', 'b': 'food', 'c': 'food'},
    'toast': {'a': 'food', 'b': 'food', 'c': 'food'}, 'mug': {'a': W_, 'b': 'food', 'c': M}, 'jug': {'a': 'smooth', 'b': W_, 'c': 'smooth'}, 'bottle': {'a': 'glass', 'b': W_, 'c': 'glass'},
    'flask': {'a': 'glass', 'b': W_, 'c': 'glass'}, 'bowl': {'a': W_, 'b': 'food', 'c': 'food'},
    # kit
    'jar': {'a': 'smooth', 'b': C_, 'c': C_}, 'pot': {'a': 'smooth', 'b': 'smooth'}, 'bandage': {'a': C_, 'b': C_}, 'net': {'a': 'smooth', 'c': M},
    'torch': {'a': W_, 'b': 'smooth', 'c': 'smooth'}, 'lantern': {'a': M, 'b': 'smooth', 'c': 'smooth'}, 'cresset': {'a': M, 'b': 'smooth'},
    # household and paper
    'curtain': {'a': C_, 'b': M}, 'chair': {'a': L_, 'b': W_}, 'shelf': {'a': W_, 'b': 'smooth'}, 'bench': {'a': W_, 'b': W_}, 'bed': {'a': W_, 'b': C_, 'c': C_},
    'rug': {'a': F_, 'b': L_}, 'book': {'a': L_, 'b': 'smooth', 'c': M}, 'scroll': {'a': 'smooth', 'b': W_}, 'sheet': {'a': 'smooth', 'b': 'smooth'}, 'pebble': {'a': 'stone', 'b': 'plant'},
    # materials
    'hide': {'a': L_}, 'pelt': {'a': F_},
    # shared fare and furnishings
    'loaf': {'a': 'food', 'b': 'food'}, 'egg': {'a': 'smooth'}, 'bun': {'a': 'food', 'b': 'food'}, 'riceball': {'a': 'food', 'b': 'food'},
    'table': {'a': W_, 'b': W_}, 'stool': {'a': W_, 'b': W_}, 'chair-back': {'a': W_, 'b': 'plant'}, 'tub': {'a': W_, 'b': 'glass', 'c': M}, 'chest': {'a': W_, 'b': M},
    'stove': {'a': M, 'b': 'smooth'}, 'brazier': {'a': M, 'b': 'smooth'}, 'lamp': {'a': M, 'b': 'smooth'}, 'wall-shelf': {'a': W_, 'b': 'smooth'}, 'mattress': {'a': C_, 'b': 'plant'},
    # materials and keys
    'fang': {'a': 'bone', 'b': 'bone'}, 'horn': {'a': 'bone', 'b': 'bone'}, 'spike': {'a': 'bone', 'b': 'smooth'}, 'pin': {'a': M, 'b': M}, 'armour-plate': {'a': M, 'b': 'smooth'}, 'wing': {'a': 'glass', 'b': 'smooth'},
    'ring': {'a': M}, 'lump': {'a': 'stone', 'b': 'smooth'}, 'bead': {'a': 'glass'}, 'charm': {'a': 'glass', 'b': C_}, 'bulb': {'a': 'plant', 'b': 'plant'}, 'stalk': {'a': W_, 'b': 'smooth'},
    'branch': {'a': W_, 'b': 'smooth'}, 'boards': {'a': W_, 'b': W_}, 'bolt': {'a': C_, 'b': C_}, 'hank': {'a': C_, 'b': C_}, 'spool': {'a': C_, 'b': W_}, 'scale': {'a': 'scale', 'b': 'smooth'},
    'pouch': {'a': L_, 'b': C_}, 'seal': {'a': 'bone', 'b': W_}, 'weaver-comb': {'a': W_},
    # creatures
    'boar': {'a': ('fur', {'flow': 'head', 'prims': [(11.0,11.0,3.4,3.6,2.4),(5.8,11.1,3.4,1.4,1.5),(9.6,15.0,3.0,2.6,2.0),(16.5,13.5,4.6,6.2,3.2),(12.7,5.9,1.2,2.2,1.0),(3.0,11.9,0.8,1.1,0.8)]}), 'b': 'smooth', 'c': 'bone'},
    'bull': {'a': ('fur', {'flow': 'head', 'prims': [(11.0,11.5,3.6,3.8,2.6),(5.0,12.8,3.0,2.2,1.6),(9.5,16.0,3.0,2.5,2.0),(16.5,14.0,4.6,6.0,3.2)]}), 'b': 'smooth', 'c': 'bone'},
    'cow': {'a': ('fur', {'flow': 'head', 'prims': [(11.0,11.6,3.6,3.8,2.5),(5.0,13.0,3.2,2.2,1.5),(9.5,16.0,3.0,2.5,1.9),(16.5,14.0,4.6,6.0,3.0)]}), 'b': 'smooth', 'c': 'bone'},
    'goat': {'a': ('fur', {'flow': 'head', 'prims': [(10.5,11.0,3.2,3.5,2.3),(5.0,12.0,3.0,1.6,1.4),(9.5,15.5,2.8,2.4,1.8),(16.5,13.5,4.4,5.8,3.0)]}), 'b': F_, 'c': 'bone'},
    'burrower': {'a': L_, 'b': 'smooth', 'c': 'bone'},
    'wasp': {'a': M, 'b': 'smooth', 'c': 'glass'}, 'bat': {'a': F_, 'b': 'smooth'}, 'moth': {'a': F_, 'b': 'smooth', 'c': 'smooth'}, 'spider': {'a': M, 'b': M, 'c': 'smooth'},
    'worm': {'a': 'scale', 'b': M}, 'serpent': {'a': 'scale', 'b': 'smooth', 'c': 'smooth'},
    'nepent': {'a': W_, 'b': 'plant', 'c': 'plant'}, 'nepent-bloom': {'a': W_, 'b': 'plant', 'c': 'plant'}, 'sapling': {'a': W_, 'b': 'plant'}, 'treant': {'a': W_, 'b': 'plant', 'c': 'smooth'}, 'warden': {'a': W_, 'b': W_},
    'kobold-spear': {'a': F_, 'b': L_, 'c': M}, 'kobold-axe': {'a': F_, 'b': L_, 'c': M}, 'kobold-mace': {'a': F_, 'b': L_, 'c': M}, 'kobold-blade': {'a': F_, 'b': L_, 'c': M},
    'taurus-hammer': {'a': F_, 'b': C_, 'c': M}, 'taurus-rings': {'a': F_, 'b': L_, 'c': M},
    'elf-cloaked': {'a': 'smooth', 'b': C_, 'c': M}, 'elf-lancer': {'a': 'smooth', 'b': C_, 'c': M}, 'elf-sentinel': {'a': 'smooth', 'b': C_, 'c': M},
}

# Shapes of floors 4 to 10 register their kinds in kinds_<stream>.py, each of which updates KINDS.
import os as _os
for _f in sorted(f for f in _os.listdir(_os.path.dirname(_os.path.abspath(__file__))) if f.startswith('kinds_') and f.endswith('.py')):
    exec(open(_os.path.join(_os.path.dirname(_os.path.abspath(__file__)), _f)).read())
