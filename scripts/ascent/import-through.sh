#!/bin/zsh
cd "$(git rev-parse --show-toplevel)" || exit 1
mkdir -p .work/tmp
export A2_BIN=${A2_BIN:-$PWD/target/release} TMPDIR=$PWD/.work/tmp
N=$1
P=(); for n in $(seq 11 $N); do [ -d content/cards/pack-$n ] && P+=(content/cards/pack-$n); done
$A2_BIN/a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected content/cards/{marches,lakes,deep-woods,old-works,iron-and-ice,bloom,last-charted,crown} $P --into content
