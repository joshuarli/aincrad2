#!/bin/sh
# Generates the battle-fight case files from fight-base.json. Run from this directory
# (needs jaq); writes ../fight.trace.jsonl and ../fight.transition.jsonl.
set -eu
mk() { ./mkfight.sh "$@"; }
adv() { printf '{"input":{"advance":{"to":%s}},"random":[]}' "$1"; }
# sub ACTOR INSTANCE TARGET [PART] [ABILITY] [GENERATION] [AIM]
sub() { printf '{"input":{"submit":{"ability":%s,"actor":%s,"aim":%s,"generation":%s,"instance":%s,"part":%s,"target":%s}},"random":[]}' "${5:-1}" "$1" "${7:--1}" "${6:-0}" "$2" "${4:--1}" "$3"; }
destroy() { printf '{"input":{"destroy":{"actor":%s,"part":%s}},"random":[]}' "$1" "$2"; }
medical() { printf '{"input":{"medical-death":{"actor":%s}},"random":[]}' "$1"; }
mdeath() { printf '{"input":{"medical-death":{"actor":%s}},"random":[]}' "$1"; }
W() { sub "$1" "$2" -1 -1 0; }   # the wait: ability 0, no target
steps() { printf '['; sep=''; for s in "$@"; do printf '%s%s' "$sep" "$s"; sep=','; done; printf ']'; }

T=../fight.trace.jsonl; X=../fight.transition.jsonl
: > $T
both() { mk "$@" >> $T; }

# --- abilities used below -------------------------------------------------------------
AB='.fight.abilities += [
 {"active":0,"aimable":true,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"strike":{"channel":0,"power":200}}],"interrupt_by_damage":true,"reach":0,"recovery":4,"restricted":-1,"shape":"single","shape_arg":0,"startup":3,"target":"enemy"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"strike":{"channel":0,"power":300}}],"interrupt_by_damage":false,"reach":0,"recovery":4,"restricted":2,"shape":"single","shape_arg":0,"startup":4,"target":"enemy"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"protect":{"ticks":12}}],"interrupt_by_damage":false,"reach":0,"recovery":2,"restricted":-1,"shape":"single","shape_arg":0,"startup":0,"target":"ally"},
 {"active":0,"aimable":true,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"strike":{"channel":0,"power":700}}],"interrupt_by_damage":false,"reach":0,"recovery":4,"restricted":-1,"shape":"single","shape_arg":0,"startup":4,"target":"enemy"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"protect":{"ticks":3}}],"interrupt_by_damage":false,"reach":0,"recovery":2,"restricted":-1,"shape":"single","shape_arg":0,"startup":0,"target":"ally"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"strike":{"channel":0,"power":100}}],"interrupt_by_damage":false,"reach":1,"recovery":4,"restricted":-1,"shape":"row","shape_arg":0,"startup":3,"target":"enemy"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"projectile","delivery_ticks":5,"effects":[{"strike":{"channel":0,"power":300}}],"interrupt_by_damage":false,"reach":0,"recovery":4,"restricted":-1,"shape":"single","shape_arg":0,"startup":2,"target":"enemy"},
 {"active":6,"aimable":false,"charges":0,"cooldown":0,"delivery":"sustained","delivery_ticks":2,"effects":[{"strike":{"channel":0,"power":100}}],"interrupt_by_damage":false,"reach":0,"recovery":2,"restricted":-1,"shape":"single","shape_arg":0,"startup":2,"target":"enemy"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"strike":{"channel":0,"power":100}}],"interrupt_by_damage":false,"reach":3,"recovery":4,"restricted":-1,"shape":"enemies","shape_arg":0,"startup":3,"target":"own"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"strike":{"channel":0,"power":100}}],"interrupt_by_damage":false,"reach":0,"recovery":4,"restricted":-1,"shape":"allies","shape_arg":0,"startup":3,"target":"own"},
 {"active":0,"aimable":false,"charges":0,"cooldown":0,"delivery":"contact","delivery_ticks":0,"effects":[{"strike":{"channel":0,"power":700}}],"interrupt_by_damage":false,"reach":0,"recovery":4,"restricted":-1,"shape":"single","shape_arg":0,"startup":3,"target":"ally"}
 ]'
# ability ids: 0 wait, 1 claw, 2 claw-aimable, 3 skull(head), 4 ward12, 5 heavy, 6 ward3, 7 sweep-row0(reach1),
#              8 spit(projectile 5), 9 beam(sustained), 10 sweep-enemies(reach 3), 11 sweep-allies,
#              12 ally-smite (strike an ally for 700)
G() { printf '.fight.grants=[{"abilities":[%s],"equipment":3}]' "$1"; }
NOHEADVITAL='.anatomy.vital_tag=-1'
THREE='.anatomy.actors += [{"id":2,"side":1,"next_injury":0,"vitality":-1,"equipment":[],"injuries":[]}] | .fight.placements += [{"actor":2,"band":0,"slot":0}]'
TWOHEADS='.anatomy.body.parts=[
 {"capacities":[],"integrity":1000,"parent":-1,"severable":false,"slots":[2,3],"survival":-1,"tags":[4],"tissues":[0],"vital_share":100,"weight":5},
 {"capacities":[[1,500]],"integrity":500,"parent":0,"severable":true,"slots":[],"survival":-1,"tags":[1,2],"tissues":[0],"vital_share":100,"weight":0},
 {"capacities":[[1,500]],"integrity":500,"parent":0,"severable":true,"slots":[],"survival":-1,"tags":[1,2],"tissues":[0],"vital_share":100,"weight":0}]'
HEADLESS='.anatomy.body.parts=[
 {"capacities":[[1,500]],"integrity":1000,"parent":-1,"severable":false,"slots":[2,3],"survival":-1,"tags":[4],"tissues":[0],"vital_share":100,"weight":5},
 {"capacities":[],"integrity":500,"parent":0,"severable":true,"slots":[],"survival":-1,"tags":[3],"tissues":[0],"vital_share":100,"weight":0}]'

# actors on side 0 / 1 helpers (anatomy actors list is rewritten whole)
ACT() { printf '{"id":%s,"side":%s,"next_injury":0,"vitality":%s,"equipment":[],"injuries":[]}' "$1" "$2" "${3:--1}"; }
PL() { printf '{"actor":%s,"band":%s,"slot":%s}' "$1" "$2" "${3:-0}"; }
ACTORS() { printf '.anatomy.actors=['; sep=''; for a in "$@"; do printf '%s%s' "$sep" "$a"; sep=','; done; printf ']'; }
PLACES() { printf '.fight.placements=['; sep=''; for a in "$@"; do printf '%s%s' "$sep" "$a"; sep=','; done; printf ']'; }

# --- basic: two claws trade -----------------------------------------------------------
both f-claw-trade "$AB | $(G 1)" "$(steps "$(adv 10)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(sub 1 0 0 -1 1)" "$(adv 25)")"

# --- BTL-07 restricted versus preferred targeting (A17, A19, F-12)
G3=$(G 1,3)  # claw(0) skull(1) wait(2)
both f-skull-preferred-head "$AB | $TWOHEADS | $NOHEADVITAL | $G3" "$(steps "$(adv 10)" "$(sub 0 1 1 -1 3)" "$(adv 10)" "$(W 1 2)" "$(adv 20)")"
both f-skull-explicit-second-head "$AB | $TWOHEADS | $NOHEADVITAL | $G3" "$(steps "$(adv 10)" "$(sub 0 1 1 2 3)" "$(adv 10)" "$(W 1 2)" "$(adv 20)")"
both f-skull-headless-refused "$AB | $HEADLESS | $NOHEADVITAL | $G3" "$(steps "$(adv 10)" "$(sub 0 1 1 -1 3)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(W 1 2)" "$(adv 20)")"
both f-skull-head-lost-in-startup "$AB | $TWOHEADS | $NOHEADVITAL | $G3" "$(steps "$(adv 10)" "$(sub 0 1 1 2 3)" "$(adv 10)" "$(W 1 2)" "$(destroy 1 2)" "$(adv 20)")"
both f-skull-head-kept-control "$AB | $TWOHEADS | $NOHEADVITAL | $G3" "$(steps "$(adv 10)" "$(sub 0 1 1 2 3)" "$(adv 10)" "$(W 1 2)" "$(adv 20)")"
both f-skull-preferred-lost-no-retarget "$AB | $TWOHEADS | $NOHEADVITAL | $G3" "$(steps "$(adv 10)" "$(sub 0 1 1 -1 3)" "$(adv 10)" "$(W 1 2)" "$(destroy 1 1)" "$(adv 20)")"
G4=$(G 1,2,3,5)  # claw(0) claw-aimable(1) skull(2) heavy(3) wait(4)
both f-same-tick-part-lost-is-a-miss "$AB | $TWOHEADS | $NOHEADVITAL | $G4 | $(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 0)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)")" \
  "$(steps "$(adv 10)" "$(sub 0 3 1 2 5)" "$(adv 10)" "$(sub 1 4 -1 -1 0)" "$(adv 10)" "$(sub 2 2 1 2 3)" "$(adv 20)")"


both f-same-tick-aimed-part-lost-is-a-miss "$AB | $TWOHEADS | $NOHEADVITAL | $G4 | $(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 0)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)")" \
  "$(steps "$(adv 10)" "$(sub 0 3 1 2 5)" "$(adv 10)" "$(W 1 4)" "$(adv 10)" "$(sub 2 3 1 2 5)" "$(adv 20)")"

# --- BTL-08 intercepted blows (A18): a ward keeper takes the blow, the restriction is lost
TRIO="$(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)")"
G346=$(G 3,4,6)   # skull(0) ward12(1) ward3(2) wait(3)
both f-ward-intercepts-restricted-blow "$AB | $TWOHEADS | $NOHEADVITAL | $G346 | $TRIO" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 3)" "$(adv 10)" "$(W 1 3)" "$(adv 10)" "$(sub 2 1 1 -1 4)" "$(adv 12)" "$(W 2 3)" "$(adv 25)")"
both f-ward-expired-before-the-blow "$AB | $TWOHEADS | $NOHEADVITAL | $G346 | $TRIO" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 3)" "$(adv 10)" "$(W 1 3)" "$(adv 10)" "$(sub 2 2 1 -1 6)" "$(adv 12)" "$(W 2 3)" "$(adv 25)")"
both f-no-ward-control "$AB | $TWOHEADS | $NOHEADVITAL | $G346 | $TRIO" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 3)" "$(adv 10)" "$(W 1 3)" "$(adv 10)" "$(W 2 3)" "$(adv 25)")"

# --- BTL-09 each target meets its own range and row (A26)
FAR="$(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0 0)" "$(PL 2 3 0)")"
G7=$(G 7)   # sweep-row(0) wait(1)
both f-row-excludes-the-far-secondary "$AB | $FAR | $G7" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 7)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 25)")"
both f-row-longer-reach-includes-it "$AB | .fight.abilities[7].reach=3 | $FAR | $G7" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 7)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 25)")"
both f-row-primary-in-another-slot "$AB | $(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0 1)" "$(PL 2 0 0)") | $G7" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 7)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 25)")"
both f-sweep-enemies-by-reach "$AB | $FAR | $(G 10)" \
  "$(steps "$(adv 10)" "$(sub 0 0 -1 -1 10)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 25)")"
both f-sweep-allies-is-friendly-fire "$AB | $(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 0)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)") | $(G 11)" \
  "$(steps "$(adv 10)" "$(sub 0 0 -1 -1 11)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 25)")"

# --- BTL-10 sources: independent clocks on two heads (A23)
CLOCKS='.anatomy.slots=["main-hand","off-hand","belt","claw"] | .anatomy.body.parts=[
 {"capacities":[],"integrity":1000,"parent":-1,"severable":false,"slots":[2],"survival":-1,"tags":[4],"tissues":[0],"vital_share":100,"weight":5},
 {"capacities":[[1,500]],"integrity":500,"parent":0,"severable":true,"slots":[3],"survival":-1,"tags":[1,2],"tissues":[0],"vital_share":100,"weight":0},
 {"capacities":[[1,500]],"integrity":500,"parent":0,"severable":true,"slots":[3],"survival":-1,"tags":[1,2],"tissues":[0],"vital_share":100,"weight":0}] | .fight.sources=[1,2]'
G1=$(G 1)   # claw via gear 0 (clock 0), claw via gear 1 (clock 1), wait
both f-two-bites-act-on-their-own-clocks "$AB | $CLOCKS | $NOHEADVITAL | $G1" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(sub 0 1 1 -1 1)" "$(adv 10)" "$(sub 1 0 0 -1 1)" "$(adv 10)" "$(sub 1 1 0 -1 1)" "$(adv 30)")"
both f-lost-head-silences-its-clock "$AB | $CLOCKS | $NOHEADVITAL | $G1" \
  "$(steps "$(adv 9)" "$(destroy 1 1)" "$(adv 10)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(sub 0 1 1 -1 1)" "$(adv 10)" "$(sub 1 1 0 -1 1)" "$(adv 30)")"
both f-stale-generation-refused "$AB | $G1" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 1 1)" "$(sub 0 0 1 -1 1 0)" "$(adv 25)")"
both f-interrupt-bumps-the-clock-generation "$AB | .fight.abilities[5].interrupt_by_damage=true | $(G 1,5)" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(sub 1 1 0 -1 5)" "$(adv 40)")"

# --- BTL-11 and BTL-12 a tail in startup, in flight and in a beam (A24, A12)
TAIL='.anatomy.slots=["main-hand","off-hand","belt","claw","tail"] | .anatomy.equipment += [{"hands":0,"integrity":100,"kind":"weapon","natural":true,"slot":4}] | .anatomy.species.natural=[3,4] | .anatomy.body.parts=[
 {"capacities":[],"integrity":1000,"parent":-1,"severable":false,"slots":[2,3],"survival":-1,"tags":[4],"tissues":[0],"vital_share":100,"weight":5},
 {"capacities":[[1,500]],"integrity":500,"parent":0,"severable":true,"slots":[],"survival":-1,"tags":[1,2],"tissues":[0],"vital_share":100,"weight":0},
 {"capacities":[],"integrity":300,"parent":0,"severable":true,"slots":[4],"survival":-1,"tags":[3],"tissues":[0],"vital_share":100,"weight":0}] | .fight.sources=[0,2]'
GT='.fight.grants=[{"abilities":[1],"equipment":3},{"abilities":[1,8,9],"equipment":4}]'
# instances: 0 claw(torso, clock 0) 1 claw(tail, clock 1) 2 spit(tail) 3 beam(tail) 4 wait
TAILRUN() { # stop-after-lash tick: both actors wait except actor 1's tail
  :
}
both f-tail-lash-cut-in-startup "$AB | $TAIL | $NOHEADVITAL | $GT" \
  "$(steps "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 1 4)" "$(adv 10)" "$(sub 1 1 0 -1 1)" "$(adv 11)" "$(destroy 1 2)" "$(adv 30)")"
both f-tail-lash-control "$AB | $TAIL | $NOHEADVITAL | $GT" \
  "$(steps "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 1 4)" "$(adv 10)" "$(sub 1 1 0 -1 1)" "$(adv 30)")"
both f-projectile-outlives-its-source "$AB | $TAIL | $NOHEADVITAL | $GT" \
  "$(steps "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 1 4)" "$(adv 10)" "$(sub 1 2 0 -1 8)" "$(adv 13)" "$(destroy 1 2)" "$(adv 30)")"
both f-projectile-cut-before-release "$AB | $TAIL | $NOHEADVITAL | $GT" \
  "$(steps "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 1 4)" "$(adv 10)" "$(sub 1 2 0 -1 8)" "$(adv 11)" "$(destroy 1 2)" "$(adv 30)")"
both f-beam-ends-with-its-source "$AB | $TAIL | $NOHEADVITAL | $GT" \
  "$(steps "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 1 4)" "$(adv 10)" "$(sub 1 3 0 -1 9)" "$(adv 13)" "$(destroy 1 2)" "$(adv 30)")"
both f-beam-control "$AB | $TAIL | $NOHEADVITAL | $GT" \
  "$(steps "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 0 4)" "$(adv 10)" "$(W 1 4)" "$(adv 10)" "$(sub 1 3 0 -1 9)" "$(adv 30)")"
both f-mutual-lethal-same-tick "$AB | $(ACTORS "$(ACT 0 0 15)" "$(ACT 1 1 15)") | $G1" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(sub 1 0 0 -1 1)" "$(adv 30)" "$(adv 40)")"

# --- BTL-16 the decisive fall and the tide (A29 to A32)
TIDE='.fight.tide={"bound":100,"step":25,"surging":75}'
BOSS="$(ACTORS "$(ACT 0 0)" "$(ACT 1 1 60)" "$(ACT 2 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)") | .fight.decisive=[1]"
G5=$(G 5)   # heavy(0) wait(1)
both f-boss-falls-guards-fight-on "$AB | $TIDE | $BOSS | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 30)")"
both f-boss-falls-tide-bound-1000 "$AB | .fight.tide={\"bound\":1000,\"step\":25,\"surging\":75} | $BOSS | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 30)")"
TWOBOSS="$(ACTORS "$(ACT 0 0)" "$(ACT 1 1 60)" "$(ACT 2 1)" "$(ACT 3 1 60)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)" "$(PL 3 0)") | .fight.decisive=[1,3]"
both f-second-boss-fall-reaches-the-bound "$AB | $TIDE | $TWOBOSS | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 10)" "$(W 3 1)" "$(adv 18)" "$(sub 0 0 3 -1 5)" "$(adv 40)")"
BOTHBOSS="$(ACTORS "$(ACT 0 0 60)" "$(ACT 1 1 60)" "$(ACT 2 0)" "$(ACT 3 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)" "$(PL 3 0)") | .fight.decisive=[0,1]"
both f-opposing-boss-falls-from-the-maximum "$AB | $TIDE | $BOTHBOSS | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(sub 1 0 0 -1 5)" "$(adv 10)" "$(W 2 1)" "$(adv 10)" "$(W 3 1)" "$(adv 40)")"
THIRD="$(ACTORS "$(ACT 0 0)" "$(ACT 1 2 60)" "$(ACT 2 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)") | .fight.decisive=[1]"
both f-third-side-boss-moves-no-tide "$AB | $TIDE | $THIRD | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 30)")"
DOWNEDSPECIES='.anatomy.species.downed=true'
GUARD="$(ACTORS "$(ACT 0 0)" "$(ACT 1 1 60)" "$(ACT 2 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)") | .fight.decisive=[1]"
both f-guard-strikes-the-boss-down "$AB | $TIDE | $GUARD | $(G 5,12)" \
  "$(steps "$(adv 10)" "$(W 0 2)" "$(adv 10)" "$(W 1 2)" "$(adv 10)" "$(sub 2 1 1 -1 12)" "$(adv 30)")"
both f-phase-entered-while-alive "$AB | $TIDE | $BOSS | .fight.doctrines=2 | .fight.script=[{\"actor\":1,\"effect\":{\"doctrine\":{\"doctrine\":1}},\"tick\":12}] | $G5" \
  "$(steps "$(adv 10)" "$(W 0 1)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 30)")"
both f-phase-skipped-when-the-boss-is-gone "$AB | $TIDE | $BOSS | .fight.doctrines=2 | .fight.script=[{\"actor\":1,\"effect\":{\"doctrine\":{\"doctrine\":1}},\"tick\":30}] | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 40)")"

# a downed boss is not a defeated boss: the milestone waits for the death
both f-downed-boss-is-not-defeated "$AB | $TIDE | $DOWNEDSPECIES | $BOSS | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 30)")"
both f-downed-boss-falls-when-the-field-is-held "$AB | $TIDE | $DOWNEDSPECIES | $(ACTORS "$(ACT 0 0)" "$(ACT 1 1 60)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)") | .fight.decisive=[1] | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 40)")"
both f-phase-then-fall-once "$AB | $TIDE | $BOSS | .fight.doctrines=2 | .fight.script=[{\"actor\":1,\"effect\":{\"doctrine\":{\"doctrine\":1}},\"tick\":12}] | $G5" \
  "$(steps "$(adv 10)" "$(W 0 1)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 50)" "$(sub 0 0 1 -1 5)" "$(adv 70)")"

both f-boss-struck-down-then-medical-death-again "$AB | $TIDE | $BOSS | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 14)" "$(medical 1)" "$(adv 30)")"

# --- BTL-17 who is credited
BLEED='.anatomy.wounds[0].bleed=30 | .anatomy.blood=40'
both f-delayed-bleed-credits-the-attacker "$AB | $BLEED | $G1" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(W 1 1)" "$(adv 20)" "$(W 0 1)" "$(adv 60)")"
BYSTANDER="$(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 0)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)")"
both f-absent-killer-still-credited "$AB | $BLEED | $BYSTANDER | $G1" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 1)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 16)" "$(medical 0)" "$(adv 60)")"
both f-friendly-fire-kill-no-credit "$AB | $(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 0 15)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)") | $(G 12)" \
  "$(steps "$(adv 10)" "$(sub 0 0 2 -1 12)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 30)")"
ASSISTTRIO="$(ACTORS "$(ACT 0 0)" "$(ACT 1 1)" "$(ACT 2 1)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)")"
both f-same-side-helper-credited "$AB | $BLEED | $ASSISTTRIO | $(G 1,12) | .fight.abilities[1].recovery=1000 | .fight.abilities[12].effects[0].strike.channel=1 | .fight.abilities[12].effects[0].strike.power=10 | .fight.abilities[12].recovery=1000" \
  "$(steps "$(adv 10)" "$(W 0 2)" "$(adv 10)" "$(W 1 2)" "$(adv 10)" "$(sub 2 1 1 -1 12)" "$(adv 50)" "$(sub 0 0 1 -1 1)" "$(adv 50)" "$(W 1 2)" "$(adv 90)")"

# --- BTL-18 the end of the fight: downed enemies fall when the field is held
DOWNED='.anatomy.species.downed=true'
both f-held-field-ends-the-downed "$AB | $DOWNED | $(ACTORS "$(ACT 0 0)" "$(ACT 1 1 60)" "$(ACT 2 1 60)") | $(PLACES "$(PL 0 0)" "$(PL 1 0)" "$(PL 2 0)") | $G5" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(W 1 1)" "$(adv 10)" "$(W 2 1)" "$(adv 18)" "$(sub 0 0 2 -1 5)" "$(adv 40)")"
both f-death-in-startup-cancels-the-action "$AB | $G5 | .anatomy.vitality=1000" \
  "$(steps "$(adv 10)" "$(sub 0 0 1 -1 5)" "$(adv 10)" "$(sub 1 0 0 -1 5)" "$(adv 11)" "$(mdeath 1)" "$(adv 30)")"

# one-step transitions: every scenario's initial state, advanced once to tick 30
jaq -c '.id |= (.[0:44] + "-t") | .steps = [{"input":{"advance":{"to":30}},"random":[]}]' $T > $X
