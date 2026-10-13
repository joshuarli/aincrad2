/* views/journal.js: what you have done, and what the realm did around you (35-journal.html). The lines are the journal's own words
   (the client's `journal`), written as the real run wrote them. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;

    G.views.journal = (s) => {
        const lines = s.journal.slice().reverse();
        const days = [...new Set(lines.map((l) => fmt.day(l.t)))];
        const won = s.journal.filter((l) => /brought down/.test(l.text)).length;
        const walked = s.journal.filter((l) => /reached/.test(l.text)).length;
        return {
            title: 'Journal',
            main: html`${ui.when(s)}
                <div class="kind" style="margin-top:var(--s3)">What you have done</div>
                <h1 class="display" style="margin-top:var(--s2)">Journal</h1>
                ${ui.facts([['Days lived', String(fmt.day(s.t) + 1)], ['Fights won', String(won)], ['Places reached', String(walked)], ['Entries', String(lines.length)]])}
                ${lines.length === 0 ? html`<p class="unheard" style="margin-top:var(--s4)">Nothing yet. What you do is written here.</p>` : days.map((d) => html`<section class="section"><h2>Day ${d}</h2>
                    ${lines.filter((l) => fmt.day(l.t) === d).map((l) => html`<div class="row dated"><span class="when">${fmt.clock(l.t)}</span><span class="detail">${l.text}</span></div>`)}</section>`)}`,
            right: html`<section class="section"><h2>Where you have been</h2>${s.stood.map((id) => ui.row(ui.place(id), id === s.loc ? 'here' : ''))}</section>
                <section class="section"><h2>Open and answered</h2>${s.messages.length ? s.messages.slice(-6).reverse().map((m) => ui.row(G.messageText(m), m.state)) : html`<p class="unheard">No messages yet.</p>`}</section>`,
        };
    };
})();
