/* views/travel.js: choosing a way (03-travel.html), the refusal of a barred gate, and the whole map (02-map.html). */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.travel = (s, route) => {
        const p = D().places[s.loc];
        const gates = s.loc === 0 ? D().gates : [];
        const danger = (id) => { const d = G.believedDanger(s, id); return d === null ? 'Danger not known: nobody has told you and you have not seen it' : `Danger level ${d}, certain, seen`; };
        return {
            title: 'Choose a way',
            main: html`${ui.when(s)}
                <div class="kind" style="margin-top:var(--s3)">Floor 1 · ${p.name}</div>
                <h1 class="display" style="margin-top:var(--s2)">Choose a way</h1>
                ${G.failureBox(route)}
                <section class="section ways"><h2>From ${ui.place(s.loc)}</h2>
                    ${p.routes.map((r) => {
                        const known = D().places[r.to];
                        return html`<div class="way"><div><div class="what">${ui.place(r.to)}</div><div class="cost">${danger(r.to)}${s.stood.includes(r.to) ? '' : '; you have not been'}</div></div>
                            <div class="figs"><span class="value">${r.minutes} minutes</span><span class="detail">no fee</span></div>
                            ${ui.btn('travel', { to: r.to }, known ? 'Walk' : 'Walk (not captured)', { go: true, off: !known, tip: known ? undefined : 'The prototype has no capture of what stands there. Trying it shows the refusal.' })}</div>`;
                    })}
                    ${gates.slice(0, 3).map((g) => html`<div class="way barred"><div><div class="what">${ui.place(g.id)}</div><div class="cost">A gate to another floor</div></div><div class="figs"><span class="value">barred</span><span class="detail">when last seen</span></div>${ui.btn('travel', { to: g.id }, 'Try the gate', { go: true, off: true })}</div>`)}
                    ${gates.length > 3 ? html`<p class="detail" style="margin-top:var(--s2)">and ${fmt.num(gates.length - 3)} more gates, all barred when last seen: ${gates.slice(3).map((g, i) => html`${i ? ' ' : ''}${ui.btn('travel', { to: g.id }, g.name, { off: true, cls: 'chip-btn' })}`)}</p>` : ''}
                </section>
                <p class="detail">A walk takes the minutes shown and a little fatigue; the first time you stand in a place is worth experience.</p>`,
            right: html`${ui.minimap(s)}`,
        };
    };

    G.views.map = (s, route) => {
        const g = ui.mapGraph(s);
        const here = D().places[s.loc];
        const unseen = [...g.shown].filter((id) => !g.stood.has(id));
        const gates = s.stood.includes(0) ? D().gates : [];
        return {
            title: 'The map',
            main: html`${ui.when(s)}
                <div class="kind" style="margin-top:var(--s3)">Floor 1 · what you know of it</div>
                <h1 class="display" style="margin-top:var(--s2)">The map</h1>
                <p class="lede">You have stood in ${fmt.num(g.stood.size)} place${g.stood.size === 1 ? '' : 's'} and know ${fmt.num(g.edges.length + gates.length)} ways. The rest of the floor is not drawn, because you have not seen it.</p>
                <div class="figure map">${ui.mapSvg(s, { big: true })}<div class="caption">Filled: stood in. Hollow, dashed: a way leads there and you have not been. Click a place you can walk to from here. No fee is asked on any way you know.</div></div>
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section"><h2>Ways you could walk now</h2>
                        ${here.routes.map((r) => ui.row(html`${ui.place(r.to)}`, html`${r.minutes} minutes · no fee ${ui.btn('travel', { to: r.to }, 'Walk')}`))}</section>
                    <section class="section"><h2>${gates.length ? 'Barred when last seen' : 'Where you have been'}</h2>
                        ${gates.length ? [gates.slice(0, 3).map((x) => ui.row(html`${ui.place(x.id)} <span class="detail">gate</span>`, 'instant if it opens')), gates.length > 3 ? html`<a class="more" href="#/travel">and ${fmt.num(gates.length - 3)} more, ${gates[3].name} to ${gates[gates.length - 1].name}</a>` : ''] : [...g.stood].map((id) => ui.row(ui.place(id), id === s.loc ? 'you are here' : `since ${fmt.stamp(s.arrived[id] || s.t)}`))}</section>
                </div>`,
            right: html`<section class="section"><h2>Places</h2>${[...g.stood].map((id) => ui.row(html`${ui.place(id)}${id === s.loc ? html` <span class="detail">here</span>` : ''}`, G.believedDanger(s, id) === null ? 'danger not known' : `danger ${G.believedDanger(s, id)}`))}
                ${unseen.map((id) => ui.row(html`${ui.place(id)} <span class="detail">not been</span>`, 'danger not known'))}</section>`,
        };
    };
})();
