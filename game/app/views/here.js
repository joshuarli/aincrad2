/* views/here.js: the Place: its kind line, name and four facts, the one thing that needs you, the verbs of the place as compact tiles with their costs, and
   who is here as a table beside the map. Also exports small helpers the other core screens use: G.believedDanger, G.vendorName, G.placeKind. */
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


    G.placeKind = (p) => (p.inn && p.vendors.length ? (p.id === 0 || p.id === 6 ? 'town' : 'village') : p.id === 3 ? 'wood' : 'field');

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

    // The verbs of this place, in the order a person reaches for them: six are tiles, the rest wait behind More.
    function verbs(s, p) {
        const hurt = s.injuries.length, mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
        const parts = hurt ? [...new Set(s.injuries.map((i) => i.part.replace(/-/g, ' ')))].slice(0, 3).join(', ') : '';
        const needs = hurt ? (p.inn ? 'rest' : 'travel') : null;
        const tavern = p.vendors.find((v) => /tavern$/.test(v.slug));
        const bed = p.inn && (p.beds.find((b) => b.bed === s.policy.lodging) || p.beds[0]);
        const cheapest = (list, key) => Math.min(...list.map((x) => x[key]));
        const col = (n, unit) => ({ text: `${n} col${unit || ''}`, tone: 'col' });
        const woundTip = `\nYour ${parts} ${hurt > 1 ? 'are' : 'is'} hurt: mends by day ${mend}.`;
        const list = [], add = (label, o) => list.push([label, o]);
        add('Travel', { glyph: 'travel', hash: '#/travel', detail: `${p.routes.length} ways out`, cost: `${Math.min(...p.routes.map((r) => r.minutes))} min`, cls: needs === 'travel' ? 'needs' : '', tip: `Travel\n${p.routes.map((r) => `${D().names[r.to] || 'place ' + r.to} · ${r.minutes} min`).join('\n')}${needs === 'travel' ? woundTip + ' Choose a way back to an inn.' : ''}` });
        if (D().hunts[p.id]) add('Hunt', { glyph: 'hunt', hash: '#/hunt', detail: 'XP, col and materials', cost: '1 h', tip: `Hunt\nFight what walks here for XP, col and materials.\nDanger ${G.believedDanger(s, p.id) ?? 'not known'}; you are level ${s.level}. Death here is permanent.` });
        if (p.inn) add('Rest', { glyph: 'rest', hash: '#/rest', detail: `A ${bed.bed}, comfort ${bed.comfort}`, cost: bed.col ? col(bed.col) : 'free', cls: needs === 'rest' ? 'needs' : '', tip: `Rest at the inn\n${p.beds.map((b) => (b.bed === 'rough' ? 'The rough is free' : `A ${b.bed} is ${b.col} col`)).join('\n')}${needs === 'rest' ? woundTip + ' Rest to heal mends it four times faster.' : '\nRest to heal mends wounds faster.'}` });
        if (tavern) add('Talk', { glyph: 'talk', hash: '#/tavern', detail: 'Rumors and company', tip: `The tavern\nTalk and trade rumors with whoever is there.\n${tavern.sells.slice(0, 2).map(([n, c]) => `${n} ${c} col`).join(' · ')}` });
        if (p.stations.length) add('Make', { glyph: 'make', hash: '#/make', detail: `${p.stations.length} stations`, cost: col(cheapest(p.stations, 'fee'), '/h'), tip: `Make something\n${p.stations.slice(0, 4).map((x) => `The ${x.name} · ${x.fee} col an hour`).join('\n')}` });
        if (p.pastimes.length) add('Relax', { glyph: 'relax', hash: '#/tavern', detail: `${p.pastimes.length} pastimes`, cost: col(cheapest(p.pastimes, 'col')), tip: `Relax\n${p.pastimes.slice(0, 3).map((x) => `${fmt.cap(x.name.toLowerCase())} · ${x.col} col`).join('\n')}` });
        if (p.vendors.length) add('Shop', { glyph: 'shop', hash: '#/shop', detail: `${p.vendors.length} sellers`, tip: `Shop\n${p.vendors.map((v) => G.vendorName(v)).join(' · ')}` });
        if (D().world && D().world.explore[p.id]) add('Explore', { glyph: 'explore', hash: '#/explore', detail: 'Search for hidden ways', cost: '2 h', tip: 'Explore\nSearch nearby routes and hidden places, facing fewer encounters.' });
        add('Wait', { glyph: 'wait', act: 'wait', args: { minutes: 60 }, detail: 'Let an hour pass', cost: '1 h', tip: 'Wait\nThe realm moves on; so do the hours of a window.' });
        if (p.inn) add('Home', { glyph: 'home', hash: '#/home', detail: 'A place of your own', tip: 'Home\nA place of your own.' });
        const shown = list.slice(0, list.length > 6 ? 5 : list.length), rest = list.slice(shown.length);
        return html`<div class="vgrid">${shown.map(([label, o]) => ui.verb(label, o))}${rest.length ? ui.moreTile('here') : ''}</div>${rest.length && ui.state.more === 'here' ? html`<div class="more-tray" data-more-tray="here">${rest.map(([label, o]) => ui.verb(label, { ...o, cls: 'sm' }))}</div>` : ''}`;
    }

    G.views.here = (s, route) => {
        const p = D().places[s.loc];
        const here = p.people || [];
        const danger = G.believedDanger(s, p.id);
        const bunk = p.beds.find((b) => b.bed === 'bunk');
        const rel = (id) => (s.people && s.people.rel[id]) || null;
        const word = (x) => { const r = rel(x.id); return r && r.friend ? 'friend' : r && r.occ ? r.occ : ''; };
        const shown = here.slice(0, 5);
        const weapon = (x) => (D().items[x.weapon] ? ui.item(x.weapon, { label: x.weapon.replace("Recruit's Practice ", '') }) : x.weapon);
        return {
            title: p.name,
            main: html`${ui.banner(p.id, html`${ui.kind(`Floor 1 · ${G.placeKind(p)}`)}<h1 class="display">${ui.place(p.id)} ${ui.hint(`${p.name}\n${fmt.first(p.lede)}\n${p.weather || ''}`)}</h1>`)}
                ${ui.facts([['Danger', danger === null ? 'not known' : `level ${danger}`], ['People here', String(here.length)], ['A bunk', bunk ? `${bunk.col} col` : 'no inn'], ['Ways out', String(p.routes.length + (s.loc === 0 ? D().gates.length : 0))]])}
                ${accent(s, route)}
                ${verbs(s, p)}
                <div class="split">
                    <section>${here.length ? ui.table(['Here', 'Lv', 'Age', 'Carries'], [...shown.map((x) => [html`${ui.personChip(x.id, { word: word(x) })}`, x.level, x.age, weapon(x)]), ...(here.length > shown.length ? [[html`<a href="#/people" class="more-row">and ${here.length - shown.length} more</a>`, '', '', '']] : [])], { align: 'lrrl' }) : html`<p class="unheard">Nobody is in sight.</p>`}</section>
                    ${ui.minimap(s)}
                </div>`,
        };
    };
})();
