function escapeDeferredText(text) {
    return String(text).replace(/[&<>"']/g, character => ({
        '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
    })[character]);
}

function deferredReferenceHtml(key, label, metadata = {}) {
    if (key.startsWith('move-') || key.startsWith('status-')) {
        let attributes = ` data-term="${escapeDeferredText(key)}"`;
        if (metadata.termStanding) attributes += ` data-standing="${escapeDeferredText(metadata.termStanding)}"`;
        if (metadata.termStatus) attributes += ` data-status="${escapeDeferredText(metadata.termStatus)}"`;
        return `<a${attributes}>${escapeDeferredText(label)}</a>`;
    }
    const kind = ({ p: 'player', l: 'location', b: 'boss', m: 'monster', k: 'item', g: 'item' })[key[0]];
    if (!kind) throw new Error(`unknown deferred reference ${key}`);
    let attributes = ` class="ref" data-ref="${escapeDeferredText(key)}" data-kind="${kind}"`;
    if (kind === 'item') {
        if (!metadata.rarity) throw new Error(`item reference ${key} has no rarity`);
        attributes += ` data-rarity="${escapeDeferredText(metadata.rarity)}"`;
    }
    if (kind === 'player' && !metadata.shared && metadata.standing) {
        if (metadata.standing.tier) attributes += ` data-tier="${escapeDeferredText(metadata.standing.tier)}"`;
        if (metadata.standing.rank) attributes += ` data-rank="${escapeDeferredText(metadata.standing.rank)}"`;
        if (metadata.standing.medal) attributes += ` data-medal="${escapeDeferredText(metadata.standing.medal)}"`;
        if (metadata.standing.gone) attributes += ' data-gone="true"';
    }
    return `<a${attributes}>${escapeDeferredText(label)}</a>`;
}

if (typeof module !== 'undefined') module.exports = { deferredReferenceHtml };
