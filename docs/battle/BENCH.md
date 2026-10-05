# Battle benchmarks

Per-fight cost under each recorder, from `battlelab bench <scenario> --write`
(release build). Absolute times are machine-specific; the ratios are what gates read.

| scenario | fights | recorder | µs / fight | events / fight | cost vs full |
|---|---|---|---|---|---|
| kernel-mirror-pair | 2000 | off | 9.0 | 0 | 72% |
| kernel-mirror-pair | 2000 | log | 11.1 | 52 | 89% |
| kernel-mirror-pair | 2000 | full | 12.5 | 52 | 100% |
