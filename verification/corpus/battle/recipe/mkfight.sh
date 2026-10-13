#!/bin/sh
# usage: mkfight.sh ID 'filter over fight-base.json' 'steps-json-array'
id="$1"; filt="$2"; steps="$3"
params=$(jaq -c -S "$filt" fight-base.json)
steps=$(printf '%s' "$steps" | jaq -c -S .)
printf '{"id":"%s","profile":"reference-v1","domain":"battle-fight","params":%s,"steps":%s}\n' "$id" "$params" "$steps"
