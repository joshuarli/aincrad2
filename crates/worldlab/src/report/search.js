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

// Yield between documents after half a frame at 60 Hz. Message tasks avoid the
// minimum delay imposed on nested timers, and the first yield lets the page paint.
async function createReportSearch(entries) {
    const index = new MiniSearch({
        fields: ['title', 'kind', 'summary', 'text'], storeFields: ['title', 'kind'],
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
                id, title: entry.dataset.title, kind: entry.dataset.eyebrow,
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
    return {
        search(query) {
            return index.search(query.trim(), {
                boost: { title: 6, kind: 2, summary: 4 },
                prefix: (term, position, terms) => position === terms.length - 1 && /\p{L}/u.test(term),
                fuzzy: term => term.length >= 4 && /\p{L}/u.test(term) ? 0.2 : false,
                combineWith: 'AND', limit: 20,
            });
        },
    };
}
if (typeof module !== 'undefined') module.exports = { createReportSearch, reportSearchText };
