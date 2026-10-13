const searchBreaks = new Set(['address', 'article', 'blockquote', 'br', 'dd', 'details', 'div', 'dl', 'dt', 'figcaption', 'figure', 'footer', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'header', 'hr', 'li', 'main', 'ol', 'p', 'section', 'summary', 'table', 'tbody', 'td', 'text', 'th', 'thead', 'title', 'tr', 'ul']);

// Block elements and table cells separate words; inline emphasis can divide a
// single word. Inert templates hold readable alternate tellings as well.
function reportSearchText(root) {
    const parts = [];
    function visit(node) {
        if (node.nodeType === 3) {
            parts.push(node.textContent);
            return;
        }
        // A term folded into a sheet is found by its own entry, not by the sheet it is kept in.
        if (node.nodeType === 1 && (['script', 'style', 'button'].includes(node.localName) || node.getAttribute('aria-hidden') === 'true' || node.hasAttribute('data-fold'))) return;
        const separates = searchBreaks.has(node.localName);
        if (separates) parts.push(' ');
        let child = (node.localName === 'template' ? node.content : node).firstChild;
        while (child) {
            visit(child);
            child = child.nextSibling;
        }
        if (separates) parts.push(' ');
    }
    visit(root);
    return parts.join('').replace(/\s+/g, ' ').trim();
}

// What a reader means by the kind of an entry: the groups the results are filtered by, in the order they are offered. A story (a
// chapter of the page) and a person are what a search is most often for, and the stub of a why (the reasons behind one line) the least.
const searchGroups = [
    ['story', 'Stories'], ['person', 'People'], ['place', 'Places'], ['thing', 'Things'], ['event', 'Fights and outings'], ['reason', 'Reasons'], ['other', 'Rules and the rest'],
];
const searchGroupWeight = { story: 3, person: 2, place: 1.5, event: 1, thing: 1, other: 0.8, reason: 0.25 };
function searchGroupOf(dataset) {
    // A destination's eyebrow is the guide's heading for the list it stands in (the stories and panels to read, the places of the
    // floor), or Chapter for a story with an address of its own and no listing; the ledgers under "Look up" are rules and the rest.
    if (dataset.kind === 'record') {
        if (['Chapter', 'Overview', 'Read'].includes(dataset.eyebrow)) return 'story';
        if (dataset.eyebrow === 'This floor') return 'place';
    }
    switch (dataset.kind) {
        case 'player': return 'person';
        case 'location': return 'place';
        case 'item': case 'monster': case 'boss': case 'creature': case 'doctrine': case 'gear': return 'thing';
        case 'battle': case 'expedition': case 'death': case 'group': case 'work': case 'fact': return 'event';
        case 'why': return 'reason';
        default: return 'other';
    }
}

// Yield between documents after half a frame at 60 Hz. Message tasks avoid the
// minimum delay imposed on nested timers, and the first yield lets the page paint.
async function createReportSearch(entries) {
    const index = new MiniSearch({
        fields: ['title', 'kind', 'summary', 'text'], storeFields: ['title', 'kind', 'group'],
        tokenize: text => text.match(/[\p{L}\p{N}\p{M}]+/gu) ?? [],
        processTerm: term => term.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase(),
    });
    const channel = new MessageChannel();
    const yieldBrowser = () => new Promise(resolve => {
        channel.port1.onmessage = () => resolve();
        channel.port2.postMessage(null);
    });
    try {
        await yieldBrowser();
        let sliceStart = performance.now();
        for (const [id, entry] of entries) {
            index.add({
                id, title: entry.dataset.title, kind: entry.dataset.eyebrow, group: searchGroupOf(entry.dataset),
                summary: entry.dataset.tip, text: reportSearchText(entry.content),
            });
            if (performance.now() - sliceStart >= 8) {
                await yieldBrowser();
                sliceStart = performance.now();
            }
        }
    } finally {
        channel.port1.close();
        channel.port2.close();
    }
    const options = {
        boost: { title: 6, kind: 2, summary: 4 },
        // Stories and people stand above the places and things they mention, and the stubs of whys below everything.
        boostDocument: (id, term, stored) => searchGroupWeight[stored?.group] ?? 1,
        prefix: (term, position, terms) => position === terms.length - 1 && /\p{L}/u.test(term),
        fuzzy: term => term.length >= 4 && /\p{L}/u.test(term) ? 0.2 : false,
        combineWith: 'AND',
    };
    return {
        // The best twenty, of one group where a group is named.
        search(query, group = null) {
            return index.search(query.trim(), { ...options, limit: 20, ...(group ? { filter: result => result.group === group } : {}) });
        },
        // How many entries each group holds of what a query finds, for the filter that offers them.
        counts(query) {
            const found = new Map();
            for (const result of index.search(query.trim(), options)) found.set(result.group, (found.get(result.group) ?? 0) + 1);
            return found;
        },
    };
}
// What a hit says of itself at its right: the kind of entry and one figure of it ("Rare weapon · Attack 54"). The figure is the
// stat a piece is chosen for (its attack or defense) where it has one, else the first short figure a tooltip gives. A tooltip
// that is a sentence has no figure to take, and the sentence is for the tooltip, so such a hit gives its kind alone.
function searchHitWhat(eyebrow, tip) {
    const kind = eyebrow.split(' · ')[0];
    const figures = (tip ?? '').split(/\n| · /).map(part => part.trim()).filter(part => part.length <= 24 && /\d/.test(part));
    const figure = figures.find(part => /^(Attack|Defense) \d/.test(part)) ?? figures[0];
    return figure ? `${kind} · ${figure}` : kind;
}
if (typeof module !== 'undefined') module.exports = { createReportSearch, reportSearchText, searchGroups, searchHitWhat };
