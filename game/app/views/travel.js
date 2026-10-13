/* views/travel.js: choosing a way. The map graph and the table of ways say the same thing twice on purpose: click a place you can walk to on the graph,
   or read its minutes and danger in the table and press Walk. (The whole-map screen is world.js.) */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.travel = (s, route) => {
        const p = D().places[s.loc];
        const gates = s.loc === 0 ? D().gates : [];
        const rows = p.routes.map((r) => {
            const known = !!D().places[r.to], been = s.stood.includes(r.to);
            return [ui.place(r.to), `${r.minutes} min`, `+${Math.round(r.minutes * 0.6)}`, ui.danger(G.believedDanger(s, r.to)), been ? `since day ${fmt.day(s.arrived[r.to] || s.t)}` : html`<span class="xp">+80 XP</span> first visit`, ui.btn('travel', { to: r.to }, 'Walk', { off: !known, tip: known ? undefined : 'A way you know, but the prototype has not captured what stands there. Trying it shows the refusal.' })];
        });
        return {
            title: 'Choose a way',
            main: html`${ui.banner(p.id, html`${ui.kind(`Floor 1 · from ${p.name}`)}<h1 class="display">Where to? ${ui.hint('Walking\nA walk takes the minutes shown and a little fatigue. The first time you stand in a place is worth experience.')}</h1>`)}
                ${ui.facts([['Standing in', p.name], ['Ways out', String(p.routes.length)], ['Gates', gates.length ? `${gates.length} barred` : 'none here'], ['Fatigue', `${fmt.n(s.fatigue)} / 1,000`]])}
                ${G.failureBox(route)}
                ${ui.placeGraph(s, { walk: true, height: 280 })}
                ${ui.table(['Way', 'Minutes', 'Fatigue', 'Danger', 'Standing', ''], rows, { align: 'lrrlll', cls: 'ways' })}
                ${gates.length ? html`<div class="gatesrow" aria-label="Gates to other floors"><span class="detail">Gates to other floors, barred when last seen:</span>${gates.map((g) => ui.btn('travel', { to: g.id }, g.name, { off: true, cls: 'chip-btn', tip: `${g.name}\nA gate to another floor, barred when last seen. Trying it shows the realm’s answer.` }))}</div>` : ''}`,
        };
    };
})();
