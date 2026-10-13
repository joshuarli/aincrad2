/* views/travel.js: choosing a way, in the folio. The left leaf is the map itself as the plate (click a place you can walk to, or read its minutes in the lines),
   the right leaf one big line per way out: a thumbnail of where it leads, what walking costs in minutes and fatigue and is worth in experience, what you believe of
   its danger. The gates to other floors are one line and nine visible buttons: each answers with the realm's refusal. (The whole-map screen is world.js.) */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.travel = (s, route) => {
        const p = D().places[s.loc];
        const gates = s.loc === 0 ? D().gates : [];
        const way = (r) => {
            const known = !!D().places[r.to], been = s.stood.includes(r.to), d = G.believedDanger(s, r.to);
            const name = D().names[r.to] || `place ${r.to}`;
            const where = been && known ? `${fmt.first(D().places[r.to].lede)} ` : 'A way leads there, and you have not been. ';
            return ui.line(ui.scene(ui.placeTone(r.to), { key: `th-${r.to}` }), `Walk to ${name}, ${fmt.span(r.minutes)}.`,
                [{ text: `+${Math.round(r.minutes * 0.6)} fatigue`, tone: 'fat' }, been ? `since day ${fmt.day(s.arrived[r.to] || s.t)}` : { text: '+80 XP', tone: 'xp' }],
                { thumb: true, big: true, act: 'travel', args: { to: r.to }, key: `way-${r.to}`, off: !known,
                  tip: known ? undefined : 'A way you know, but the prototype has not captured what stands there. Trying it shows the refusal.',
                  sub: html`${where}<b>${d === null ? 'Danger not known.' : `Danger level ${d}.`}</b>` });
        };
        const ways = p.routes.map(way);
        return {
            title: 'Choose a way',
            kind: `Travel · from ${p.name}`,
            heading: 'Where to?',
            plate: ui.plate({ place: s.loc, art: ui.placeGraph(s, { walk: true, height: 300 }), legend: false, cls: 'mapplate', ph: 300, phc: 240, key: 'travel-map' }),
            left: html`${gates.length ? ui.sect(`${fmt.cap(fmt.num(gates.length))} gates to other floors`, html`<div class="gatesrow" aria-label="Gates to other floors">${gates.map((g) => ui.btn('travel', { to: g.id }, g.name, { off: true, cls: 'sm', tip: `${g.name}\nA gate to another floor, barred when last seen. Trying it shows the realm’s answer.` }))}</div><p class="fine" style="margin:6px 0 0">Barred when last seen. Trying one shows the realm’s answer.</p>`, { key: 'gates' }) : ''}${ui.diary(s)}`,
            main: html`${ui.story('A walk takes the minutes shown and a little fatigue. The first time you stand in a place is worth experience.', { sm: true, key: 'story' })}
                ${G.failureBox(route)}
                ${ui.pager(ways, { key: 'ways', noun: 'ways', title: `Ways out of ${p.name}`, render: (x) => x })}
`,
        };
    };
})();
