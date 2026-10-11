# Icons

Small static pictures of the things of the world: what a person can hold and what they
can meet. They appear in the report before a name, at the size of a line of text or a
little larger. Nothing in the simulation reads them.

## Where they live

`content/icons/<slug>.webp`, one file per item or creature. The slug is the thing's
name made lowercase with each run of characters other than ASCII letters and digits
turned into one hyphen and none at either end ("Tolbana Iron Sabre" is
`tolbana-iron-sabre.webp`). Content has no per-thing `icon` line: a thing has an icon
exactly when its file exists, so a picture is added by dropping its file in, with no
code or content change.

Cardinal's codex compile (`crates/cardinal/src/codex.rs`) reads the directory, refuses a
file that is not WebP or that names no item or creature, and stores each image once in
the codex pack in order of first use by item then creature id. `a2-cardinal codex-gaps
content` lists every item and creature that has no icon yet. The codex pack is not part
of the world fingerprint; the pictures are part of a release's recorded source inputs.

## The qc rule

The pictures come from the icon atlas (github.com/joshuarli/icons). Its `manifest.csv`
marks each row `qc` true once the picture is approved; rows that are not yet approved
are work in progress and are not used. `scripts/refresh-icons.py ATLAS_DIR` converts
the PNG cutout of every qc-true row to a stripped WebP (`cwebp -q 85 -alpha_q 85
-metadata none`, same pixel size, alpha kept), checks the size is unchanged, and removes
files whose row is no longer approved. If a name appears on several approved rows, the
lowest row number wins. Nothing else of the manifest is kept.

## In the report

The report stays one self-contained file. An entry that has an icon says
`data-icon="<image index>"`; the page carries one table of data URIs
(`<script type="application/json" id="icon-table">`) with each image it uses once, and
its script puts an `<img class="ic">` before the name of a mention and in the head of
an entry's dialog. Sizing is the `.ic` rule in `style.css`.
