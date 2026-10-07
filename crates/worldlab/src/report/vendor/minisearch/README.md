# MiniSearch in Discover

Discover vendors MiniSearch 7.2.0 and adapts its TypeScript to the repository's strict Deno setup. The search API adds an optional result limit. For unfiltered site queries without stored score overrides, a bounded selector keeps the top 20 matches and preserves stable ties; it avoids sorting every match and materializing metadata for results outside the limit. Filters and stored score overrides retain the result flow they require.

On the committed 2,539-document catalog, two interleaved runs against upstream MiniSearch measured broad-query p50 improvements of roughly 35–50% (`art`: 1.18–1.25 ms to 0.66–0.69 ms; `Japan`: 0.51–0.53 ms to 0.30 ms). A single-hit query showed no meaningful change. These are local measurements, not cross-device guarantees. The index format and compressed size did not change. Reproduce with `deno task bench:search`.
