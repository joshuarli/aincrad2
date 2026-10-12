#!/bin/sh
# Generates the battle case files from base.json. Each case: id, a jaq filter over the
# base params, and the steps. Every line is a case in the format `a2-verification conform`
# reads. Run from this directory (needs jaq); writes ../anatomy.trace.jsonl and ../anatomy.transition.jsonl.
set -eu
mk() { ./mkcase.sh "$@"; }
adv() { printf '{"input":{"advance":{"to":%s}},"random":[]}' "$1"; }
steps() { printf '['; sep=''; for s in "$@"; do printf '%s%s' "$sep" "$s"; sep=','; done; printf ']'; }
destroy() { printf '{"input":{"destroy":{"actor":%s,"part":%s}},"random":[]}' "$1" "$2"; }
mdeath() { printf '{"input":{"medical-death":{"actor":%s}},"random":[]}' "$1"; }
sc() { printf '{"actor":%s,"tick":%s,"effect":%s}' "$1" "$2" "$3"; }
sever() { printf '{"sever":{"tag":%s}}' "$1"; }
wound() { printf '{"wound":{"tag":%s,"wound":%s}}' "$1" "$2"; }
strike() { printf '{"strike":{"channel":%s,"power":%s}}' "$1" "$2"; }

# Bodies. Every part lists the same keys.
P='{"capacities":[],"integrity":500,"parent":-1,"severable":true,"slots":[],"survival":-1,"tags":[],"tissues":[0],"vital_share":100,"weight":0}'
part() { # parent tags survival weight severable slots caps tissues integrity
  jaq -c -n --argjson p "$P" --argjson parent "$1" --argjson tags "$2" --argjson sur "$3" --argjson w "$4" \
    --argjson sev "$5" --argjson slots "$6" --argjson caps "$7" --argjson ti "$8" --argjson ig "$9" \
    '$p | .parent=$parent | .tags=$tags | .survival=$sur | .weight=$w | .severable=$sev | .slots=$slots | .capacities=$caps | .tissues=$ti | .integrity=$ig'
}
body() { printf '['; sep=''; for p in "$@"; do printf '%s%s' "$sep" "$p"; sep=','; done; printf ']'; }
withbody() { printf '.body.parts=%s' "$1"; }

# two heads in one survival group, both vital; torso carries neither
TWOHEADS=$(body "$(part -1 '[4]' -1 0 false '[2]' '[]' '[0]' 1000)" \
  "$(part 0 '[1,2]' 13 0 true '[]' '[]' '[0]' 500)" "$(part 0 '[1,2]' 13 0 true '[]' '[]' '[0]' 500)")
# the ordinary chain: torso <- neck <- head, with an arm
CHAIN=$(jaq -c '.body.parts' base.json)
# a chain whose child index precedes its parent index: 0 root, 1 child of 3, 2 child of 0, 3 child of 2
SHUFFLE=$(body "$(part -1 '[4]' -1 0 false '[2]' '[]' '[0]' 1000)" "$(part 3 '[2]' -1 0 true '[]' '[]' '[0]' 300)" \
  "$(part 0 '[3]' -1 0 true '[]' '[]' '[0]' 300)" "$(part 2 '[5]' -1 0 true '[]' '[]' '[0]' 300)")
# two arms with grip, a belt on the torso, head vital
HANDS=$(body "$(part -1 '[4]' -1 0 false '[2]' '[]' '[0]' 1000)" "$(part 0 '[1,2]' -1 0 true '[]' '[]' '[0]' 500)" \
  "$(part 0 '[5,11]' -1 5 true '[0]' '[[0,1000]]' '[0,6]' 500)" "$(part 0 '[5,12]' -1 0 true '[1]' '[[0,1000]]' '[0,6]' 500)")
# eyes: head with two eyes that give vision
EYES=$(body "$(part -1 '[4]' -1 0 false '[2]' '[]' '[0]' 1000)" "$(part 0 '[1,2]' -1 0 true '[]' '[]' '[0]' 500)" \
  "$(part 1 '[8]' -1 0 true '[]' '[[1,500]]' '[0]' 100)" "$(part 1 '[8]' -1 0 true '[]' '[[1,500]]' '[0]' 100)")
# a vine and a flesh limb on one body
VINE=$(body "$(part -1 '[4]' -1 0 false '[2]' '[]' '[0]' 1000)" "$(part 0 '[5,7]' -1 0 true '[]' '[]' '[7]' 500)" \
  "$(part 0 '[5]' -1 0 true '[]' '[]' '[0,6]' 500)")

T=../anatomy.trace.jsonl; X=../anatomy.transition.jsonl
: > $T; : > $X
both() { mk "$@" >> $T; }
one() { mk "$@" >> $X; }

# --- survival (A20): a nonvital neck above a vital head
both a20-neck-over-head '.script=[{"actor":1,"tick":5,"effect":{"sever":{"tag":3}}}]' "$(steps "$(adv 4)" "$(adv 7)")"
both a20-redundant-heads "$(withbody "$TWOHEADS") | .prosthetics=[] | .script=[{\"actor\":1,\"tick\":5,\"effect\":{\"sever\":{\"tag\":2}}},{\"actor\":1,\"tick\":9,\"effect\":{\"sever\":{\"tag\":2}}}]" "$(steps "$(adv 6)" "$(adv 8)" "$(adv 12)")"
both a20-grouped-vital-observed "$(withbody "$TWOHEADS") | .prosthetics=[] | .script=[{\"actor\":1,\"tick\":3,\"effect\":{\"sever\":{\"tag\":1}}}]" "$(steps "$(adv 5)" "$(adv 9)")"
both a20-no-vital-tag '.vital_tag=-1 | .script=[{"actor":1,"tick":3,"effect":{"sever":{"tag":2}}}]' "$(steps "$(adv 5)" "$(adv 12)")"
both subtree-order-shuffled "$(withbody "$SHUFFLE") | .vital_tag=-1" "$(steps "$(destroy 1 2)" "$(adv 3)")"
both destroy-twice "$(withbody "$HANDS")" "$(steps "$(destroy 1 2)" "$(destroy 1 2)" "$(destroy 1 9)" "$(destroy 7 0)" "$(adv 3)")"
both medical-death-and-bystander '.script=[]' "$(steps "$(mdeath 1)" "$(mdeath 1)" "$(mdeath 9)" "$(adv 15)")"
both destroy-head "$(withbody "$CHAIN")" "$(steps "$(destroy 1 2)")"

# --- wounds (A22): bone injury on a vine, flesh injury on a made part
both a22-bone-on-vine "$(withbody "$VINE") | .script=[$(sc 1 3 "$(wound 5 1)"),$(sc 1 6 "$(wound 7 1)"),$(sc 1 9 "$(wound 6 1)")]" "$(steps "$(adv 4)" "$(adv 7)" "$(adv 10)")"
both a22-flesh-on-made-part '.actors[1].injuries=[{"condition":3,"damage":0,"detached":false,"id":0,"part":3,"permanent":false,"prosthetic":0,"severity":3,"treated":true,"wound":-1}] | .actors[1].next_injury=1 | .script=[{"actor":1,"tick":3,"effect":{"wound":{"tag":5,"wound":0}}},{"actor":1,"tick":6,"effect":{"strike":{"channel":0,"power":100}}}] | .body.parts[3].weight=5' "$(steps "$(adv 2)" "$(adv 4)" "$(adv 7)")"
# --- strikes through the ladder: a hit, a crippling hit, a severing hit
both strike-ladder '.body.parts[3].weight=5 | .script=[{"actor":1,"tick":2,"effect":{"strike":{"channel":0,"power":150}}},{"actor":1,"tick":4,"effect":{"strike":{"channel":0,"power":300}}},{"actor":1,"tick":6,"effect":{"strike":{"channel":0,"power":600}}}]' "$(steps "$(adv 3)" "$(adv 5)" "$(adv 7)")"
both strike-blunt-fracture '.body.parts[3].weight=5 | .script=[{"actor":1,"tick":2,"effect":{"strike":{"channel":1,"power":350}}}]' "$(steps "$(adv 3)" "$(adv 12)")"
both strike-vitality-death '.vitality=100 | .body.parts[0].weight=5 | .script=[{"actor":1,"tick":2,"effect":{"strike":{"channel":0,"power":600}}}]' "$(steps "$(adv 3)")"
both strike-downed-species '.vitality=100 | .species.downed=true | .body.parts[0].weight=5 | .script=[{"actor":1,"tick":2,"effect":{"strike":{"channel":0,"power":600}}}]' "$(steps "$(adv 3)" "$(adv 30)")"
both strike-made-part '.actors[1].injuries=[{"condition":3,"damage":0,"detached":false,"id":0,"part":3,"permanent":false,"prosthetic":0,"severity":3,"treated":true,"wound":-1}] | .actors[1].next_injury=1 | .body.parts[3].weight=5 | .script=[{"actor":1,"tick":2,"effect":{"strike":{"channel":1,"power":300}}},{"actor":1,"tick":4,"effect":{"strike":{"channel":1,"power":700}}}]' "$(steps "$(adv 3)" "$(adv 5)")"
# --- bleeding (A27): a wound bleeds, treatment closes it, a severed part with an old wound does not bleed
both bleed-and-treat '.script=[{"actor":1,"tick":3,"effect":{"wound":{"tag":5,"wound":0}}},{"actor":1,"tick":22,"effect":{"treat":{"class":9}}}]' "$(steps "$(adv 12)" "$(adv 25)" "$(adv 45)")"
both a27-severed-part-old-wound '.script=[{"actor":1,"tick":3,"effect":{"wound":{"tag":5,"wound":0}}},{"actor":1,"tick":15,"effect":{"sever":{"tag":5}}}]' "$(steps "$(adv 12)" "$(adv 16)" "$(adv 45)")"
both stump-bleeds-until-bound '.body.stump_bleed=7 | .body.stump_treat=9 | .script=[{"actor":1,"tick":3,"effect":{"sever":{"tag":5}}},{"actor":1,"tick":35,"effect":{"treat":{"class":9}}}]' "$(steps "$(adv 12)" "$(adv 32)" "$(adv 50)")"
both bleeding-vs-fracture-care '.script=[{"actor":1,"tick":2,"effect":{"wound":{"tag":5,"wound":2}}},{"actor":1,"tick":13,"effect":{"treat":{"class":9}}},{"actor":1,"tick":24,"effect":{"treat":{"class":10}}}]' "$(steps "$(adv 12)" "$(adv 23)" "$(adv 34)")"
both bleed-out '.blood=12 | .script=[{"actor":1,"tick":2,"effect":{"wound":{"tag":5,"wound":2}}}]' "$(steps "$(adv 12)" "$(adv 22)" "$(adv 30)")"
# --- equipment (A25): a two-handed draw with one hand crippled, then with two
HANDSGEAR='.actors[1].equipment=[{"def":0,"integrity":100,"part":2,"slot":0},{"def":1,"integrity":100,"part":0,"slot":2}]'
both a25-two-handed-draw-one-hand "$(withbody "$HANDS") | $HANDSGEAR | .script=[$(sc 1 3 "$(wound 11 1)"),$(sc 1 6 '{"draw":{"equipment":1}}')]" "$(steps "$(adv 4)" "$(adv 7)")"
both a25-two-handed-draw-two-hands "$(withbody "$HANDS") | $HANDSGEAR | .script=[$(sc 1 6 '{"draw":{"equipment":1}}')]" "$(steps "$(adv 4)" "$(adv 7)")"
both gear-drops-with-crippled-hand "$(withbody "$HANDS") | $HANDSGEAR | .script=[$(sc 1 3 "$(wound 11 1)"),$(sc 1 6 '{"rearm":{}}')]" "$(steps "$(adv 4)" "$(adv 7)")"
both gear-lost-with-destroyed-mount "$(withbody "$HANDS") | $HANDSGEAR" "$(steps "$(destroy 1 2)" "$(adv 3)")"
both carried-injury-at-entry "$(withbody "$HANDS") | $HANDSGEAR | .actors[1].injuries=[{\"condition\":3,\"damage\":200,\"detached\":true,\"id\":4,\"part\":2,\"permanent\":true,\"prosthetic\":-1,\"severity\":3,\"treated\":false,\"wound\":-1}]" "$(steps "$(adv 3)")"
# --- eyes (A21)
both a21-repeated-eye-loss "$(withbody "$EYES") | .prosthetics=[] | .script=[$(sc 1 3 "$(sever 8)"),$(sc 1 5 "$(sever 8)"),$(sc 1 7 "$(sever 8)")]" "$(steps "$(adv 4)" "$(adv 6)" "$(adv 8)")"
both a21-eye-destroyed-twice "$(withbody "$EYES") | .prosthetics=[]" "$(steps "$(destroy 1 2)" "$(destroy 1 2)" "$(destroy 1 3)")"
# --- refusals (BTL-01)
both body-cycle "$(withbody "$(body "$(part 1 '[4]' -1 0 false '[]' '[]' '[0]' 500)" "$(part 0 '[1]' -1 0 true '[]' '[]' '[0]' 500)")") | .prosthetics=[]" "[]"
both body-dangling-parent "$(withbody "$(body "$(part -1 '[4]' -1 0 false '[]' '[]' '[0]' 500)" "$(part 5 '[1]' -1 0 true '[]' '[]' '[0]' 500)")") | .prosthetics=[]" "[]"
both body-nonpositive-integrity "$(withbody "$(body "$(part -1 '[4]' -1 0 false '[]' '[]' '[0]' 0)")") | .prosthetics=[]" "[]"
both body-empty "$(withbody '[]') | .prosthetics=[]" "[]"
both mount-slot-not-on-part '.actors[1].equipment=[{"def":0,"integrity":100,"part":1,"slot":0}]' "[]"
both injury-unknown-part '.actors[1].injuries=[{"condition":1,"damage":10,"detached":false,"id":0,"part":9,"permanent":false,"prosthetic":-1,"severity":1,"treated":false,"wound":-1}]' "[]"
both injury-duplicate-id '.actors[1].injuries=[{"condition":1,"damage":10,"detached":false,"id":0,"part":3,"permanent":false,"prosthetic":-1,"severity":1,"treated":false,"wound":-1},{"condition":1,"damage":10,"detached":false,"id":0,"part":0,"permanent":false,"prosthetic":-1,"severity":1,"treated":false,"wound":-1}]' "[]"
both actor-duplicate-id '.actors[2].id=1' "[]"

# one-step transition cases: every trace case's first step, from its own initial state
jaq -c 'select(.steps|length>0) | .id |= (.[0:44] + "-t") | .steps |= .[0:1]' $T > $X
