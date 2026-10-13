/* views/journal.js: what you have done, in the pack's own words, newest first, a day at a time (five lines, then a More). It is registered after
   world.js on purpose: this is the Journal the rail opens. Foes brought down are tiles in the right column. */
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
        return {
            title: 'Journal',
            main: html`<h1 class="display">Journal</h1>
                ${lines.length === 0 ? html`<p class="unheard">Nothing yet.</p>` : days.map((d) => {
                    const day = lines.filter((l) => fmt.day(l.t) === d), shown = all ? day : day.slice(0, 5);
                    return html`<section class="jday"><h2>${d === fmt.day(s.t) ? 'Today' : `Day ${d}`}</h2>
                        ${shown.map((l) => html`<div class="jrow"><span class="when">${fmt.clock(l.t)}</span><span>${say(l.text)}</span></div>`)}
                        ${day.length > shown.length ? ui.setUi({ journalAll: true }, `+${day.length - shown.length} more`) : ''}</section>`;
                })}
                ${all ? ui.setUi({ journalAll: false }, 'Fewer') : ''}`,
            right: html`${ui.minimap(s)}${Object.keys(tally).length ? html`<section class="module" aria-label="Foes brought down"><div class="tiles">${Object.entries(tally).map(([k, n]) => ui.foeTile(k, { badge: `×${n}`, size: 'lg' }))}</div></section>` : ''}`,
        };
    };
})();
