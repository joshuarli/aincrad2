# Exhaustive small-state profile for bodies of four parts (R5): the generator.
#
# Usage: jaq -n -c -f exhaustive.jq --arg shard SHARD --argjson base "$(cat base.json)"
#   shard `parents`      every parent array over {none, 0..3} minus self: 625 bodies, no steps.
#                        Forests are admitted, anything with a cycle is refused as cyclic.
#   shard `loss-plain`   every forest x every vital-tag subset x every ordered pair of
#                        `destroy` inputs on actor 1 (3 actors; 0 and 2 are bystanders).
#   shard `loss-grouped` the same with every vital part in one survival group.
# Bounds: 4 parts, 125 forests, 16 vital subsets, 4 parts to destroy, depth 2.

def parent_arrays:
  [range(-1; 4)] as $v
  | [ $v[] as $a | $v[] as $b | $v[] as $c | $v[] as $d | [$a, $b, $c, $d] ]
  | map(select(.[0] != 0 and .[1] != 1 and .[2] != 2 and .[3] != 3));

# a parent array is a forest when every walk up ends within 4 steps
def forest:
  . as $p
  | all(range(0; 4); . as $i | reduce range(0; 4) as $_ ($i; if . < 0 then . else $p[.] end) < 0);

def part($parent; $vital; $group):
  { capacities: [], integrity: 500, parent: $parent, severable: true, slots: [],
    survival: (if $vital and $group then 13 else -1 end),
    tags: (if $vital then [1] else [] end), tissues: [0], vital_share: 100, weight: 0 };

def body($parents; $mask; $group):
  [ range(0; 4) as $i | part($parents[$i]; (($mask / pow(2; $i) | floor) % 2 == 1); $group) ];

def with_body($b): $base | .body.parts = $b | .prosthetics = [];

def case($id; $params; $steps):
  { id: $id, profile: "reference-v1", domain: "battle", params: $params, steps: $steps };

def destroy($p): { input: { destroy: { actor: 1, part: $p } }, random: [] };

parent_arrays as $all
| if $shard == "parents" then
    $all | to_entries[]
    | case("par-\(.key)"; with_body(body(.value; 0; false)); [])
  else
    ($shard == "loss-grouped") as $group
    | ($all | map(select(forest))) | to_entries[] as $f
    | range(0; 16) as $mask
    | range(0; 4) as $a | range(0; 4) as $b
    | case("\(if $group then "g" else "p" end)-\($f.key)-\($mask)-\($a)\($b)";
           with_body(body($f.value; $mask; $group));
           [destroy($a), destroy($b)])
  end
