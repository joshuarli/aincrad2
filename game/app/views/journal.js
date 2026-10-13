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
        const days = [...new Set(lines.map((l) => fmt.day(l.t)))];
        const all = ui.state.journalAll;
        const tally = {};
        s.journal.forEach((l) => { const m = /brought down (.+?)(?: in a hunt| at |\.|$)/.exec(l.text); const k = m && Object.keys(D().foes).find((key) => D().foes[key].name === m[1]); if (k) tally[k] = (tally[k] || 0) + 1; });
        const won = Object.values(tally).reduce((n, c) => n + c, 0), walked = s.journal.filter((l) => /reached/.test(l.text)).length;
        return {
            title: 'Journal',
            main: html`${ui.kind('What you have done')}
                <h1 class="display">Journal</h1>
                ${ui.facts([['Days lived', String(fmt.day(s.t) + 1)], ['Fights won', String(won)], ['Places reached', String(walked)], ['Entries', String(lines.length)]])}
                <div class="split wide">
                    <section>${lines.length === 0 ? html`<p class="unheard">Nothing yet.</p>` : days.map((d) => {
                        const day = lines.filter((l) => fmt.day(l.t) === d), shown = all ? day : day.slice(0, 5);
                        return html`<div class="jday"><h2 class="sh">${d === fmt.day(s.t) ? 'Today' : `Day ${d}`}</h2>
                            ${shown.map((l) => html`<div class="jrow"><span class="when">${fmt.clock(l.t)}</span><span>${ui.mentions(say(l.text))}</span></div>`)}
                            ${day.length > shown.length ? ui.setUi({ journalAll: true }, `+${day.length - shown.length} more`) : ''}</div>`;
                    })}${all ? ui.setUi({ journalAll: false }, 'Fewer') : ''}</section>
                    <section>${Object.keys(tally).length ? html`<h2 class="sh">Brought down</h2>${ui.table(null, Object.entries(tally).map(([k, n]) => [ui.foe(k), `×${n}`]), { align: 'lr' })}` : ''}${ui.minimap(s)}</section>
                </div>`,
        };
    };
})();
