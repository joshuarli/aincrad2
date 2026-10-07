# HTML history search prototype

The offline HTML export embeds the vendored MiniSearch implementation from
Discover, including its stable bounded result selector. A floating Search history
button or `/` opens a floating modal dialog. `x` and Escape close the topmost
dialog; `/` and `x` type normally in editable fields. Search covers the active
floor's sheets, story chapters and overview panels, including titles, kinds,
tooltip prose and full text; selecting a result
opens that moment's existing sheet above search, preserving the query and results
underneath. Result rows include the entry's tooltip prose. The dialog keeps a
fixed height with scrolling results as queries change. Titles and tooltip summaries
receive more weight than long bodies. Accents and case are normalized; only the
last word supports prefix matching. Typos are accepted for words of four or more
letters, while numeric terms match exactly. All query words must match. At most
20 results are shown.

The browser prepares the selected floor's index after the first paint and when
changing floors, caching it for the life of the page. Queries typed during
preparation share the same build and only the latest query can display results.
Extraction and indexing yield between documents after about 8 milliseconds using
message tasks, leaving opportunities for painting and input without nested timer
delays. Text extraction keeps word boundaries between paragraphs and table cells,
including prose in nested templates.
No fetch, server or external asset is required, including when
opened directly from disk. This prototype does not serialize an index during
the Rust export. Local Chromium measurements on the existing 100-player,
30-day export (2,907 sheets plus its chapter and overview entries) reduced a cold
build from about 1.1 seconds to 0.45 seconds by replacing locale-sensitive
lowercasing, avoiding child-node iterators and nested timer waits. An immediate
query waited about 0.45 seconds; the first query after 750 milliseconds on the
page took 3 milliseconds because background preparation had finished. These are
local samples; first-query time and browser memory on larger histories still need
measurement before adopting that choice. Events omitted from the HTML remain
outside the index, and searches remain scoped to the selected floor's moment.

The vendored sources and `top-k.ts` are copied unchanged from Discover.
Provenance and licensing are in the vendor's `NOTICE.md` and `LICENSE.txt`.
`vendor/minisearch/README.md` describes measurements from Discover, not Aincrad.
The generated `crates/worldlab/src/report/minisearch.js` is committed and
embedded by Rust, so ordinary builds need no JavaScript toolchain. To regenerate
it with Node 26:

```
node crates/worldlab/src/report/vendor/build.mjs
```

Focused search checks:

```
node --test crates/worldlab/src/report/search.test.cjs
cargo test -p a2-worldlab report::tests::history_is_offline_escaped_repeatable_and_honest_about_stalling
```

The browser regression checks take an exported report from a populated run and
use an existing Playwright installation (no JavaScript package is added here):

```
NODE_PATH=/Users/josh/d/discover/node_modules A2_SEARCH_REPORT="$PWD/runs/minisearch-preview.html" node --test crates/worldlab/src/report/search.browser.test.cjs
```

They check steady geometry at desktop and phone widths, shortcuts, literal input,
tooltip details, returning from a result sheet to the preserved search, text
extraction, opening a story chapter from its search result, input during index
preparation and animation frames during a large index build.
