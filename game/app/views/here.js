/* views/here.js: the Place: the town's name, the one thing that needs you, the verbs of the place as tiles, and who is here as chips. The map and the
   last two feed lines stand in the right column. Also exports small helpers the other core screens use: G.believedDanger, G.vendorName. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;

    // What the person believes about a ground's danger: the line the client printed when they learned it, or nothing.
    G.believedDanger = (s, id) => {
        const line = s.beliefs.find((b) => b.startsWith(`zone-danger(${D().names[id]} (${id}))`));
        return line ? Number(line.match(/level (\d+)/)[1]) : null;
    };
    const SHOP = { tavern: 'The tavern', grocer: 'Grocer', general: 'General store', potions: 'Potion seller', smith: 'Smith' };
    G.vendorName = (v) => SHOP[v.slug.split('-').pop()] || fmt.cap(v.slug.replace(/-/g, ' '));


    // The one thing that needs the person now: a refusal of what they tried, or a proposal waiting. A wound is not a block here: it marks the tile that mends it.
    function accent(s, route) {
        const failure = G.failureBox(route);
        if (failure) return failure;
        const m = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        if (!m) return '';
        const by = m.end === null ? 'Nothing is held for you if you wait.' : `Answer by ${m.end % 1440 === 0 ? 'midnight' : fmt.clock(m.end)}${fmt.day(m.end) !== fmt.day(s.t) && m.end % 1440 !== 0 ? ` on day ${fmt.day(m.end)}` : ''}. Nothing is lost by refusing, and nothing is held for you if you wait.`;
        const say = m.content.proposal === 'membership' ? html`${ui.person(m.frm)} asks you to join a band.` : html`${G.messageText(m)}.`;
        return ui.now(html`${say} ${ui.hint(`The window\n${by}`)}`, null, html`${ui.primary('reply', { id: m.id, accept: true }, 'Accept')}${ui.btn('reply', { id: m.id, accept: false }, 'Refuse')}`);
    }

    // The verbs of this place, in the order a person reaches for them. The first five are tiles; the rest wait behind More.
    function verbs(s, p) {
        const hurt = s.injuries.length, mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
        const parts = hurt ? [...new Set(s.injuries.map((i) => i.part.replace(/-/g, ' ')))].slice(0, 3).join(', ') : '';
        const needs = hurt ? (p.inn ? 'rest' : 'travel') : null;
        const tavern = p.vendors.find((v) => /tavern$/.test(v.slug));
        const bed = p.inn && (p.beds.find((b) => b.bed === s.policy.lodging) || p.beds[0]);
        const cheapest = (list, key) => Math.min(...list.map((x) => x[key]));
        const list = [], add = (label, o) => list.push([label, o]);
        add('Travel', { glyph: 'travel', hash: '#/travel', cost: `${p.routes.length} ways`, cls: needs === 'travel' ? 'needs' : '', tip: `Travel\n${p.routes.map((r) => `${D().names[r.to] || 'place ' + r.to} · ${r.minutes} min`).join('\n')}${needs === 'travel' ? `\nYour ${parts} ${hurt > 1 ? 'are' : 'is'} hurt: mends by day ${mend}. Choose a way back to an inn.` : ''}` });
        if (D().hunts[p.id]) add('Hunt', { glyph: 'hunt', hash: '#/hunt', cost: '1 h', tip: `Hunt\nFight what walks here for XP, col and materials.\nDanger ${G.believedDanger(s, p.id) ?? 'not known'}; you are level ${s.level}. Death here is permanent.` });
        if (p.inn) add('Rest', { glyph: 'rest', hash: '#/rest', cost: bed && bed.col ? { text: `${bed.col} col`, tone: 'col' } : 'free', cls: needs === 'rest' ? 'needs' : '', tip: `Rest at the inn\n${p.beds.map((b) => (b.bed === 'rough' ? 'The rough is free' : `A ${b.bed} is ${b.col} col`)).join('\n')}${needs === 'rest' ? `\nYour ${parts} ${hurt > 1 ? 'are' : 'is'} hurt: mends by day ${mend}. Rest to heal mends it four times faster.` : '\nRest to heal mends wounds faster.'}` });
        if (tavern) add('Talk', { glyph: 'talk', hash: '#/tavern', tip: `The tavern\nTalk and trade rumors with whoever is there.\n${tavern.sells.slice(0, 2).map(([n, c]) => `${n} ${c} col`).join(' · ')}` });
        if (p.stations.length) add('Make', { glyph: 'make', hash: '#/make', cost: { text: `${cheapest(p.stations, 'fee')} col/h`, tone: 'col' }, tip: `Make something\n${p.stations.slice(0, 4).map((x) => `The ${x.name} · ${x.fee} col an hour`).join('\n')}` });
        if (p.pastimes.length) add('Relax', { glyph: 'relax', hash: '#/tavern', cost: { text: `${cheapest(p.pastimes, 'col')} col`, tone: 'col' }, tip: `Relax\n${p.pastimes.slice(0, 3).map((x) => `${fmt.cap(x.name.toLowerCase())} · ${x.col} col`).join('\n')}` });
        if (D().world && D().world.explore[p.id]) add('Explore', { glyph: 'explore', hash: '#/explore', cost: '2 h', tip: 'Explore\nSearch nearby routes and hidden places, facing fewer encounters.' });
        if (p.vendors.length) add('Shop', { glyph: 'shop', hash: '#/shop', tip: `Shop\n${p.vendors.map((v) => G.vendorName(v)).join(' · ')}` });
        add('Wait', { glyph: 'wait', act: 'wait', args: { minutes: 60 }, cost: '1 h', tip: 'Wait\nLet an hour go by. The realm moves on; so do the hours of a window.' });
        if (p.inn) add('Home', { glyph: 'home', hash: '#/home', tip: 'Home\nA place of your own.' });
        const shown = list.slice(0, list.length > 6 ? 5 : list.length), rest = list.slice(shown.length);
        return html`<div class="vgrid">${shown.map(([label, o]) => ui.verb(label, o))}${rest.length ? ui.moreTile('here') : ''}</div>${rest.length && ui.state.more === 'here' ? html`<div class="more-tray" data-more-tray="here">${rest.map(([label, o]) => ui.verb(label, { ...o, cls: 'sm' }))}</div>` : ''}`;
    }

    G.views.here = (s, route) => {
        const p = D().places[s.loc];
        const here = p.people || [];
        const rel = (id) => (s.people && s.people.rel[id]) || null;
        const word = (x) => { const r = rel(x.id); return r && r.friend ? 'friend' : r && r.occ ? r.occ : `level ${x.level}`; };
        const shown = here.slice(0, 5);
        return {
            title: p.name,
            main: html`<h1 class="display">${ui.place(p.id)} ${ui.danger(G.believedDanger(s, p.id))} ${ui.hint(`${p.name}\n${fmt.first(p.lede)}\n${p.weather || ''}`)}</h1>
                ${accent(s, route)}
                ${verbs(s, p)}
                ${here.length ? html`<div class="chips" aria-label="Who is here">${shown.map((x) => ui.personChip(x.id, { word: word(x) }))}${here.length > shown.length ? html`<a class="pchip more" href="#/people">+${here.length - shown.length}</a>` : ''}</div>` : ''}`,
            right: ui.minimap(s),
        };
    };
})();
