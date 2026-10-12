#!/bin/sh
# usage: mkcase.sh ID 'filter-applied-to-base' 'steps-json-array'
id="$1"; filt="$2"; steps="$3"
params=$(jaq -c -S "$filt" base.json)
steps=$(printf '%s' "$steps" | jaq -c -S .)
printf '{"id":"%s","profile":"reference-v1","domain":"battle","params":%s,"steps":%s}\n' "$id" "$params" "$steps"
