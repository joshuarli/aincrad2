_S = 'smooth'
KINDS.update({
    'crab': {'a': _S, 'b': _S, 'c': _S}, 'turtle': {'a': _S, 'b': _S, 'c': _S}, 'beetle': {'a': _S, 'b': _S, 'c': _S},
    'centipede': {'a': _S, 'b': _S, 'c': _S}, 'lizard': {'a': 'scale', 'b': _S}, 'gecko': {'a': 'scale', 'b': _S}, 'scorpion': {'a': _S, 'b': _S, 'c': _S},
    'tick': {'a': _S, 'b': _S, 'c': _S}, 'leech': {'a': _S, 'b': _S, 'c': _S},
})
KINDS.update({
    'jackal': {'a': ('fur', {'flow': 'head', 'prims': [(10.5,11.0,3.4,3.6,2.4),(5.4,10.6,3.2,1.2,1.3),(11.0,15.5,3.0,3.0,2.0),(16.0,14.0,4.0,6.0,3.0)]}), 'b': 'fur', 'c': _S},
    'heron': {'a': 'cloth', 'b': 'bone', 'c': _S}, 'bird-head': {'a': 'cloth', 'b': 'leather', 'c': 'bone'}, 'kite-head': {'a': 'cloth', 'b': 'cloth', 'c': 'bone'},
})
_M = 'metal'
KINDS.update({
    'fishman-hook': {'a': 'scale', 'b': 'leather', 'c': _M}, 'fishman-net': {'a': 'scale', 'b': 'cloth', 'c': 'bone'}, 'fishman-spear': {'a': 'scale', 'b': 'leather', 'c': _M},
    'fishman-captain': {'a': 'scale', 'b': 'cloth', 'c': 'bone'},
    'skeleton': {'a': 'bone', 'b': 'leather', 'c': _M}, 'grave-soldier': {'a': 'bone', 'b': 'cloth', 'c': _M},
    'reaver': {'a': _S, 'b': 'cloth', 'c': _M}, 'reaver-champion': {'a': _S, 'b': 'cloth', 'c': _M},
    'gargoyle': {'a': 'stone', 'b': 'stone', 'c': 'bone'}, 'stone-page': {'a': 'stone', 'b': 'stone', 'c': 'stone'}, 'mason': {'a': 'stone', 'b': 'cloth', 'c': _M},
    'golem': {'a': 'stone', 'b': 'cloth', 'c': _M}, 'golem-chisel': {'a': 'stone', 'b': 'cloth', 'c': _M}, 'golem-pick': {'a': 'stone', 'b': 'cloth', 'c': _M}, 'golem-maul': {'a': 'stone', 'b': 'cloth', 'c': _M},
    'lintel-keeper': {'a': 'stone', 'b': 'wood'},
})
