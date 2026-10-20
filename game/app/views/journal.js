/* views/journal.js: the long view of the life, in the pack's own words, newest first, a day at a time. (The diary on the left leaf of every screen is the short view of
   today.) The left leaf is the map of the places reached and what has been brought down; the right leaf is the whole of the journal as a list that shows what fits
   and one 'All entries' button. It is registered after world.js on purpose: this is the Journal the ribbon opens. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;
    const ME = () => D().me.name;
    const say = (text) => { const t = text.startsWith(ME() + ' ') ? text.slice(ME().length + 1) : text; return t.charAt(0).toUpperCase() + t.slice(1); };

    G.views.journal = (s) => {
        const lines = s.journal.slice().reverse();
        const tally = {};
        s.journal.forEach((l) => { const m = /brought down (.+?)(?: in a hunt| at |\.|$)/.exec(l.text); const k = m && Object.keys(D().foes).find((key) => D().foes[key].name === m[1]); if (k) tally[k] = (tally[k] || 0) + 1; });
        const won = Object.values(tally).reduce((n, c) => n + c, 0), walked = s.journal.filter((l) => /reached/.test(l.text)).length;
        const today = fmt.day(s.t);
        const ix = ui.mentionIndex();
        const sentence = `You have lived ${today + 1 === 1 ? 'one day' : `${today + 1} days`}, brought down ${won === 0 ? 'nothing yet' : `${won} ${won === 1 ? 'creature' : 'creatures'}` } and reached ${walked === 0 ? 'no new place' : `${walked} ${walked === 1 ? 'place' : 'places'}`}.`;
        return {
            title: 'Journal',
            kind: 'What you have done',
            heading: 'Journal',
            plate: ui.plate({ place: s.loc, title: 'Journal', caption: 'What you have done, in the pack’s own words.', key: 'journal' }),
            left: html`${ui.mapFigure(s, { walk: false, compact: true })}${Object.keys(tally).length ? ui.sect('Brought down', html`<div class="prs">${Object.entries(tally).map(([k, n]) => html`<div class="row" data-key="down-${k}"><span>${ui.foe(k)}</span><span class="detail">×${n}</span></div>`)}</div>`, { key: 'tally' }) : ''}
                <dl class="facts" data-key="facts"><div><dt>Days lived</dt><dd>${today + 1}</dd></div><div><dt>Fights won</dt><dd>${won}</dd></div><div><dt>Places reached</dt><dd>${walked}</dd></div><div><dt>Entries</dt><dd>${lines.length}</dd></div></dl>
                ${ui.diary(s)}`,
            main: html`${ui.story(sentence, { key: 'story' })}
                ${lines.length === 0 ? html`<p class="unheard">Nothing yet.</p>` : ui.pager(lines, { key: 'journal', noun: 'entries', title: 'The journal', render: (l) => html`<div class="jrow"><span class="when">${fmt.day(l.t) === today ? 'Today' : `Day ${fmt.day(l.t)}`} ${fmt.clock(l.t)}</span><span>${ui.mentions(say(l.text), ix)}</span></div>` })}`,
        };
    };
})();
