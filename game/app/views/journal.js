/* views/journal.js: the long view of the life, in the pack's own words, newest first, a day at a time (five lines, then a More). The day's log in the
   right column is the short view of today. It is registered after world.js on purpose: this is the Journal the rail opens. */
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
        return {
            title: 'Journal',
            main: html`${ui.kind('What you have done')}
                <h1 class="display">Journal</h1>
                ${ui.facts([['Days lived', String(today + 1)], ['Fights won', String(won)], ['Places reached', String(walked)], ['Entries', String(lines.length)]])}
                <div class="split wide fill">
                    <section class="fill">${lines.length === 0 ? html`<p class="unheard">Nothing yet.</p>` : ui.pager(lines, { key: 'journal', noun: 'entries', title: 'The journal', render: (l) => html`<div class="jrow"><span class="when">${fmt.day(l.t) === today ? 'Today' : `Day ${fmt.day(l.t)}`} ${fmt.clock(l.t)}</span><span>${ui.mentions(say(l.text))}</span></div>` })}</section>
                    <section>${Object.keys(tally).length ? html`<h2 class="sh">Brought down</h2>${ui.table(null, Object.entries(tally).map(([k, n]) => [ui.foe(k), `×${n}`]), { align: 'lr' })}` : ''}${ui.minimap(s)}</section>
                </div>`,
        };
    };
})();
