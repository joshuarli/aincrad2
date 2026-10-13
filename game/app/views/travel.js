/* views/travel.js: choosing a way. The map graph is the screen: the places you know as nodes, the minutes on the ways out of where you stand;
   click a place you can walk to and you walk there. (The whole-map screen is world.js.) */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui;
    const D = () => G.data;

    G.views.travel = (s, route) => {
        const gates = s.loc === 0 ? D().gates : [];
        return {
            title: 'Choose a way',
            main: html`<h1 class="display">Where to? ${ui.hint('Walking\nA walk takes the minutes shown and a little fatigue. The first time you stand in a place is worth experience.')}</h1>
                ${G.failureBox(route)}
                ${ui.placeGraph(s, { walk: true, height: 420 })}
                ${ui.state.gates && gates.length ? html`<div class="more-tray gates" aria-label="Gates to other floors">${gates.map((g) => ui.verb(g.name, { glyph: 'gate', act: 'travel', args: { to: g.id }, off: true, cls: 'sm', tip: `${g.name}\nA gate to another floor, barred when last seen. Trying it shows the realm’s answer.` }))}</div>` : ''}`,
        };
    };
})();
